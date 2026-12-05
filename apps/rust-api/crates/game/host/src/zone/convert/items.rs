//! Item instances, inventory, and prior-row lookup for saves.

use std::collections::BTreeMap;

use rb_game_ticket::mmo::{self, CharacterDto, ItemDto, ItemSource, Place};
use rb_sim_content::ContentDb;
use rb_sim_content::common::Rarity;
use rb_sim_content::ids::{AffixId, AspectId, ClassId, GemId, ItemBaseId, SkillId, UniqueId};
use rb_sim_world::rpg::inventory::{EquipSlot, Inventory};
use rb_sim_world::rpg::items::{
    ItemInstance, ItemOrigin, ItemQuality, MAX_DURABILITY, MAX_SOCKETS, ROLL_HALF, RolledAffix,
    RolledAspect, rarity_rank,
};

fn origin_of(s: ItemSource) -> ItemOrigin {
    match s {
        ItemSource::Vendor => ItemOrigin::Vendor,
        ItemSource::Quest => ItemOrigin::Quest,
        ItemSource::Starter => ItemOrigin::Starter,
        ItemSource::Craft => ItemOrigin::Craft,
        _ => ItemOrigin::Drop,
    }
}

/// The stored source of an item the sim made.
pub(super) fn source_of_origin(o: ItemOrigin) -> ItemSource {
    match o {
        ItemOrigin::Drop => ItemSource::Drop,
        ItemOrigin::Vendor => ItemSource::Vendor,
        ItemOrigin::Quest => ItemSource::Quest,
        ItemOrigin::Starter => ItemSource::Starter,
        ItemOrigin::Craft => ItemSource::Craft,
    }
}

fn quality_of(code: u8) -> ItemQuality {
    match code {
        1 => ItemQuality::Sacred,
        2 => ItemQuality::Ancestral,
        _ => ItemQuality::Normal,
    }
}

/// The sim item of a stored row. `None` when its base left the content (the row is then kept
/// as it was, see [`super::save_of`]). Unknown affixes, aspects and uniques are dropped. Stored
/// durability is scaled to the sim's 0..=[`MAX_DURABILITY`].
pub(crate) fn item_of(d: &ItemDto, db: &ContentDb) -> Option<ItemInstance> {
    let base = ItemBaseId(db.item_bases.find(&d.base)? as u16);
    let rarity = *Rarity::ALL.get(usize::from(d.rarity))?;
    let mut it = ItemInstance::new(d.uid, base, rarity, d.ilvl);
    it.quality = quality_of(d.quality);
    for a in &d.affixes {
        let Some(id) = db.affixes.find(&a.id) else {
            continue;
        };
        let skill = a
            .skill
            .as_deref()
            .and_then(|k| db.skills.find(k))
            .map(|i| SkillId(i as u16));
        let _ = it.push_affix(RolledAffix {
            id: AffixId(id as u16),
            roll: a.roll,
            greater: a.greater,
            skill,
        });
    }
    it.aspect = d.aspect.as_ref().and_then(|a| {
        Some(RolledAspect {
            id: AspectId(db.aspects.find(&a.id)? as u16),
            roll: a.roll,
        })
    });
    it.unique = d
        .unique_id
        .as_deref()
        .and_then(|k| db.uniques.find(k))
        .map(|i| UniqueId(i as u16));
    it.power_roll = d.power_roll.unwrap_or(ROLL_HALF);
    it.rare_name = d.rare_name;
    it.class_id = d
        .class
        .as_deref()
        .and_then(|k| db.classes.find(k))
        .map(|i| ClassId(i as u16));
    it.bound = d.bound;
    it.origin = origin_of(d.source);
    it.upgrade = d.upgrade.min(db.item_rules.crafting.max_upgrade());
    let sc = d.sockets.len().min(MAX_SOCKETS);
    it.socket_count = sc as u8;
    for (i, s) in d.sockets.iter().take(sc).enumerate() {
        it.sockets[i] = s
            .as_deref()
            .and_then(|k| db.gems.find(k))
            .map(|id| GemId(id as u16));
    }
    it.reroll_slot = d.reroll_slot;
    it.reroll_count = d.reroll_count;
    it.durability = if d.durability_max == 0 {
        MAX_DURABILITY
    } else {
        let scaled = u32::from(d.durability.min(d.durability_max)) * u32::from(MAX_DURABILITY)
            / u32::from(d.durability_max);
        scaled as u8
    };
    Some(it)
}

