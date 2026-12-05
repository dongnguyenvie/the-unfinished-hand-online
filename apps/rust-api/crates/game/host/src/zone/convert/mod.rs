//! `CharacterDto` ⇄ `AvatarRecord` on the side runtime (mmo.md §4.3, §4.4).
//!
//! The record holds what the zone simulates: sheet (bag, gear, materials, tree, mastery),
//! position, life, xp, tonics, kills, progression, purse, vendor marks and buy-back, the
//! journey of this zone, the satchel, the quest log (`super::quests`), the mailbox and the
//! market operations (P21). The stash stays in the loaded DTO and is copied into every save. Items map by content key (M5); what the sim
//! does not carry (sockets, upgrade, set, source, the stored durability scale) is kept from the
//! loaded row of the same uid.

mod companions;
mod ids;
mod items;
mod journey;
mod progress;
mod social;
#[cfg(test)]
mod test_support;

use rb_game_room::zone::{AvatarRecord, SatchelSpot, SaveReason, SaveTicket};
use rb_game_ticket::mmo::{
    self, BoonDto, CharacterDto, CharacterSaveDto, ItemSource, LedgerEntryDto, LedgerKind,
    PkKillDto, Place, RestDto, SatchelDto, StockDto, loot_ref, tree_version,
};
use rb_sim_content::ContentDb;
use rb_sim_content::ids::{AspectId, ClassId, GemId, MasteryNodeId, MaterialId};
use rb_sim_world::rpg::branch;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::BAG_SIZE;
use rb_sim_world::rpg::items::ItemInstance;
use rb_sim_world::rpg::mastery::MasteryAlloc;
use rb_sim_world::rpg::stats::LEVEL_CAP;
use rb_sim_world::rpg::tree::build_tree;
use rb_sim_world::zone::NONE;
use rb_sim_world::zone::systems::crafting::{CodexBitset, CraftOp, CraftProgress, FlagBitset};
use rb_sim_world::zone::systems::market::MAX_MARKET_PENDING;
use rb_sim_world::zone::systems::progression;
use rb_sim_world::zone::systems::vendors::{BUY_BACK, Goods};
use rb_sim_world::zone::terrain::biomes::BIOMES;

use self::companions::{companion_dto, companion_of, pets_dto, pets_of};
pub(super) use self::ids::id_string;
pub(crate) use self::ids::parse_id;
use self::ids::{look_word, name_bytes, purse};
use self::items::{Priors, inventory_of, source_of_origin};
pub(crate) use self::items::{item_dto, item_of};
use self::journey::{journey_of, marks_of, ways_of};
use self::progress::{
    attributes_from, bar_from, bar_keys, branches_dto, branches_from, loadout_dto, progress_of,
    put_attributes, ranks_of, spent_beyond_start, tree_from,
};
pub(crate) use self::social::mail_delivery_of;
use self::social::{mailbox_of, market_of, pk_of, vendettas_of};

