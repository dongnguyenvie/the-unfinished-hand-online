//! A step that panics half way through a trade: only the room can stage it (`panic_mid_step`).
//! What it then gives out must leave the two characters consistent: nothing of the step that
//! panicked, and everything completed steps had queued, as they left it.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, OnceLock};

use bytes::Bytes;
use rb_sim_content::Content;
use rb_sim_content::common::Rarity;
use rb_sim_content::ids::{ClassId, ItemBaseId};
use rb_sim_netcode::{Inbound, MatchId, NetMode, SessionId, TickTimeline};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::items::ItemInstance;
use rb_sim_world::zone::systems::trade::TradeOp;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{ZoneCommandKind, ZoneConfig};

use super::*;
use crate::outbox::{Outbox, OutboxError};
use crate::zone::record::{AvatarRecord, EntryPoint, SaveTicket, ZoneJoin};

static MODE: ModeSpec = ModeSpec {
    id: 5,
    name: "zone",
    net: NetMode::StateSync,
    tick_hz: 20,
    slots: 2,
    byte_budget: 800,
    view_radius_cells: 8,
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
        loot_takes: Default::default(),
        mailbox: rb_sim_world::zone::systems::mail::Mailbox::EMPTY,
        market_open: 0,
        market: [Default::default(); rb_sim_world::zone::systems::market::MAX_MARKET_PENDING],
        market_len: 0,
        mail_claims: [Default::default(); rb_sim_world::zone::systems::mail::MAX_MAIL_PENDING],
        mail_claims_len: 0,
        ways: 0,
        pk: Default::default(),
        cup_points: 0,
        pets: rb_sim_world::zone::systems::pets::PetSave::EMPTY,
        companion: Default::default(),
        book: Default::default(),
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

type Saves = Vec<(SaveTicket, AvatarRecord)>;
/// Kept so that the sessions stay connected.
type Inputs = Vec<rtrb::Producer<Inbound>>;

/// One step; with `forward` its effects go out, as on a shard whose queue has room.
fn step(r: &mut ZoneRoom, forward: bool, sent: &mut Saves) {
    r.step(0, 1_000);
    r.publish();
    while forward && let Some(&e) = r.peek_effect() {
        if let ZoneEffect::Save(mut t) = e {
            let mut out = *record(0, 0.0, 0.0);
            assert!(r.write_save(&mut t, &mut out));
            sent.push((t, out));
        }
        r.effect_sent();
    }
}

/// Two characters, `ITEM` and 10 gold with the first, 300 gold with the second, a periodic
/// save of each every step, and a trade of the item for 250 gold that both locked and neither
/// confirmed. The saves are those that went out.
fn locked_trade() -> (ZoneRoom, Saves, Inputs) {
    locked_trade_saving(1)
}

/// [`locked_trade`] with a periodic save every `every` ticks.
fn locked_trade_saving(every: u32) -> (ZoneRoom, Saves, Inputs) {
    let mut inputs = Vec::new();
    let terrain =
        ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -128, -128, 256, 256);
    let (x, z) = spawn(&terrain);
    let mut cfg = ZoneRoomConfig::new(MatchId([1; 16]), &MODE, ZoneConfig::overworld(7), terrain);
    cfg.save_every_ticks = every;
    let mut r = ZoneRoom::new(cfg, &content().db, Arc::new(TickTimeline::new(0, 20))).unwrap();
    for id in 1..=2_u8 {
        let mut character = record(id, x + f32::from(id - 1), z);
        if id == 1 {
            character.sheet.inventory.bag[0] =
                Some(ItemInstance::new(ITEM, ItemBaseId(0), Rarity::Magic, 3));
            character.goods.gold = 10;
        } else {
            character.goods.gold = 300;
        }
        let (tx, input) = rtrb::RingBuffer::new(8);
        inputs.push(tx);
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
    let mut sent = Vec::new();
    step(&mut r, true, &mut sent);
    for (who, op) in [
        (a, TradeOp::Open { with: sb }),
        (b, TradeOp::Open { with: sa }),
        (a, TradeOp::Offer { bag: 0 }),
        (b, TradeOp::Gold { amount: 250 }),
        (a, TradeOp::Lock),
        (b, TradeOp::Lock),
    ] {
        assert!(r.act(who, ZoneCommandKind::Trade(op)));
        step(&mut r, true, &mut sent);
    }
    (r, sent, inputs)
}

fn confirm(r: &mut ZoneRoom) {
    for id in [1_u8, 2] {
        assert!(r.act([id; 16], ZoneCommandKind::Trade(TradeOp::Confirm)));
    }
}

/// The next step panics after its trade commits.
fn panicking_step(r: &mut ZoneRoom) {
    r.panic_mid_step = true;
    let tick = r.tick();
    assert!(catch_unwind(AssertUnwindSafe(|| r.step(0, 1_000))).is_err());
    assert_eq!(r.failed_tick(), tick + 1, "the tick that panicked");
}

/// As the host does with a panicked room: the saves it gives out, and how many it drops.
fn flush(r: &mut ZoneRoom) -> (Saves, u32) {
    let mut out = Vec::new();
    let mut buf = *record(0, 0.0, 0.0);
    let (saved, dropped) = r.drain_committed(&mut buf, |e, rec| {
        if let (ZoneEffect::Save(t), Some(rec)) = (e, rec) {
            out.push((t, *rec));
        }
    });
    assert_eq!(saved as usize, out.len());
    (out, dropped)
}

/// What the database holds in the end: of each character, who has `ITEM` and its gold.
fn stored(saves: &[(SaveTicket, AvatarRecord)]) -> [(usize, u32); 2] {
    [1_u8, 2].map(|id| {
        let (_, last) = saves
            .iter()
            .filter(|(t, _)| t.character_id == [id; 16])
            .max_by_key(|(t, _)| t.seq)
            .unwrap();
        let items = last
            .sheet
            .inventory
            .bag
            .iter()
            .flatten()
            .filter(|i| i.uid == ITEM)
            .count();
        (items, last.goods.gold)
    })
}

const BEFORE: [(usize, u32); 2] = [(1, 10), (0, 300)];
const AFTER: [(usize, u32); 2] = [(0, 260), (1, 50)];

#[test]
fn a_panic_in_the_middle_of_a_trade_leaves_both_at_their_last_save() {
    let (mut r, mut sent, _inputs) = locked_trade();
    confirm(&mut r);
    panicking_step(&mut r);
    // The world has traded: the panic struck between that and the end of the step.
    assert_eq!(r.world.trade_commits().len(), 1);

    let (flushed, dropped) = flush(&mut r);
    assert!(flushed.is_empty(), "nothing of the panicking tick");
    assert!(dropped >= 2, "the pair it had queued is dropped: {dropped}");
    sent.extend(flushed);
    assert!(sent.iter().all(|(t, _)| t.trade.is_none()));
    assert_eq!(stored(&sent), BEFORE, "no item or gold moved or doubled");
}

#[test]
fn saves_still_queued_hold_the_state_of_the_last_completed_step() {
    let (mut r, mut sent, _inputs) = locked_trade();
    // The queue is full: the saves of completed steps wait in the room.
    step(&mut r, false, &mut sent);
    step(&mut r, false, &mut sent);
    confirm(&mut r);
    panicking_step(&mut r);

    let (flushed, _) = flush(&mut r);
    assert!(
        flushed.len() >= 4,
        "both steps' saves of both: {}",
        flushed.len()
    );
    // Written after the world traded, yet none of them knows of it.
    for (t, rec) in &flushed {
        assert!(t.trade.is_none());
        assert_eq!(
            rec.goods.gold,
            if t.character_id == [1; 16] { 10 } else { 300 }
        );
    }
    sent.extend(flushed);
    assert_eq!(stored(&sent), BEFORE);
}

#[test]
fn a_completed_trade_still_queued_goes_out_as_its_pair() {
    let (mut r, mut sent, _inputs) = locked_trade();
    confirm(&mut r);
    step(&mut r, false, &mut sent);
    panicking_step(&mut r);

    let (flushed, _) = flush(&mut r);
    let pair: Vec<_> = flushed.iter().filter_map(|(t, _)| t.trade).collect();
    assert_eq!(pair.len(), 2, "one save per side");
    assert_eq!(pair[0].id, pair[1].id);
    sent.extend(flushed);
    assert_eq!(stored(&sent), AFTER, "moved once, doubled nowhere");
}

/// A throws an item out and B picks it up (M9): B's save goes out at once with the `pk-loot` row
/// and who had the item, and no later save of B may apply before it.
#[test]
fn a_thrown_item_goes_to_the_taker_with_one_row() {
    let (mut r, _, _inputs) = locked_trade();
    let (a, b) = ([1; 16], [2; 16]);
    for id in [a, b] {
        let i = r
            .slots
            .iter()
            .position(|s| s.character() == Some(id))
            .unwrap();
        let key = u64::from(id[0]);
        r.slots[i].record.as_mut().unwrap().pk.restore.key = key;
        let restore = r.slots[i].record.as_ref().unwrap().pk.restore;
        let avatar = r.slots[i].avatar;
        r.world.set_pvp(avatar, &restore);
    }
    let mut sent = Vec::new();
    let discard = rb_sim_world::zone::systems::vendors::InvOp::Discard { bag: 0 };
    assert!(r.act(a, ZoneCommandKind::Inventory(discard)));
    step(&mut r, true, &mut sent);
    let drop = r.world.drops()[0].id;
    assert!(r.act(b, ZoneCommandKind::PickUp { drop }));
    for _ in 0..20 {
        step(&mut r, true, &mut sent);
    }
    let told: Vec<_> = sent
        .iter()
        .filter(|(_, rec)| !rec.loot_takes.is_empty())
        .collect();
    assert_eq!(told.len(), 1, "the row travels once");
    let (t, rec) = told[0];
    assert_eq!((t.character_id, t.reason), (b, SaveReason::Priority));
    let row = rec.loot_takes.rows()[0];
    assert_eq!((row.uid, row.giver), (ITEM, a));
    assert!(
        rec.sheet
            .inventory
            .bag
            .iter()
            .flatten()
            .any(|i| i.uid == ITEM)
    );
    let later = sent
        .iter()
        .find(|(x, _)| x.character_id == b && x.seq == t.seq + 1)
        .unwrap();
    assert_eq!(later.0.requires_seq, t.seq);
    assert_eq!(stored(&sent).map(|(items, _)| items), [0, 1]);
}

/// No save has told of the item yet (a monster just dropped it): the trade waits until one has,
/// and the pair waits for that save, or the pair would be refused and the item lost.
#[test]
fn a_trade_waits_for_a_save_of_what_is_given() {
    let (mut r, _, _inputs) = locked_trade_saving(100_000);
    let mut sent = Vec::new();
    confirm(&mut r);
    for _ in 0..4 {
        step(&mut r, true, &mut sent);
    }
    let pair = sent.iter().find(|(t, _)| t.trade.is_some()).unwrap().0;
    let before: Vec<_> = sent
        .iter()
        .filter(|(t, _)| t.character_id == pair.character_id && t.seq < pair.seq)
        .collect();
    assert_eq!(before.len(), 1, "one save before the pair");
    let (t, rec) = before[0];
    assert_eq!(pair.requires_seq, t.seq);
    assert!(
        rec.sheet
            .inventory
            .bag
            .iter()
            .flatten()
            .any(|i| i.uid == ITEM)
    );
    assert_eq!(stored(&sent), AFTER);
}

/// Saves of before the trade still wait for a pooled record: each is written from the world as it
/// is then, so the trade waits for them too.
#[test]
fn a_trade_waits_for_saves_not_yet_written() {
    let (mut r, _, _inputs) = locked_trade();
    let mut sent = Vec::new();
    step(&mut r, false, &mut sent);
    confirm(&mut r);
    step(&mut r, false, &mut sent);
    step(&mut r, false, &mut sent);
    for _ in 0..4 {
        step(&mut r, true, &mut sent);
    }
    let pair = sent.iter().find(|(t, _)| t.trade.is_some()).unwrap().0;
    let (_, last) = sent
        .iter()
        .filter(|(t, _)| t.character_id == pair.character_id && t.seq < pair.seq)
        .max_by_key(|(t, _)| t.seq)
        .unwrap();
    assert!(
        last.sheet
            .inventory
            .bag
            .iter()
            .flatten()
            .any(|i| i.uid == ITEM)
    );
    assert_eq!(stored(&sent), AFTER);
}