/// The stored row of a sim item at `place`/`slot`. `prior` is the last stored row of the uid
/// (its sockets, upgrade, set, source and durability scale are kept); a new uid gets `source`.
pub(crate) fn item_dto(
    it: &ItemInstance,
    place: Place,
    slot: u16,
    prior: Option<&ItemDto>,
    source: ItemSource,
    db: &ContentDb,
) -> Option<ItemDto> {
    let key = |s: Option<&String>| s.cloned();
    let base = db.item_bases.get(it.base.index())?.key.clone();
    let affixes = it
        .affixes()
        .iter()
        .filter_map(|a| {
            Some(mmo::AffixDto {
                id: db.affixes.get(a.id.index())?.key.clone(),
                roll: a.roll,
                greater: a.greater,
                skill: a
                    .skill
                    .and_then(|s| db.skills.get(s.index()).map(|d| d.key.clone())),
            })
        })
        .collect();
    let aspect = it.aspect.and_then(|a| {
        Some(mmo::AspectDto {
            id: db.aspects.get(a.id.index())?.key.clone(),
            roll: a.roll,
        })
    });
    let max = prior.map_or(u16::from(MAX_DURABILITY), |p| {
        if p.durability_max == 0 {
            u16::from(MAX_DURABILITY)
        } else {
            p.durability_max
        }
    });
    let durability =
        (u32::from(it.durability.min(MAX_DURABILITY)) * u32::from(max)).div_ceil(100) as u16;
    Some(ItemDto {
        uid: it.uid,
        place,
        slot,
        base,
        rarity: rarity_rank(it.rarity),
        ilvl: it.ilvl,
        quality: it.quality as u8,
        affixes,
        aspect,
        unique_id: it
            .unique
            .and_then(|u| db.uniques.get(u.index()).map(|d| d.key.clone())),
        set_id: it
            .unique
            .and_then(|u| db.uniques.get(u.index())?.set)
            .and_then(|s| db.item_sets.get(s.index()).map(|d| d.key.clone()))
            .or_else(|| prior.and_then(|p| key(p.set_id.as_ref()))),
        class: it
            .class_id
            .and_then(|c| db.classes.get(c.index()).map(|d| d.key.clone())),
        sockets: (0..usize::from(it.socket_count).min(MAX_SOCKETS))
            .map(|i| it.sockets[i].and_then(|g| db.gems.get(g.index()).map(|d| d.key.clone())))
            .collect(),
        upgrade: it.upgrade,
        durability: durability.min(max),
        durability_max: max,
        bound: it.bound,
        source: prior.map_or(source, |p| p.source),
        power_roll: (it.power_roll != ROLL_HALF).then_some(it.power_roll),
        rare_name: it.rare_name,
        reroll_slot: it.reroll_slot,
        reroll_count: it.reroll_count,
    })
}

/// Bag and gear of a loaded character.
pub(super) fn inventory_of(c: &CharacterDto, db: &ContentDb) -> Inventory {
    let mut inv = Inventory::new();
    for d in &c.items {
        let Some(it) = item_of(d, db) else { continue };
        match d.place {
            Place::Bag => {
                if let Some(s) = inv.bag.get_mut(usize::from(d.slot)) {
                    *s = Some(it);
                }
            }
            Place::Equip => {
                if let Some(&slot) = EquipSlot::ALL.get(usize::from(d.slot)) {
                    inv.equipment.set(slot, Some(it));
                }
            }
            Place::Companion => {
                if let Some(s) = inv.companion.get_mut(usize::from(d.slot)) {
                    *s = Some(it);
                }
            }
            Place::Stash | Place::Escrow => {}
        }
    }
    for (key, &n) in &c.state.materials {
        if let Some(i) = db.materials.find(key)
            && let Some(m) = inv.materials.get_mut(i)
        {
            *m = n;
        }
    }
    for (key, &n) in &c.state.gems {
        if let Some(i) = db.gems.find(key)
            && let Some(g) = inv.gems.get_mut(i)
        {
            *g = n;
        }
    }
    inv
}