/// The avatar of a loaded character. Unknown skill or node keys are skipped (content moved on
/// since the save); an unknown class is an error.
pub(crate) fn record_of(
    c: &CharacterDto,
    db: &ContentDb,
    now_unix_ms: u64,
    zone_key: Option<&str>,
) -> Result<AvatarRecord, String> {
    let class = db
        .classes
        .find(&c.class)
        .ok_or_else(|| format!("unknown class {:?}", c.class))?;
    let class_id = ClassId(class as u16);
    let st = &c.state;
    let tree_def = build_tree(db, class_id);
    let mut mastery = MasteryAlloc::new();
    for (key, &rank) in &st.mastery_board {
        if let Some(i) = db.mastery_nodes.find(key) {
            mastery.set_rank(MasteryNodeId(i as u16), rank);
        }
    }
    let journey = journey_of(&st.journey, zone_key, db);
    let branches = branches_from(db, st.journey.branches.as_ref()).of_class(db, class_id);
    // A tree saved before the skills last changed comes back in full, once and free.
    let refunded = st.journey.tree_version < tree_version(&c.class)
        && spent_beyond_start(db, class_id, branches.basic(db), &st.skill_ranks);
    let mut sheet = CharacterSheet {
        class_id,
        level: st.level.clamp(1, u16::from(LEVEL_CAP)) as u8,
        bonus_points: st.bonus_points,
        stat_points: st.stat_points,
        attributes: attributes_from(&st.attributes),
        mastery_level: st.mastery_level,
        mastery,
        tree: tree_from(db, &tree_def, &st.skill_ranks),
        branches,
        bar: bar_from(db, &st.bar),
        inventory: inventory_of(c, db),
        boon: journey.boon.map(|b| b.id),
    };
    progression::reconcile(db, &mut sheet);
    progression::reconcile_branches(db, &tree_def, &mut sheet);
    if refunded {
        progression::reset_tree(db, &tree_def, &mut sheet);
    }
    let mut progress = progress_of(c, db, &sheet, now_unix_ms);
    if refunded {
        for l in progress.loadouts.iter_mut().flatten() {
            branch::prune_bar(db, &tree_def, &sheet.tree, sheet.branches, &mut l.bar);
        }
    }
    progress.tree_refunded |= refunded;
    let id = parse_id(&c.character_id)?;
    let (name, name_len) = name_bytes(&c.name);
    let mut goods = Goods::new();
    goods.gold = purse(st.gold);
    goods.stock_key = u32::from_le_bytes([id[0], id[1], id[2], id[3]]);
    for (slot, d) in goods
        .buy_back
        .iter_mut()
        .zip(st.journey.buy_back.iter().take(BUY_BACK))
    {
        *slot = item_of(d, db);
    }
    if let Some(s) = &st.journey.stock
        && Some(s.zone.as_str()) == zone_key
    {
        goods.set_stock_marks(s.day, &s.sold);
    }
    let satchel = st.journey.satchel.as_ref().and_then(|s| {
        let here = if s.zone.is_empty() {
            Some(st.zone_key.as_str()) == zone_key
        } else {
            Some(s.zone.as_str()) == zone_key
        };
        (here && s.n > 0).then_some(SatchelSpot {
            x: s.x,
            z: s.z,
            n: s.n,
        })
    });
    let mut codex = CodexBitset::new();
    for k in &st.journey.codex {
        if let Some(i) = db.aspects.find(k) {
            codex.set(AspectId(i as u16));
        }
    }
    let mut flags = FlagBitset::new();
    for (byte_i, &b) in st.flags.iter().enumerate() {
        for bit in 0..8 {
            if (b & (1 << bit)) != 0 {
                flags.set(byte_i * 8 + bit);
            }
        }
    }
    let craft = CraftProgress {
        codex,
        flags,
        house: st.faction,
        house_rep: u32::try_from(c.reputation).unwrap_or(0),
    };
    Ok(AvatarRecord {
        character_id: id,
        user_id: parse_id(&c.user_id)?,
        epoch: c.lease_epoch,
        sheet,
        xp: u32::try_from(st.xp).unwrap_or(u32::MAX),
        x: st.pos_x,
        z: st.pos_z,
        // FILL_AT_LOAD and any value above the maximum are capped by the world.
        hp: st.hp as f32,
        resource: st.resource as f32,
        played_s: st.played_s,
        kills: 0,
        deaths: 0,
        party: 0,
        potions: st.potions,
        potion_tier: st.potion_tier,
        goods,
        journey,
        satchel,
        progress,
        quests: super::quests::log_of(c, db),
        name,
        name_len,
        look: look_word(db, &c.look, st.faction),
        craft,
        craft_ledger: [Default::default(); rb_sim_world::zone::MAX_CRAFT_LEDGER],
        craft_ledger_len: 0,
        gold_flows: Default::default(),
        loot_takes: Default::default(),
        ways: ways_of(&st.journey),
        mailbox: mailbox_of(&c.mail, db),
        market_open: c.market_open,
        market: [Default::default(); MAX_MARKET_PENDING],
        market_len: 0,
        mail_claims: [Default::default(); rb_sim_world::zone::systems::mail::MAX_MAIL_PENDING],
        mail_claims_len: 0,
        pk: pk_of(c, now_unix_ms),
        cup_points: 0,
        pets: pets_of(st.journey.pets.as_ref(), db),
        companion: companion_of(&st.companion, db),
        book: super::book::book_of(&st.journey, zone_key, db),
    })
}

