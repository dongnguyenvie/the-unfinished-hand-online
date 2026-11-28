//! The part of the final drain that only the room can stage: a step that panicked after the
//! world's tick, so that a trade is committed there and unmarked here.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, OnceLock};

use bytes::Bytes;
use rb_sim_content::Content;
use rb_sim_content::common::Rarity;
use rb_sim_content::ids::{ClassId, ItemBaseId};
use rb_sim_netcode::{MatchId, NetMode, SessionId, TickTimeline};
use rb_sim_rng::Pcg32;
use rb_sim_world::WorldConfig;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::items::ItemInstance;
use rb_sim_world::zone::systems::trade::TradeOp;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{ZoneCommand, ZoneCommandKind, ZoneConfig};

use super::*;
use crate::config::RoomKind;
use crate::outbox::{Outbox, OutboxError};
use crate::zone::record::{AvatarRecord, EntryPoint, ZoneJoin};

static MODE: ModeSpec = ModeSpec {
    id: 5,
    name: "zone",
    kind: RoomKind::Zone,
    net: NetMode::StateSync,
    world: WorldConfig {
        seed: 0,
        tick_hz: 20,
        deco_count: 0,
        projectile_cap: 256,
        bot_mask: 0,
        connected_mask: 0,
    },
    slots: 2,
    match_ticks: 0,
    byte_budget: 800,
    view_radius_cells: 8,
    open: false,
};

const ITEM: u64 = 900;

fn content() -> &'static Content {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../../content/gen/content.bin"
        );
        let bytes = std::fs::read(path)
            .expect("content/gen/content.bin missing; run `pnpm generate:content` first");
        Content::decode(&bytes).expect("valid content.bin")
    })
}

struct Null;

impl Outbox for Null {
    fn try_send(&mut self, _: Bytes) -> Result<(), OutboxError> {
        Ok(())
    }
}

fn record(id: u8, x: f32, z: f32) -> Box<AvatarRecord> {
    let mut uid = 1;
    let mut sheet = CharacterSheet::new_starter(
        &content().db,
        ClassId(0),
        &mut Pcg32::new(u64::from(id), 1),
        &mut uid,
    );
    sheet.inventory.bag = [None; 33];
    Box::new(AvatarRecord {
        character_id: [id; 16],
        user_id: [id + 100; 16],
        epoch: 4,
        sheet,
        xp: 0,
        x,
        z,
        hp: 0.0,
        resource: -1.0,
        played_s: 0,
        kills: 0,
        deaths: 0,
        party: 0,
        potions: 0,
        potion_tier: 0,
        goods: rb_sim_world::zone::systems::vendors::Goods::new(),
        journey: rb_sim_world::zone::systems::discover::Journey::new(),
        satchel: None,
        progress: Default::default(),
        quests: rb_sim_world::zone::systems::quests::QuestLog::new(),
        name: [0; rb_sim_netcode::zone::NAME_MAX],
        name_len: 0,
        look: 0,
        craft: Default::default(),
        craft_ledger: [Default::default(); rb_sim_world::zone::MAX_CRAFT_LEDGER],
        craft_ledger_len: 0,
        gold_flows: Default::default(),
        mailbox: rb_sim_world::zone::systems::mail::Mailbox::EMPTY,
        market_open: 0,
        market: [Default::default(); rb_sim_world::zone::systems::market::MAX_MARKET_PENDING],
        market_len: 0,
        mail_claims: [Default::default(); rb_sim_world::zone::systems::mail::MAX_MAIL_PENDING],
        mail_claims_len: 0,
        ways: 0,
        pk: Default::default(),
        cup_points: 0,
    })
}

/// A walkable point near the origin with a neighbour one unit east.
fn spawn(t: &ZoneTerrain) -> (f32, f32) {
    for r in 0..200 {
        for k in 0..8 {
            let x = (k as f32 - 4.0) * r as f32 * 0.5;
            let z = r as f32 * 0.5;
            if (-3..=3).all(|i| (-3..=3).all(|j| t.is_walkable(x + i as f32, z + j as f32))) {
                return (x, z);
            }
        }
    }
    panic!("no open ground");
}

fn step(r: &mut ZoneRoom, effects: &mut Vec<ZoneEffect>) {
    r.step(0, 1_000);
    r.publish();
    while let Some(&e) = r.peek_effect() {
        if let ZoneEffect::Save(t) = e {
            let mut out = *record(0, 0.0, 0.0);
            assert!(r.write_save(&t, &mut out));
        }
        r.effect_sent();
        effects.push(e);
    }
}