/// Where the extra columns of an item come from: the loaded rows of this character, then
/// those of a trade partner (an item it gave), then the saved buy-back list.
pub(super) struct Priors<'a> {
    rows: BTreeMap<u64, &'a ItemDto>,
}

impl<'a> Priors<'a> {
    pub(super) fn new(base: &'a CharacterDto, partner: Option<&'a CharacterDto>) -> Self {
        let mut rows = BTreeMap::new();
        for c in partner.into_iter().chain(Some(base)) {
            for it in c.items.iter().chain(&c.state.journey.buy_back) {
                rows.insert(it.uid, it);
            }
        }
        // A mail taken in the zone puts its items into the bag (P21).
        for it in base.mail.iter().flat_map(|m| &m.items) {
            rows.entry(it.uid).or_insert(it);
        }
        Self { rows }
    }

    pub(super) fn get(&self, uid: u64) -> Option<&'a ItemDto> {
        self.rows.get(&uid).copied()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use rb_game_room::zone::TradeTicket;
    use rb_game_ticket::mmo::{LedgerKind, LoadoutDto};
    use rb_sim_world::rpg::inventory::EQUIP_SLOT_COUNT;
    use rb_sim_world::zone::systems::trade::TradeSide;

    use super::super::ids::parse_id;
    use super::super::test_support::{ZONE, character, db, row, sorted, ticket};
    use super::super::{record_of, save_of};
    use super::*;

    /// Load → record → save → load again: items, materials, buy-back, stock marks, journey,
    /// boon and satchel come back as they were.
    #[test]
    fn a_save_round_trips_every_item_and_journey_field() {
        let c = character();
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        // The sim side holds what the rows say.
        let inv = &rec.sheet.inventory;
        assert_eq!(inv.bag[0].unwrap().uid, 11);
        assert_eq!(inv.bag[32].unwrap().power_roll, 9000);
        assert_eq!(inv.equipment.get(EquipSlot::Chest).unwrap().durability, 46);
        assert_eq!(rec.goods.gold, 1234);
        assert_eq!(rec.goods.buy_back[0].unwrap().uid, 16);
        assert_eq!(rec.goods.stock_marks().0, 20_000);
        assert!(rec.journey.sites.has(700) && rec.journey.finds.has(2));
        assert!(!rec.journey.sites.has(1), "another zone's marks stay out");
        assert_eq!(rec.journey.attuned, 5);
        assert_eq!(rec.satchel.unwrap().n, 55);
        assert!(rec.sheet.boon.is_some());

        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        assert_eq!(sorted(save.items.clone()), sorted(c.items.clone()));
        assert_eq!(save.state.materials, c.state.materials);
        assert_eq!(save.state.journey, c.state.journey);
        assert_eq!(save.state.gold, c.state.gold);
        assert!(save.ledger.is_empty());

        // The saved state, loaded again, saves to the same thing (a fixed point).
        let mut again = c.clone();
        again.items = save.items.clone();
        again.state = save.state.clone();
        let rec2 = record_of(&again, db(), 0, Some(ZONE)).unwrap();
        let save2 = save_of(&again, &rec2, &ticket(2), db(), 0, Some(ZONE), None);
        assert_eq!(sorted(save2.items), sorted(save.items));
        assert_eq!(save2.state.journey, save.state.journey);
    }

    /// A save from before mounts (issue 211): ten-slot loadouts and no mount row. It loads with
    /// the mount slot empty, and a worn mount round-trips in slot 10.
    #[test]
    fn an_old_save_loads_with_an_empty_mount_slot() {
        let mut c = character();
        c.state.loadouts = vec![LoadoutDto {
            bar: vec![Some(db().skills.get(0).unwrap().key.clone())],
            gear: vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 13],
        }];
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        assert!(
            rec.sheet
                .inventory
                .equipment
                .get(EquipSlot::Mount)
                .is_none()
        );
        let l = rec.progress.loadouts[0].expect("the old loadout loads");
        assert_eq!(l.gear.len(), EQUIP_SLOT_COUNT);
        assert_eq!(
            l.gear[EquipSlot::Mount as usize],
            0,
            "and leaves the mount alone"
        );