fn reason(r: SaveReason) -> mmo::SaveReason {
    match r {
        SaveReason::Periodic => mmo::SaveReason::Periodic,
        SaveReason::Priority => mmo::SaveReason::Priority,
        SaveReason::Leave => mmo::SaveReason::Leave,
        SaveReason::Drain => mmo::SaveReason::Drain,
        SaveReason::Handoff => mmo::SaveReason::Handoff,
    }
}

/// The full save of `rec` on top of the loaded `base` (§4.4) in zone `zone_key`. The room
/// counts kills and deaths since the load, so the tally is the loaded one plus the room's. A
/// trade save names its `partner` (the other side's loaded character) for the rows of the
/// items it got, and carries the `Trade` ledger entries.
pub(crate) fn save_of(
    base: &CharacterDto,
    rec: &AvatarRecord,
    t: &SaveTicket,
    db: &ContentDb,
    now_unix_ms: u64,
    zone_key: Option<&str>,
    partner: Option<&CharacterDto>,
) -> CharacterSaveDto {
    let mut state = base.state.clone();
    state.flags = super::quests::flag_bytes(&rec.quests, db);
    state.pk_points = rec.quests.pk_points;
    // The statue changes the tier just before the transfer's handoff save (§14.1).
    state.world_tier = rec.quests.world_tier.max(1);
    state.pk_mode = rec.pk.restore.mode;
    state.pk_decay_s = rec.pk.restore.decay_s;
    let sh = &rec.sheet;
    state.level = u16::from(sh.level);
    state.xp = u64::from(rec.xp);
    state.bonus_points = sh.bonus_points;
    state.stat_points = sh.stat_points;
    put_attributes(&mut state.attributes, sh.attributes);
    let tree_def = build_tree(db, sh.class_id);
    state.skill_ranks = ranks_of(db, &tree_def, &sh.tree);
    state.bar = bar_keys(db, &sh.bar);
    state.mastery_level = sh.mastery_level;
    state.mastery_board = db
        .mastery_nodes
        .rows()
        .iter()
        .zip(sh.mastery.ranks)
        .filter(|(_, r)| *r > 0)
        .map(|(n, r)| (n.key.clone(), r))
        .collect();
    let p = &rec.progress;
    state.mastery_xp = p.mastery_xp;
    state.rested_xp = p.rested_xp;
    // A character without a saved build keeps the empty list.
    let used = p.loadouts.iter().rposition(Option::is_some);
    state.loadouts = p.loadouts[..used.map_or(0, |i| i + 1)]
        .iter()
        .map(|l| loadout_dto(db, l.as_ref()))
        .collect();
    state.rest = RestDto {
        saved_unix_ms: now_unix_ms,
        meditation_day: p.meditation_day,
        meditation_s: p.meditation_s,
    };
    state.tally.kills = base.state.tally.kills + u64::from(rec.kills);
    state.tally.deaths = base.state.tally.deaths + u64::from(rec.deaths);
    state.pos_x = rec.x;
    state.pos_z = rec.z;
    state.hp = rec.hp as i32;
    state.resource = rec.resource as i32;
    state.played_s = rec.played_s;
    state.potions = rec.potions;
    state.potion_tier = rec.potion_tier;
    // The sim's purse is `u32`: gold above it stays out of the zone and is kept.
    state.gold = base.state.gold - u64::from(purse(base.state.gold)) + u64::from(rec.goods.gold);
    // Materials: the sim's counts replace the loaded ones; keys it does not know are kept.
    let inv = &sh.inventory;
    for (i, &n) in inv.materials.iter().enumerate() {
        if let Some(m) = db.materials.get(MaterialId(i as u16).index()) {
            if n > 0 {
                state.materials.insert(m.key.clone(), n);
            } else {
                state.materials.remove(&m.key);
            }
        }
    }
    for (i, &n) in inv.gems.iter().enumerate() {
        if let Some(g) = db.gems.get(GemId(i as u16).index()) {
            if n > 0 {
                state.gems.insert(g.key.clone(), n);
            } else {
                state.gems.remove(&g.key);
            }
        }
    }

    // Items: the sim's bag and gear. A loaded row whose base the content no longer has never
    // reached the sim: it is kept in its slot unless the sim put something there.
    let got = t.trade.map(|tr| tr.got);
    let priors = Priors::new(base, partner);
    // A new uid: traded in, or what the sim says made it (vendor stock, gamble, a drop).
    let source_of = |it: &ItemInstance| {
        if got.is_some_and(|g| g.items().contains(&it.uid)) {
            ItemSource::Trade
        } else if rec.loot_takes.rows().iter().any(|t| t.uid == it.uid) {
            ItemSource::PkLoot
        } else {
            source_of_origin(it.origin)
        }
    };
    let mut items = Vec::new();
    for (slot, it) in inv.bag.iter().enumerate().take(BAG_SIZE) {
        if let Some(it) = it
            && let Some(d) = item_dto(
                it,
                Place::Bag,
                slot as u16,
                priors.get(it.uid),
                source_of(it),
                db,
            )
        {
            items.push(d);
        }
    }
    for (slot, it) in inv.equipment.iter() {
        if let Some(d) = item_dto(
            it,
            Place::Equip,
            slot.index() as u16,
            priors.get(it.uid),
            source_of(it),
            db,
        ) {
            items.push(d);
        }
    }
    for (slot, it) in inv.companion.iter().enumerate() {
        if let Some(it) = it
            && let Some(d) = item_dto(
                it,
                Place::Companion,
                slot as u16,
                priors.get(it.uid),
                source_of(it),
                db,
            )
        {
            items.push(d);
        }
    }
    for d in &base.items {
        if db.item_bases.find(&d.base).is_none()
            && !items
                .iter()
                .any(|i| (i.place, i.slot) == (d.place, d.slot) || i.uid == d.uid)
        {
            items.push(d.clone());
        }
    }

    // Vendor marks, buy-back, journey and satchel.
    let (day, sold) = rec.goods.stock_marks();
    state.journey.stock = zone_key.map(|z| StockDto {
        day,
        zone: z.to_owned(),
        sold: sold.to_vec(),
    });
    state.journey.buy_back = rec
        .goods
        .buy_back
        .iter()
        .flatten()
        .filter_map(|it| {
            item_dto(
                it,
                Place::Bag,
                0,
                priors.get(it.uid),
                source_of_origin(it.origin),
                db,
            )
        })
        .collect();
    if let Some(z) = zone_key {
        state
            .journey
            .zones
            .insert(z.to_owned(), marks_of(&rec.journey));
    }
    state.journey.lands = BIOMES
        .iter()
        .enumerate()
        .filter(|(i, _)| rec.journey.lands & (1 << i) != 0)
        .map(|(_, b)| b.key.to_owned())
        .collect();
    state.journey.boon = rec.journey.boon.and_then(|b| {
        Some(BoonDto {
            id: db.boons.get(b.id.index())?.key.clone(),
            left: b.left.max(0.0) as u32,
        })
    });
    state.journey.satchel = rec.satchel.map(|s| SatchelDto {
        x: s.x,
        z: s.z,
        n: s.n,
        zone: zone_key.unwrap_or_default().to_owned(),
    });
    super::quests::write_journey(&rec.quests, &base.state.journey, &mut state.journey, db);
    state.journey.pets = pets_dto(&rec.pets, db);
    state.journey.book = super::book::book_dto(&rec.book, base.state.journey.book.as_ref(), db);
    // The ranks above are legal under this build's trees.
    state.journey.tree_version = base
        .state
        .journey
        .tree_version
        .max(tree_version(&base.class));
    state.journey.branches = branches_dto(db, rec.sheet.branches);
    state.journey.tree_refunded = rec.progress.tree_refunded;
    state.companion = companion_dto(&rec.companion, &base.state.companion, db);
    state.journey.codex = (0..db.aspects.len())
        .filter(|&i| rec.craft.codex.has(AspectId(i as u16)))
        .filter_map(|i| db.aspects.get(i).map(|a| a.key.clone()))
        .collect();

    let mut ledger = Vec::new();
    for (reason, amount) in rec.gold_flows.moved() {
        ledger.push(LedgerEntryDto {
            kind: LedgerKind::Gold,
            amount,
            item_uid: None,
            reference: Some(reason.key().to_owned()),
        });
    }
    for e in rec
        .craft_ledger
        .iter()
        .take(usize::from(rec.craft_ledger_len))
    {
        ledger.push(LedgerEntryDto {
            kind: LedgerKind::Craft,
            amount: -i64::from(e.gold_spent),
            item_uid: (e.item_uid != 0).then_some(e.item_uid),
            reference: Some(CraftOp::ledger_ref(e.op).to_owned()),
        });
    }
    for t in rec.loot_takes.rows() {
        ledger.push(LedgerEntryDto {
            kind: LedgerKind::PkLoot,
            amount: 1,
            item_uid: Some(t.uid),
            reference: Some(loot_ref(
                t.at_unix_ms,
                (t.giver != [0; 16]).then(|| id_string(&t.giver)).as_deref(),
            )),
        });
    }
    if let Some(tr) = t.trade {
        let other = id_string(&tr.partner);
        let entry = |amount: i64, item_uid: Option<u64>| LedgerEntryDto {
            kind: LedgerKind::Trade,
            amount,
            item_uid,
            reference: Some(other.clone()),
        };
        for &uid in tr.got.items() {
            ledger.push(entry(1, Some(uid)));
        }
        for &uid in tr.gave.items() {
            ledger.push(entry(-1, Some(uid)));
        }
        if tr.got.gold > 0 {
            ledger.push(entry(i64::from(tr.got.gold), None));
        }
        if tr.gave.gold > 0 {
            ledger.push(entry(-i64::from(tr.gave.gold), None));
        }
    }

    let (market, mail_claims) = market_of(rec, &priors, db, &mut ledger);

    // A loadout names gear by uid: a uid the character no longer owns (sold, traded) is
    // cleared, so a loadout never points at another character's item.
    for l in &mut state.loadouts {
        for uid in &mut l.gear {
            if *uid != 0 && !items.iter().any(|i| i.uid == *uid) {
                *uid = 0;
            }
        }
    }
    // The zone's value while the character is online. Sent with every save of a sorted
    // character, so a value that returns to the loaded one is written too.
    let reputation = (rec.quests.house != NONE).then_some(rec.quests.rep.max(0));
    CharacterSaveDto {
        character_id: base.character_id.clone(),
        epoch: t.epoch,
        seq: t.seq,
        requires_seq: t.requires_seq,
        reason: reason(t.reason),
        state,
        items,
        stash: base.stash.clone(),
        quests: super::quests::rows_of(&rec.quests, base, db),
        ledger,
        pk_kills: rec
            .pk
            .kills()
            .iter()
            .map(|k| PkKillDto {
                killer: base.character_id.clone(),
                victim: id_string(&k.victim),
                zone_key: zone_key.unwrap_or_default().to_owned(),
                lawful: k.lawful,
                reason: k.reason,
                at_unix_ms: k.at_unix_ms,
            })
            .collect(),
        vendettas: vendettas_of(base, &rec.pk, now_unix_ms),
        reputation,
        cup_points: rec.cup_points,
        saved_unix_ms: now_unix_ms,
        market,
        mail_claims,
    }
}