/// Two characters with a trade locked by both and not yet confirmed: `ITEM` for 250 gold.
fn locked_trade() -> (ZoneRoom, [u16; 2]) {
    let terrain =
        ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -128, -128, 256, 256);
    let (x, z) = spawn(&terrain);
    let mut cfg = ZoneRoomConfig::new(MatchId([1; 16]), &MODE, ZoneConfig::overworld(7), terrain);
    cfg.save_every_ticks = 10_000;
    let mut r = ZoneRoom::new(cfg, &content().db, Arc::new(TickTimeline::new(0, 20))).unwrap();
    let mut keep = Vec::new();
    for id in 1..=2_u8 {
        let mut character = record(id, x + f32::from(id - 1), z);
        if id == 1 {
            let base = ItemBaseId(0);
            character.sheet.inventory.bag[0] =
                Some(ItemInstance::new(ITEM, base, Rarity::Magic, 3));
        } else {
            character.goods.gold = 300;
        }
        let (tx, input) = rtrb::RingBuffer::new(8);
        keep.push(tx);
        r.join(ZoneJoin {
            session: SessionId(u64::from(id)),
            character,
            epoch: 4,
            entry: EntryPoint::Saved,
            input,
            outbox: Box::new(Null),
        })
        .map_err(|(e, _)| e)
        .unwrap();
    }
    let (a, b) = ([1; 16], [2; 16]);
    let (sa, sb) = (r.avatar_of(a).unwrap(), r.avatar_of(b).unwrap());
    let mut effects = Vec::new();
    step(&mut r, &mut effects);
    for (who, op) in [
        (a, TradeOp::Open { with: sb }),
        (b, TradeOp::Open { with: sa }),
        (a, TradeOp::Offer { bag: 0 }),
        (b, TradeOp::Gold { amount: 250 }),
        (a, TradeOp::Lock),
        (b, TradeOp::Lock),
    ] {
        assert!(r.act(who, ZoneCommandKind::Trade(op)));
        step(&mut r, &mut effects);
    }
    (r, [sa, sb])
}

fn drained(r: &mut ZoneRoom) -> Vec<(SaveTicket, AvatarRecord)> {
    let mut out = Vec::new();
    let mut buf = *record(0, 0.0, 0.0);
    let lost = r.drain_final(&mut buf, |e, rec| {
        if let (ZoneEffect::Save(t), Some(rec)) = (e, rec) {
            out.push((t, *rec));
        }
    });
    assert_eq!(lost, 0);
    out
}

fn holds(r: &AvatarRecord) -> bool {
    r.sheet
        .inventory
        .bag
        .iter()
        .flatten()
        .any(|i| i.uid == ITEM)
}

#[test]
fn a_trade_the_room_had_not_taken_is_still_saved_as_a_pair() {
    let (mut r, avatars) = locked_trade();
    // The step up to the world's tick, and no further: as a panic right after it leaves things.
    let confirm = avatars.map(|avatar| ZoneCommand {
        avatar,
        kind: ZoneCommandKind::Trade(TradeOp::Confirm),
    });
    r.world.apply(&confirm);
    r.world.tick();
    assert_eq!(r.world.trade_commits().len(), 1);

    let saves = drained(&mut r);
    let of = |trade: bool| -> Vec<&(SaveTicket, AvatarRecord)> {
        saves
            .iter()
            .filter(|s| s.0.trade.is_some() == trade)
            .collect()
    };
    let (pair, rest) = (of(true), of(false));
    assert_eq!(pair.len(), 2, "one save per side");
    assert_eq!(pair[0].0.trade.unwrap().id, pair[1].0.trade.unwrap().id);
    assert!(!holds(&pair[0].1) && holds(&pair[1].1));
    // The drain saves come after the pair and wait for it.
    assert_eq!(rest.len(), 2);
    for (t, _) in rest {
        let own = pair.iter().find(|p| p.0.character_id == t.character_id);
        assert_eq!(t.requires_seq, own.unwrap().0.seq);
    }
}

#[test]
fn a_trade_the_room_had_taken_is_not_saved_twice() {
    let (mut r, _) = locked_trade();
    let mut effects = Vec::new();
    for id in [1_u8, 2] {
        assert!(r.act([id; 16], ZoneCommandKind::Trade(TradeOp::Confirm)));
    }
    step(&mut r, &mut effects);
    let pairs = effects
        .iter()
        .filter(|e| matches!(e, ZoneEffect::Save(t) if t.trade.is_some()))
        .count();
    assert_eq!(pairs, 2);
    assert_eq!(
        r.world.trade_commits().len(),
        1,
        "still in the world's list"
    );
    assert!(drained(&mut r).iter().all(|(t, _)| t.trade.is_none()));
}