        let steed = db().item_bases.find("paper_steed").unwrap();
        c.items
            .push(row(77, Place::Equip, EquipSlot::Mount as u16, steed));
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        assert_eq!(
            rec.sheet
                .inventory
                .equipment
                .get(EquipSlot::Mount)
                .map(|m| m.uid),
            Some(77)
        );
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        assert!(save.items.iter().any(|i| i.uid == 77
            && i.place == Place::Equip
            && usize::from(i.slot) == EquipSlot::Mount as usize));
    }

    /// What the zone changed reaches the save: loot, a sale (buy-back), wear, gold, materials.
    #[test]
    fn zone_changes_reach_the_save() {
        let c = character();
        let mut rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        let inv = &mut rec.sheet.inventory;
        // Sold the legendary: out of the bag, first in buy-back.
        let legendary = inv.bag[4].take().unwrap();
        rec.goods.buy_back[1] = rec.goods.buy_back[0];
        rec.goods.buy_back[0] = Some(legendary);
        // Looted a new item; the worn one wore down; spent a material.
        let mut loot = ItemInstance::new(99, ItemBaseId(0), Rarity::Magic, 3);
        loot.durability = 100;
        inv.bag[7] = Some(loot);
        // Bought from a vendor (the sim marks it).
        let mut bought = ItemInstance::new(98, ItemBaseId(0), Rarity::Common, 3);
        bought.origin = ItemOrigin::Vendor;
        inv.bag[8] = Some(bought);
        let mut worn = *inv.equipment.get(EquipSlot::Chest).unwrap();
        worn.durability = 10;
        inv.equipment.set(EquipSlot::Chest, Some(worn));
        inv.materials[0] = 0;
        rec.goods.gold = 34;
        rec.satchel = None;
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        let by = |u: u64| save.items.iter().find(|i| i.uid == u);
        assert!(by(12).is_none());
        assert_eq!(save.state.journey.buy_back[0].uid, 12);
        assert_eq!(save.state.journey.buy_back[0].aspect, c.items[1].aspect);
        assert_eq!(by(99).unwrap().slot, 7);
        assert_eq!(by(99).unwrap().source, ItemSource::Drop);
        assert_eq!(by(98).unwrap().source, ItemSource::Vendor);
        // A loaded vendor row stays vendor across load and save.
        assert_eq!(by(14).unwrap().source, ItemSource::Vendor);
        assert_eq!(
            (by(14).unwrap().durability, by(14).unwrap().durability_max),
            (8, 80)
        );
        assert_eq!(by(14).unwrap().sockets, c.items[3].sockets);
        assert!(
            !save
                .state
                .materials
                .contains_key(&db().materials.get(0).unwrap().key)
        );
        assert_eq!(save.state.gold, 34);
        assert!(save.state.journey.satchel.is_none());
    }

    /// The gold the sim counted by reason becomes one `Gold` ledger row each (P22).
    #[test]
    fn gold_flows_become_ledger_rows() {
        use rb_sim_world::zone::GoldReason;
        let c = character();
        let mut rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        rec.gold_flows.add(GoldReason::Loot, 40);
        rec.gold_flows.add(GoldReason::Repair, -7);
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        let rows: Vec<_> = save
            .ledger
            .iter()
            .map(|e| (e.kind, e.amount, e.reference.as_deref()))
            .collect();
        assert_eq!(
            rows,
            [
                (LedgerKind::Gold, 40, Some("loot")),
                (LedgerKind::Gold, -7, Some("repair")),
            ]
        );
    }

    /// A picked-up item another character had becomes a `pk-loot` row: when, and who had it.
    #[test]
    fn loot_takes_become_pk_loot_rows() {
        use rb_sim_world::zone::systems::loot::LootTake;
        let c = character();
        let mut rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        let take = LootTake {
            uid: 77,
            from: 5,
            giver: [1; 16],
            at_unix_ms: 1_800_000_000_000,
        };
        assert!(rec.loot_takes.push(take));
        assert!(rec.loot_takes.push(LootTake {
            uid: 78,
            giver: [0; 16],
            ..take
        }));
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        let rows: Vec<_> = save
            .ledger
            .iter()
            .map(|e| (e.kind, e.item_uid, e.reference.as_deref()))
            .collect();
        assert_eq!(
            rows,
            [
                (
                    LedgerKind::PkLoot,
                    Some(77),
                    Some("1800000000000 01010101-0101-0101-0101-010101010101")
                ),
                (LedgerKind::PkLoot, Some(78), Some("1800000000000")),
            ]
        );
    }

    /// A trade half: the items it got are rows of the partner (their columns kept), and the
    /// ledger names every uid and gold amount with the partner.
    #[test]
    fn a_trade_half_carries_its_ledger_and_the_partner_rows() {
        let c = character();
        let mut partner = character();
        partner.character_id = "0190a7a0-0000-7000-8000-000000000002".into();
        let mut gift = partner.items[0].clone();
        gift.uid = 501;
        gift.sockets = vec![None, None, None];
        partner.items = vec![gift.clone()];
        let mut rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        let given = rec.sheet.inventory.bag[0].take().unwrap();
        rec.sheet.inventory.bag[0] = item_of(&gift, db());
        let mut gave = TradeSide::EMPTY;
        let mut got = TradeSide::EMPTY;
        // TradeSide's item list is private to the sim: build it through a commit.
        {
            use rb_sim_world::zone::systems::trade::TradeCommit;
            let _ = TradeCommit::EMPTY;
        }
        gave.gold = 0;
        got.gold = 25;
        let mut t = ticket(3);
        t.requires_seq = 1;
        t.trade = Some(TradeTicket {
            id: 77,
            partner: parse_id(&partner.character_id).unwrap(),
            gave,
            got,
        });
        let save = save_of(&c, &rec, &t, db(), 0, Some(ZONE), Some(&partner));
        assert_eq!(save.requires_seq, 1);
        let row = save.items.iter().find(|i| i.uid == 501).unwrap();
        assert_eq!(
            row.sockets, gift.sockets,
            "the partner's row columns travel"
        );
        assert!(save.items.iter().all(|i| i.uid != given.uid));
        assert_eq!(save.ledger.len(), 1);
        assert_eq!(save.ledger[0].kind, LedgerKind::Trade);
        assert_eq!(save.ledger[0].amount, 25);
        assert_eq!(
            save.ledger[0].reference.as_deref(),
            Some(partner.character_id.as_str())
        );
    }

    #[test]
    fn season_ladder_quillwing_decodes_as_soulbound_unique_mount() {
        let dto = ItemDto {
            uid: 9001,
            place: Place::Escrow,
            slot: 0,
            base: "quillwing".into(),
            rarity: 4,
            ilvl: 1,
            quality: 0,
            affixes: Vec::new(),
            aspect: None,
            unique_id: None,
            set_id: None,
            class: None,
            sockets: Vec::new(),
            upgrade: 0,
            durability: 100,
            durability_max: 100,
            bound: true,
            source: ItemSource::Quest,
            power_roll: None,
            rare_name: None,
            reroll_slot: None,
            reroll_count: 0,
        };
        let it = item_of(&dto, db()).expect("quillwing decodes in room");
        assert_eq!(it.rarity, Rarity::Unique);
        assert!(it.bound);
        assert_eq!(it.origin, ItemOrigin::Quest);
        assert_eq!(rb_sim_world::rpg::items::mount_bonus(db(), &it), 0.4);
        assert!(rb_sim_world::rpg::items::item_effects(db(), &it).is_empty());
        let back =
            item_dto(&it, Place::Bag, 0, Some(&dto), ItemSource::Quest, db()).expect("round-trips");
        assert_eq!(back.base, "quillwing");
        assert_eq!(back.rarity, 4);
        assert!(back.bound);
        assert_eq!(back.source, ItemSource::Quest);
    }
}
