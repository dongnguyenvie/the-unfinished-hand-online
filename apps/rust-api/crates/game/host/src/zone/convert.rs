//! `CharacterDto` ⇄ `AvatarRecord` on the side runtime (mmo.md §4.3, §4.4).
//!
//! The record holds what the zone simulates: sheet (bag, gear, materials, tree, mastery),
//! position, life, xp, tonics, kills, progression, purse, vendor marks and buy-back, the
//! journey of this zone, the satchel, the quest log (`super::quests`), the mailbox and the
//! market operations (P21). The stash stays in the loaded DTO and is copied into every save. Items map by content key (M5); what the sim
//! does not carry (sockets, upgrade, set, source, the stored durability scale) is kept from the
//! loaded row of the same uid.

use std::collections::BTreeMap;

use rb_game_room::zone::{AvatarRecord, PkRecord, SatchelSpot, SaveReason, SaveTicket};
use rb_game_ticket::mmo::{
    self, BondDto, BoonDto, BranchesDto, CharacterDto, CharacterSaveDto, CompanionDto, EQUIP_SLOTS,
    ItemDto, ItemSource, LedgerEntryDto, LedgerKind, LoadoutDto, LookDto, MAIL_TITLE_REF,
    MailClaimDto, MailDto, MarketOpDto, PetEntryDto, PetsDto, PkKillDto, Place, RestDto,
    SatchelDto, StockDto, VendettaDto, ZoneKey, ZoneMarksDto, loot_ref, tree_version,
};
use rb_sim_content::ContentDb;
use rb_sim_content::common::BaseSlot;
use rb_sim_content::common::Rarity;
use rb_sim_content::ids::{
    AffixId, AspectId, BoonId, BranchId, ClassId, GemId, ItemBaseId, MasteryNodeId, MaterialId,
    PetId, SkillId, UniqueId,
};
use rb_sim_content::items::pack_look;
use rb_sim_netcode::zone::NAME_MAX;
use rb_sim_world::rpg::branch::{self, Branches};
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::{BAG_SIZE, EQUIP_SLOT_COUNT, EquipSlot, Inventory};
use rb_sim_world::rpg::items::{
    ItemInstance, ItemOrigin, ItemQuality, MAX_DURABILITY, MAX_SOCKETS, ROLL_HALF, RolledAffix,
    RolledAspect, rarity_rank,
};
use rb_sim_world::rpg::mastery::MasteryAlloc;
use rb_sim_world::rpg::stats::{Attributes, LEVEL_CAP};
use rb_sim_world::rpg::tree::{BAR_SIZE, NodeSource, Tree, TreeAllocation, build_tree};
use rb_sim_world::zone::systems::companion::CompanionSave;
use rb_sim_world::zone::systems::crafting::{CodexBitset, CraftOp, CraftProgress, FlagBitset};
use rb_sim_world::zone::systems::discover::{BITS, BoonState, Journey};
use rb_sim_world::zone::systems::mail::{MAIL_ITEMS, MailDelivery, Mailbox, NO_TITLE};
use rb_sim_world::zone::systems::market::{MAX_MARKET_PENDING, MarketKind};
use rb_sim_world::zone::systems::pets::{BOND_CAP, Bond, PetOrder, PetSave};
use rb_sim_world::zone::systems::progression::{self, LOADOUTS, Loadout};
use rb_sim_world::zone::systems::pvp::{PvpRestore, VENDETTAS, Vendetta};
use rb_sim_world::zone::systems::vendors::{BUY_BACK, Goods};
use rb_sim_world::zone::systems::zones::zone_bit;
use rb_sim_world::zone::terrain::biomes::BIOMES;
use rb_sim_world::zone::{NONE, ProgressState};

const ATTRS: [&str; 4] = ["might", "grace", "vigor", "mind"];

pub(crate) fn parse_id(s: &str) -> Result<[u8; 16], String> {
    uuid::Uuid::parse_str(s)
        .map(|u| *u.as_bytes())
        .map_err(|_| format!("bad uuid {s:?}"))
}

pub(super) fn id_string(id: &[u8; 16]) -> String {
    uuid::Uuid::from_bytes(*id).hyphenated().to_string()
}

// ---- Items --------------------------------------------------------------------------------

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
fn source_of_origin(o: ItemOrigin) -> ItemSource {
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
/// as it was, see [`save_of`]). Unknown affixes, aspects and uniques are dropped. Stored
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
fn inventory_of(c: &CharacterDto, db: &ContentDb) -> Inventory {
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

// ---- Journey ------------------------------------------------------------------------------

fn bits(set: &[u16], out: &mut rb_sim_world::zone::systems::discover::Bitset) {
    for &i in set {
        out.set(usize::from(i));
    }
}

fn list(set: &rb_sim_world::zone::systems::discover::Bitset) -> Vec<u16> {
    (0..BITS)
        .filter(|&i| set.has(i))
        .map(|i| i as u16)
        .collect()
}

fn journey_of(j: &mmo::JourneyDto, zone_key: Option<&str>, db: &ContentDb) -> Journey {
    let mut out = Journey::new();
    if let Some(m) = zone_key.and_then(|k| j.zones.get(k)) {
        bits(&m.sites, &mut out.sites);
        bits(&m.finds, &mut out.finds);
        bits(&m.known_sites, &mut out.known_sites);
        bits(&m.known_finds, &mut out.known_finds);
        out.attuned = m.attuned.unwrap_or(NONE);
    }
    for land in &j.lands {
        if let Some(i) = BIOMES.iter().position(|b| b.key == land) {
            out.lands |= 1 << i;
        }
    }
    out.boon = j.boon.as_ref().and_then(|b| {
        Some(BoonState {
            id: BoonId(db.boons.find(&b.id)? as u16),
            left: b.left as f32,
        })
    });
    out
}

fn marks_of(j: &Journey) -> ZoneMarksDto {
    ZoneMarksDto {
        sites: list(&j.sites),
        finds: list(&j.finds),
        known_sites: list(&j.known_sites),
        known_finds: list(&j.known_finds),
        attuned: (j.attuned != NONE).then_some(j.attuned),
    }
}

/// The saved ranks hold more than the class's starting skills and the chosen branch's `basic` at
/// rank 1, so a refund gives
/// points back. Read from the keys: ranks of a skill the content no longer has count too.
fn spent_beyond_start(
    db: &ContentDb,
    class: ClassId,
    basic: Option<SkillId>,
    ranks: &BTreeMap<String, u8>,
) -> bool {
    let start = db
        .classes
        .get(class.index())
        .map_or(&[][..], |c| c.start.as_slice());
    ranks.iter().any(|(key, &rank)| {
        let starts = start
            .iter()
            .chain(&basic)
            .any(|s| db.skills.get(s.index()).is_some_and(|d| d.key == *key));
        rank > u8::from(starts)
    })
}

/// Branches the content no longer has are no choice.
fn branches_from(db: &ContentDb, d: Option<&BranchesDto>) -> Branches {
    let id = |key: &str| db.branches.find(key).map(|i| BranchId(i as u16));
    d.map_or_else(Branches::default, |d| Branches {
        main: id(&d.main),
        second: d.second.as_deref().and_then(id),
    })
}

fn branches_dto(db: &ContentDb, b: Branches) -> Option<BranchesDto> {
    let key = |b: BranchId| db.branches.get(b.index()).map(|d| d.key.clone());
    Some(BranchesDto {
        main: key(b.main?)?,
        second: b.second.and_then(key),
    })
}

fn tree_from(db: &ContentDb, def: &Tree, ranks: &BTreeMap<String, u8>) -> TreeAllocation {
    let mut tree = TreeAllocation::new();
    for (key, &rank) in ranks {
        if let Some(n) = def.find(db, key) {
            let max = def.get(n).map_or(0, |d| d.max);
            tree.set_rank(n, rank.min(max));
        }
    }
    tree
}

fn ranks_of(db: &ContentDb, def: &Tree, alloc: &TreeAllocation) -> BTreeMap<String, u8> {
    let mut ranks = BTreeMap::new();
    for n in def.nodes() {
        let r = alloc.rank(n.index);
        if r > 0
            && let Some(k) = node_key(db, n.source)
        {
            ranks.insert(k, r);
        }
    }
    ranks
}

fn attributes_from(map: &BTreeMap<String, u16>) -> Attributes {
    let attr = |k: &str| map.get(k).copied().unwrap_or(0);
    Attributes {
        might: attr(ATTRS[0]),
        grace: attr(ATTRS[1]),
        vigor: attr(ATTRS[2]),
        mind: attr(ATTRS[3]),
    }
}

/// Writes `a` over `map`; a zero is only written where the key already was.
fn put_attributes(map: &mut BTreeMap<String, u16>, a: Attributes) {
    for (k, v) in ATTRS.into_iter().zip([a.might, a.grace, a.vigor, a.mind]) {
        if v > 0 || map.contains_key(k) {
            map.insert(k.to_owned(), v);
        }
    }
}

fn bar_from(db: &ContentDb, keys: &[Option<String>]) -> [Option<SkillId>; BAR_SIZE] {
    let mut bar = [None; BAR_SIZE];
    for (slot, key) in bar.iter_mut().zip(keys) {
        *slot = key
            .as_deref()
            .and_then(|k| db.skills.find(k))
            .map(|i| SkillId(i as u16));
    }
    bar
}

fn bar_keys(db: &ContentDb, bar: &[Option<SkillId>; BAR_SIZE]) -> Vec<Option<String>> {
    bar.iter()
        .map(|s| s.and_then(|s| db.skills.get(s.index()).map(|d| d.key.clone())))
        .collect()
}

/// A saved loadout; `None` for an empty slot.
fn loadout_from(db: &ContentDb, l: &LoadoutDto) -> Option<Loadout> {
    if l.bar.is_empty() {
        return None;
    }
    let mut gear = [0; EQUIP_SLOT_COUNT];
    for (slot, &uid) in gear.iter_mut().zip(&l.gear) {
        *slot = uid;
    }
    Some(Loadout {
        bar: bar_from(db, &l.bar),
        gear,
    })
}

fn loadout_dto(db: &ContentDb, l: Option<&Loadout>) -> LoadoutDto {
    let Some(l) = l else {
        return LoadoutDto::default();
    };
    debug_assert_eq!(EQUIP_SLOTS.len(), EQUIP_SLOT_COUNT);
    LoadoutDto {
        bar: bar_keys(db, &l.bar),
        gear: l.gear.to_vec(),
    }
}

/// The progression state of a loaded character at `now_unix_ms`: the time since its last save
/// was spent offline and fills the rested pool (§13.1).
fn progress_of(
    c: &CharacterDto,
    db: &ContentDb,
    sheet: &CharacterSheet,
    now_unix_ms: u64,
) -> ProgressState {
    let st = &c.state;
    let offline_ms = match st.rest.saved_unix_ms {
        0 => 0,
        saved => now_unix_ms.saturating_sub(saved),
    };
    let need = progression::xp_needed(db, sheet.level, sheet.mastery_level);
    let mut loadouts = [None; LOADOUTS];
    for (slot, l) in loadouts.iter_mut().zip(&st.loadouts) {
        *slot = loadout_from(db, l);
    }
    ProgressState {
        mastery_xp: st.mastery_xp,
        rested_xp: progression::rested_after(db, need, st.rested_xp, offline_ms),
        loadouts,
        meditation_day: st.rest.meditation_day,
        meditation_s: st.rest.meditation_s,
        account_max_level: u8::try_from(c.account_max_level).unwrap_or(u8::MAX),
        tree_refunded: st.journey.tree_refunded,
    }
}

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

// ---- The story companion ---------------------------------------------------------------------

/// The sim form of `state.companion`; a role or node the content no longer has drops out (the
/// sim drops picks the tree no longer allows).
fn companion_of(d: &CompanionDto, db: &ContentDb) -> CompanionSave {
    let mut out = CompanionSave {
        role: db.companions.find(&d.role).map_or(0, |i| i as u8),
        down_s: d.down_s,
        hp: if d.hp > 0.0 { d.hp } else { 1.0 },
        ..CompanionSave::EMPTY
    };
    for (role, picks) in db.companions.rows().iter().zip(out.picks.iter_mut()) {
        let Some(taken) = d.nodes.get(&role.key) else {
            continue;
        };
        for (n, node) in role.nodes.iter().enumerate().take(8) {
            if taken.contains(&node.key) {
                *picks |= 1 << n;
            }
        }
    }
    out
}

/// `state.companion` of a save. A character that never touched its companion keeps the record it
/// came with.
fn companion_dto(s: &CompanionSave, base: &CompanionDto, db: &ContentDb) -> CompanionDto {
    if *s == CompanionSave::EMPTY && *base == CompanionDto::default() {
        return CompanionDto::default();
    }
    let mut nodes = BTreeMap::new();
    for (role, &picks) in db.companions.rows().iter().zip(s.picks.iter()) {
        let taken: Vec<String> = role
            .nodes
            .iter()
            .enumerate()
            .filter(|(n, _)| *n < 8 && picks & (1 << n) != 0)
            .map(|(_, node)| node.key.clone())
            .collect();
        if !taken.is_empty() {
            nodes.insert(role.key.clone(), taken);
        }
    }
    CompanionDto {
        role: db
            .companions
            .get(usize::from(s.role))
            .map_or_else(String::new, |r| r.key.clone()),
        nodes,
        down_s: s.down_s.clamp(0.0, 600.0),
        hp: s.hp.clamp(0.0, 1.0),
    }
}

// ---- Tamer companions ------------------------------------------------------------------------

/// The sim form of `journey.pets`; unknown keys (a companion that left the content) drop out.
fn pets_of(p: Option<&PetsDto>, db: &ContentDb) -> PetSave {
    let mut out = PetSave::EMPTY;
    let Some(p) = p else {
        return out;
    };
    out.order = PetOrder::from_u8(p.order)
        .filter(|o| *o != PetOrder::Heel)
        .unwrap_or_default();
    for (o, e) in out.roster.iter_mut().zip(&p.roster) {
        *o = e.as_ref().and_then(|e| {
            let id = PetId(db.pets.find(&e.pet)? as u16);
            let hp = if e.hp.is_finite() {
                e.hp.clamp(0.0, 1.0)
            } else {
                1.0
            };
            let left = if e.respawn_s.is_finite() {
                e.respawn_s.clamp(0.0, 600.0)
            } else {
                0.0
            };
            Some((id, hp, left))
        });
    }
    for (o, key) in out.picks.iter_mut().zip(&p.picks) {
        *o = db.pets.find(key).map(|i| PetId(i as u16));
    }
    if p.gone_s.is_finite() {
        out.gone_s = p.gone_s.clamp(0.0, 600.0);
    }
    for (key, b) in &p.bonds {
        if let Some(i) = db.pets.find(key)
            && let Some(slot) = out.bonds.get_mut(i)
        {
            *slot = Bond {
                level: b.level.clamp(1, BOND_CAP),
                xp: b.xp,
            };
        }
    }
    out
}

/// `journey.pets` of a save; `None` for a character that never kept a companion.
fn pets_dto(p: &PetSave, db: &ContentDb) -> Option<PetsDto> {
    let any_roster = p.roster.iter().any(Option::is_some);
    let any_bond = p.bonds.iter().any(|b| *b != Bond::START);
    let any_order = p.picks.iter().any(Option::is_some) || p.gone_s > 0.0;
    if !any_roster && !any_bond && !any_order {
        return None;
    }
    let roster = p
        .roster
        .iter()
        .map(|e| {
            e.and_then(|(id, hp, left)| {
                Some(PetEntryDto {
                    pet: db.pets.get(id.index())?.key.clone(),
                    hp,
                    respawn_s: left,
                })
            })
        })
        .collect();
    let bonds = p
        .bonds
        .iter()
        .enumerate()
        .filter(|(_, b)| **b != Bond::START)
        .filter_map(|(i, b)| {
            Some((
                db.pets.get(i)?.key.clone(),
                BondDto {
                    level: b.level,
                    xp: b.xp,
                },
            ))
        })
        .collect();
    let pick = |id: &Option<PetId>| {
        id.and_then(|id| db.pets.get(id.index()))
            .map_or_else(String::new, |d| d.key.clone())
    };
    let picks = if p.picks.iter().any(Option::is_some) {
        p.picks.iter().map(pick).collect()
    } else {
        Vec::new()
    };
    Some(PetsDto {
        roster,
        order: p.order as u8,
        bonds,
        picks,
        gone_s: p.gone_s,
    })
}

// ---- Mail and market (P21) ------------------------------------------------------------------

/// The sim form of a stored mail; `None` when its gold does not fit the sim purse, it carries
/// more items than a mail may, or an item's base left the content (it then stays in Postgres).
pub(crate) fn mail_delivery_of(m: &MailDto, db: &ContentDb) -> Option<MailDelivery> {
    let id = parse_id(&m.id).ok()?;
    if m.items.len() > MAIL_ITEMS {
        return None;
    }
    let mut d = MailDelivery {
        id,
        kind: m.kind,
        gold: u32::try_from(m.gold).ok()?,
        title: mail_title(m, db),
        ..MailDelivery::EMPTY
    };
    for (k, it) in m.items.iter().enumerate() {
        d.items[k] = Some(item_of(it, db)?);
    }
    Some(d)
}

/// The title a mail grants (`ref` `title:<key>`, season rewards, P26); a key the content no
/// longer has grants nothing.
fn mail_title(m: &MailDto, db: &ContentDb) -> u16 {
    m.reference
        .as_deref()
        .and_then(|r| r.strip_prefix(MAIL_TITLE_REF))
        .and_then(|k| db.titles.find(k))
        .and_then(|i| u16::try_from(i).ok())
        .unwrap_or(NO_TITLE)
}

/// The mailbox of the unclaimed mail at entry, oldest first; what does not fit waits.
fn mailbox_of(mail: &[MailDto], db: &ContentDb) -> Mailbox {
    let mut b = Mailbox::EMPTY;
    for m in mail {
        if let Some(d) = mail_delivery_of(m, db) {
            let _ = b.put(&d);
        }
    }
    b
}

/// The search score of a listed item (`market_listings.power`): item level, rarity and
/// upgrade, so `sort=power` puts the strongest first.
fn market_power(it: &ItemInstance) -> u32 {
    u32::from(it.ilvl) + 25 * u32::from(rarity_rank(it.rarity)) + 5 * u32::from(it.upgrade)
}

/// The market operations and mail claims of `rec` with their ledger entries (§13.7).
fn market_of(
    rec: &AvatarRecord,
    priors: &Priors<'_>,
    db: &ContentDb,
    ledger: &mut Vec<LedgerEntryDto>,
) -> (Vec<MarketOpDto>, Vec<MailClaimDto>) {
    let mut ops = Vec::new();
    for e in rec.market.iter().take(usize::from(rec.market_len)) {
        let listing = id_string(&e.listing);
        match e.kind {
            MarketKind::List => {
                let Some(it) = e.item else { continue };
                let Some(item) = item_dto(
                    &it,
                    Place::Escrow,
                    0,
                    priors.get(it.uid),
                    source_of_origin(it.origin),
                    db,
                ) else {
                    continue;
                };
                let slot_kind = db
                    .item_bases
                    .get(it.base.index())
                    .and_then(|b| BaseSlot::ALL.iter().position(|s| *s == b.slot))
                    .unwrap_or(0) as u8;
                ledger.push(LedgerEntryDto {
                    kind: LedgerKind::MarketList,
                    amount: -i64::from(e.fee),
                    item_uid: Some(it.uid),
                    reference: Some(listing.clone()),
                });
                ops.push(MarketOpDto::List {
                    listing,
                    item: Box::new(item),
                    price: u64::from(e.price),
                    fee: u64::from(e.fee),
                    slot_kind,
                    power: market_power(&it),
                });
            }
            MarketKind::Buy => {
                ledger.push(LedgerEntryDto {
                    kind: LedgerKind::MarketBuy,
                    amount: -i64::from(e.price),
                    item_uid: None,
                    reference: Some(listing.clone()),
                });
                ops.push(MarketOpDto::Buy {
                    hold: e.hold,
                    listing,
                    price: u64::from(e.price),
                });
            }
            MarketKind::Cancel => {
                ledger.push(LedgerEntryDto {
                    kind: LedgerKind::MarketCancel,
                    amount: 0,
                    item_uid: None,
                    reference: Some(listing.clone()),
                });
                ops.push(MarketOpDto::Cancel { listing });
            }
        }
    }
    let mut claims = Vec::new();
    for c in rec
        .mail_claims
        .iter()
        .take(usize::from(rec.mail_claims_len))
    {
        let mail_id = id_string(&c.id);
        ledger.push(LedgerEntryDto {
            kind: LedgerKind::MailClaim,
            amount: i64::from(c.gold),
            item_uid: None,
            reference: Some(mail_id.clone()),
        });
        for &uid in c.uids() {
            ledger.push(LedgerEntryDto {
                kind: LedgerKind::MailClaim,
                amount: 1,
                item_uid: Some(uid),
                reference: Some(mail_id.clone()),
            });
        }
        claims.push(MailClaimDto {
            mail_id,
            gold: u64::from(c.gold),
            items: c.uids().to_vec(),
        });
    }
    (ops, claims)
}

/// FNV-1a 64 of `s`, never 0: the sim's stable number for a character or a guild.
fn stable_key(s: &str) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for b in s.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3);
    }
    h.max(1)
}

/// The PK record of a loaded character (P27): mode, decay, the character and guild numbers,
/// and the live vendettas.
fn pk_of(c: &CharacterDto, now_ms: u64) -> PkRecord {
    let mut pk = PkRecord {
        restore: PvpRestore {
            mode: c.state.pk_mode,
            decay_s: c.state.pk_decay_s,
            key: stable_key(&c.character_id),
            guild: c
                .guild_id
                .as_deref()
                .map_or(0, |g| (stable_key(g) as u32).max(1)),
            guild_house: c.guild_house.map_or(NONE, u16::from),
            vendettas: [Vendetta::EMPTY; VENDETTAS],
            wanderer: c.wanderer,
            scraper: c.scraper,
        },
        ..PkRecord::default()
    };
    let live = c.vendettas.iter().filter(|v| v.until_unix_ms > now_ms);
    for (k, v) in live.take(VENDETTAS).enumerate() {
        let Ok(target) = parse_id(&v.target) else {
            continue;
        };
        pk.restore.vendettas[k] = Vendetta {
            target: stable_key(&v.target),
            until_ms: v.until_unix_ms,
        };
        pk.vendetta_targets[k] = target;
    }
    pk
}

/// The live vendettas of a save: a vendetta loaded keeps its row id, a new one gets one.
fn vendettas_of(base: &CharacterDto, pk: &PkRecord, now_ms: u64) -> Vec<VendettaDto> {
    let mut out = Vec::new();
    for (v, target) in pk.restore.vendettas.iter().zip(&pk.vendetta_targets) {
        if !v.live(now_ms) || *target == [0; 16] {
            continue;
        }
        let target = id_string(target);
        let id = base
            .vendettas
            .iter()
            .find(|d| d.target == target)
            .map_or_else(
                || uuid::Uuid::now_v7().hyphenated().to_string(),
                |d| d.id.clone(),
            );
        out.push(VendettaDto {
            id,
            target,
            until_unix_ms: v.until_ms,
        });
    }
    out
}

/// Bit [`zone_bit`] of every overworld zone where the character attuned a waystone (§5.4).
fn ways_of(j: &mmo::JourneyDto) -> u64 {
    let mut ways = 0;
    for (key, marks) in &j.zones {
        if marks.attuned.is_none() {
            continue;
        }
        if let Some(ZoneKey::Overworld { zx, zz }) = ZoneKey::parse(key)
            && let Some(bit) = zone_bit(zx, zz)
        {
            ways |= 1 << bit;
        }
    }
    ways
}

/// The avatar's look word (`items::pack_look`). An unknown or empty key is the default; a
/// member of a house wears its cloak instead of the one picked at creation.
fn look_word(db: &ContentDb, look: &LookDto, house: Option<u8>) -> u32 {
    let id = |key: &str| db.looks.find(key).map(|i| i as u16);
    let shape = |key: &str| db.looks.find(key).map_or(0, |i| db.looks.rows()[i].shape);
    let house_cloak = house.and_then(|h| {
        db.looks
            .rows()
            .iter()
            .position(|l| l.house.is_some_and(|id| id.index() == usize::from(h)))
    });
    pack_look(
        id(&look.tunic).unwrap_or(0),
        id(&look.hair).unwrap_or(0),
        house_cloak.map(|i| i as u16).or_else(|| id(&look.cloak)),
        shape(&look.face),
        shape(&look.hair_style),
    )
}

/// `name` cut at `NAME_MAX` bytes on a char boundary.
fn name_bytes(name: &str) -> ([u8; NAME_MAX], u8) {
    let mut n = name.len().min(NAME_MAX);
    while !name.is_char_boundary(n) {
        n -= 1;
    }
    let mut out = [0; NAME_MAX];
    out[..n].copy_from_slice(&name.as_bytes()[..n]);
    (out, n as u8)
}

/// The part of the saved gold the zone carries.
fn purse(gold: u64) -> u32 {
    u32::try_from(gold).unwrap_or(u32::MAX)
}

/// The save key of a tree node (`strike`, `strike+`, `strike:a`, a passive key).
fn node_key(db: &ContentDb, src: NodeSource) -> Option<String> {
    let skill = |s: SkillId| db.skills.get(s.index()).map(|d| d.key.as_str());
    Some(match src {
        NodeSource::Skill(s) => skill(s)?.to_owned(),
        NodeSource::Enhance(s) => format!("{}+", skill(s)?),
        NodeSource::Upgrade { skill: s, branch } => {
            format!("{}:{}", skill(s)?, if branch == 0 { 'a' } else { 'b' })
        }
        NodeSource::Passive(p) => db.passives.get(p.index())?.key.clone(),
        NodeSource::Key(k) => db.key_passives.get(k.index())?.key.clone(),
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

/// Where the extra columns of an item come from: the loaded rows of this character, then
/// those of a trade partner (an item it gave), then the saved buy-back list.
struct Priors<'a> {
    rows: BTreeMap<u64, &'a ItemDto>,
}

impl<'a> Priors<'a> {
    fn new(base: &'a CharacterDto, partner: Option<&'a CharacterDto>) -> Self {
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

    fn get(&self, uid: u64) -> Option<&'a ItemDto> {
        self.rows.get(&uid).copied()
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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use rb_game_ticket::mmo::{CharacterStateDto, JourneyDto, LookDto, TallyDto};
    use rb_sim_content::Content;
    use rb_sim_content::common::Attr;

    use super::*;

    fn content() -> Content {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../../content/gen/content.bin"
        );
        Content::decode(&std::fs::read(path).expect("run `pnpm generate` first")).unwrap()
    }

    /// What progression changes survives a save and the next load, and the time in between
    /// fills the rested pool.
    #[test]
    fn progression_round_trips_and_rests_offline() {
        let content = content();
        let db = &content.db;
        let id = "00000000-0000-4000-8000-000000000001".to_owned();
        let dto = CharacterDto {
            character_id: id.clone(),
            user_id: id,
            name: "Wren".into(),
            class: db.classes.get(0).unwrap().key.clone(),
            look: LookDto::default(),
            realm: 0,
            account_max_level: 99,
            lease_epoch: 1,
            state: CharacterStateDto {
                level: 99,
                xp: 0,
                gold: 1,
                skill_ranks: BTreeMap::new(),
                bonus_points: 0,
                stat_points: 0,
                attributes: BTreeMap::new(),
                mastery_level: 3,
                mastery_xp: 5,
                mastery_board: BTreeMap::from([("keen_point".to_owned(), 2)]),
                loadouts: Vec::new(),
                world_tier: 1,
                rested_xp: 0,
                rest: RestDto::default(),
                bar: vec![None; BAR_SIZE],
                materials: BTreeMap::new(),
                gems: BTreeMap::new(),
                potions: 0,
                potion_tier: 0,
                companion: Default::default(),
                journey: JourneyDto::default(),
                flags: Vec::new(),
                tally: TallyDto::default(),
                faction: None,
                pk_mode: 0,
                pk_points: 0,
                pk_decay_s: 0,
                zone_key: "ow:0:0".into(),
                pos_x: 0.0,
                pos_z: 0.0,
                hp: 1,
                resource: 0,
                played_s: 0,
            },
            items: Vec::new(),
            stash: Vec::new(),
            quests: Vec::new(),
            done_quests: Vec::new(),
            vendettas: Vec::new(),
            party_id: None,
            guild_id: None,
            guild_house: None,
            reputation: 0,
            guild_rank: 0,
            mail: Vec::new(),
            market_open: 0,
            entry: None,
            announce_login: false,
            wanderer: false,
            scraper: false,
        };
        let saved_at = 1_000_000;
        let mut rec = record_of(&dto, db, saved_at, None).unwrap();
        // Never saved before: nothing rested. 98 levels of points are unspent.
        assert_eq!(rec.progress.rested_xp, 0);
        assert_eq!(rec.sheet.stat_points, 490);
        rec.sheet.attributes.set(Attr::Grace, 7);
        rec.sheet.stat_points -= 7;
        let class = rec.sheet.class_id;
        let start = db.classes.get(class.index()).unwrap().start[0];
        let node = build_tree(db, class).find_skill_node(start).unwrap();
        rec.sheet.tree.set_rank(node, 1);
        let mut gear = [0; EQUIP_SLOT_COUNT];
        gear[8] = 42;
        // The loadout names an item the character owns (a save clears unowned uids).
        rec.sheet.inventory.bag[0] = Some(rb_sim_world::rpg::items::ItemInstance::new(
            42,
            rb_sim_content::ids::ItemBaseId(0),
            rb_sim_content::common::Rarity::Common,
            1,
        ));
        // Only the second slot is used.
        rec.progress.loadouts[1] = Some(Loadout {
            bar: rec.sheet.bar,
            gear,
        });
        rec.progress.meditation_day = 9;
        rec.progress.meditation_s = 600;

        let ticket = SaveTicket {
            slot: 0,
            character_id: rec.character_id,
            epoch: 1,
            seq: 1,
            reason: SaveReason::Leave,
            requires_seq: 0,
            trade: None,
            transfer: None,
        };
        let save = save_of(&dto, &rec, &ticket, db, saved_at, None, None);
        let mut next = dto.clone();
        next.state = save.state;
        next.items = save.items;
        let eight_hours = 8 * 3_600_000;
        let back = record_of(&next, db, saved_at + eight_hours, None).unwrap();
        assert_eq!(back.sheet, rec.sheet);
        let rested = progression::xp_needed(db, 99, 3) * 5 / 100;
        assert_eq!(
            back.progress,
            ProgressState {
                rested_xp: rested,
                ..rec.progress
            }
        );
    }
}

#[cfg(test)]
mod item_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::sync::OnceLock;

    use rb_game_room::zone::TradeTicket;
    use rb_game_ticket::mmo::{
        AffixDto, AspectDto, BAR_SIZE, CharacterStateDto, FILL_AT_LOAD, JourneyDto, LookDto,
        TallyDto,
    };
    use rb_sim_content::Content;
    use rb_sim_world::zone::systems::trade::TradeSide;

    use super::*;

    fn db() -> &'static ContentDb {
        static C: OnceLock<Content> = OnceLock::new();
        &C.get_or_init(|| {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../../../content/gen/content.bin"
            );
            let bytes = std::fs::read(path)
                .expect("content/gen/content.bin missing; run `pnpm generate:content` first");
            Content::decode(&bytes).expect("valid content.bin")
        })
        .db
    }

    const CHAR: &str = "0190a7a0-0000-7000-8000-000000000001";
    const USER: &str = "0190a7a0-0000-7000-8000-0000000000aa";
    const ZONE: &str = "ow:0:0";

    fn row(uid: u64, place: Place, slot: u16, base: usize) -> ItemDto {
        let db = db();
        ItemDto {
            uid,
            place,
            slot,
            base: db.item_bases.get(base).unwrap().key.clone(),
            rarity: 0,
            ilvl: 7,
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
            bound: false,
            source: ItemSource::Drop,
            power_roll: None,
            rare_name: None,
            reroll_slot: None,
            reroll_count: 0,
        }
    }

    /// A character with every kind of saved item state: a rare with affixes (one greater, one
    /// with a skill) and a name, a legendary with an aspect, a sacred unique with a power
    /// roll, a worn item at 37/80 durability with sockets and an upgrade, a bound starter;
    /// materials, a buy-back entry, today's stock marks, this zone's journey, a boon and a
    /// satchel.
    fn character() -> CharacterDto {
        let db = db();
        let mut rare = row(11, Place::Bag, 0, 0);
        rare.rarity = 2;
        rare.rare_name = Some([3, 9]);
        rare.affixes = vec![
            AffixDto {
                id: db.affixes.get(0).unwrap().key.clone(),
                roll: 1234,
                greater: true,
                skill: None,
            },
            AffixDto {
                id: db.affixes.get(1).unwrap().key.clone(),
                roll: 65535,
                greater: false,
                skill: Some(db.skills.get(0).unwrap().key.clone()),
            },
        ];
        let mut legendary = row(12, Place::Bag, 4, 1);
        legendary.rarity = 3;
        legendary.aspect = Some(AspectDto {
            id: db.aspects.get(0).unwrap().key.clone(),
            roll: 40000,
        });
        let mut unique = row(13, Place::Bag, 32, 2);
        unique.rarity = 4;
        unique.quality = 1;
        unique.unique_id = Some(db.uniques.get(0).unwrap().key.clone());
        unique.power_roll = Some(9000);
        let mut worn = row(14, Place::Equip, 1, 3);
        worn.durability = 37;
        worn.durability_max = 80;
        worn.sockets = vec![Some("vermilion_grain".into()), None];
        worn.upgrade = 4;
        worn.set_id = Some("set_a".into());
        worn.class = Some(db.classes.get(0).unwrap().key.clone());
        worn.source = ItemSource::Vendor;
        let mut starter = row(15, Place::Equip, 8, 4);
        starter.bound = true;
        starter.source = ItemSource::Starter;
        let mut sold = row(16, Place::Bag, 0, 5);
        sold.rarity = 1;
        let mut zones = BTreeMap::new();
        zones.insert(
            ZONE.to_owned(),
            ZoneMarksDto {
                sites: vec![0, 5, 700],
                finds: vec![2],
                known_sites: vec![9],
                known_finds: vec![3, 4],
                attuned: Some(5),
            },
        );
        zones.insert(
            "ow:1:0".to_owned(),
            ZoneMarksDto {
                sites: vec![1],
                ..ZoneMarksDto::default()
            },
        );
        let mut materials = BTreeMap::new();
        materials.insert(db.materials.get(0).unwrap().key.clone(), 12);
        materials.insert(db.materials.get(2).unwrap().key.clone(), 1);
        let mut sold_marks = vec![0u8; 64];
        sold_marks[3] = 0b101;
        CharacterDto {
            character_id: CHAR.into(),
            user_id: USER.into(),
            name: "Ink".into(),
            class: db.classes.get(0).unwrap().key.clone(),
            look: LookDto::default(),
            realm: 0,
            account_max_level: 9,
            lease_epoch: 4,
            state: CharacterStateDto {
                level: 9,
                xp: 17,
                gold: 1234,
                skill_ranks: BTreeMap::new(),
                bonus_points: 0,
                stat_points: 0,
                attributes: BTreeMap::new(),
                mastery_level: 0,
                mastery_xp: 0,
                mastery_board: BTreeMap::new(),
                loadouts: Vec::new(),
                world_tier: 1,
                rested_xp: 0,
                rest: RestDto::default(),
                bar: vec![None; BAR_SIZE],
                materials,
                gems: BTreeMap::new(),
                potions: 3,
                potion_tier: 1,
                companion: Default::default(),
                journey: JourneyDto {
                    zones,
                    lands: vec![BIOMES[0].key.to_owned(), BIOMES[3].key.to_owned()],
                    boon: Some(BoonDto {
                        id: db.boons.get(0).unwrap().key.clone(),
                        left: 30,
                    }),
                    satchel: Some(SatchelDto {
                        x: 4.0,
                        z: -2.0,
                        n: 55,
                        zone: ZONE.into(),
                    }),
                    stock: Some(StockDto {
                        day: 20_000,
                        zone: ZONE.into(),
                        sold: sold_marks,
                    }),
                    buy_back: vec![sold],
                    tier_unlocked: 1,
                    tree_version: tree_version("warden"),
                    ..JourneyDto::default()
                },
                flags: Vec::new(),
                tally: TallyDto::default(),
                faction: None,
                pk_mode: 0,
                pk_points: 0,
                pk_decay_s: 0,
                zone_key: ZONE.into(),
                pos_x: 1.0,
                pos_z: 2.0,
                hp: FILL_AT_LOAD,
                resource: -1,
                played_s: 0,
            },
            items: vec![rare, legendary, unique, worn, starter],
            stash: Vec::new(),
            quests: Vec::new(),
            done_quests: Vec::new(),
            vendettas: Vec::new(),
            party_id: None,
            guild_id: None,
            guild_house: None,
            reputation: 0,
            guild_rank: 0,
            mail: Vec::new(),
            market_open: 0,
            entry: None,
            announce_login: false,
            wanderer: false,
            scraper: false,
        }
    }

    fn ticket(seq: u64) -> SaveTicket {
        SaveTicket {
            slot: 0,
            character_id: parse_id(CHAR).unwrap(),
            epoch: 4,
            seq,
            reason: SaveReason::Periodic,
            requires_seq: 0,
            trade: None,
            transfer: None,
        }
    }

    fn sorted(mut v: Vec<ItemDto>) -> Vec<ItemDto> {
        v.sort_by_key(|i| i.uid);
        v
    }

    /// Quest rows, the done list, flags and PK points load into the quest log; an unchanged log
    /// writes no rows; a ready quest and a new turn-in come back as rows (P15).
    #[test]
    fn the_quest_log_round_trips() {
        use rb_game_ticket::mmo::{QuestDto, QuestState};
        use rb_sim_world::zone::systems::quests::SlotState;
        let keys: Vec<String> = db().quests.rows().iter().map(|q| q.key.clone()).collect();
        let (q0, q1, q2) = (keys[0].clone(), keys[1].clone(), keys[2].clone());
        let mut c = character();
        c.quests = vec![QuestDto {
            quest: q0.clone(),
            state: QuestState::Active,
            stage: 0,
            counters: vec![1, 0, 0, 0],
            completions: 0,
            available_unix_ms: None,
        }];
        c.done_quests = vec![q1.clone()];
        c.state.flags = vec![0b101];
        c.state.pk_points = 7;
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        let log = &rec.quests;
        let id0 = db().quests.find(&q0).unwrap() as u16;
        assert_eq!(log.slots[0].quest, id0);
        assert_eq!(log.slots[0].counters[0], 1);
        assert!(log.done.has(db().quests.find(&q1).unwrap()));
        assert!(log.flags.has(0) && !log.flags.has(1) && log.flags.has(2));
        assert_eq!(log.pk_points, 7);
        assert_ne!(log.seed, 0, "seeded from the character id");

        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        assert!(save.quests.is_empty(), "nothing changed: {:?}", save.quests);
        assert_eq!(save.state.flags, c.state.flags);
        assert_eq!(save.state.pk_points, 7);

        let mut rec2 = rec;
        rec2.quests.slots[0].state = SlotState::Ready;
        rec2.quests.done.set(db().quests.find(&q2).unwrap());
        rec2.quests.flags.set(1);
        let save = save_of(&c, &rec2, &ticket(2), db(), 0, Some(ZONE), None);
        assert!(save.quests.iter().any(|r| r.quest == q0
            && r.state == QuestState::Active
            && r.stage & super::super::quests::READY_BIT != 0));
        // The API stores `stage` in a `smallint` and rejects the whole save otherwise.
        assert!(save.quests.iter().all(|r| r.stage <= i16::MAX as u16));
        // The row loads back as a ready quest (a zone change reads the saved rows).
        let mut c2 = c.clone();
        c2.quests.clone_from(&save.quests);
        let back = record_of(&c2, db(), 0, Some(ZONE)).unwrap();
        assert_eq!(back.quests.slots[0].state, SlotState::Ready);
        assert!(
            save.quests
                .iter()
                .any(|r| r.quest == q2 && r.state == QuestState::Done)
        );
        assert_eq!(save.state.flags, vec![0b111]);

        // Loaded again: still ready.
        let mut again = c.clone();
        again.quests = save.quests.clone();
        let rec3 = record_of(&again, db(), 0, Some(ZONE)).unwrap();
        assert_eq!(rec3.quests.slots[0].state, SlotState::Ready);
    }

    /// The collection book (§12.8) is saved by content key and comes back as it was; keys this
    /// build does not know stay, and a character from before it starts empty.
    #[test]
    fn the_collection_book_round_trips() {
        use rb_game_ticket::mmo::BookDto;
        let mut c = character();
        c.state.journey.book = None;
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        let zones = rec.book.zones_visited;
        assert!(zones >= 1, "the zone it enters counts");
        assert!(rec.book.kills.iter().all(|n| *n == 0));
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.journey.book, None, "nothing collected");

        c.state.journey.book = Some(BookDto {
            kills: BTreeMap::from([("inkblot".into(), 25), ("gone_beast".into(), 7)]),
            uniques: vec!["hearthkeeper".into(), "gone_ring".into()],
            achievements: vec!["wet_ink".into(), "gone_deed".into()],
            pages: vec![
                "first_term".into(),
                "uniques.quarter".into(),
                "gone_page".into(),
            ],
            bosses: 4,
            duels: 3,
            nemeses: 2,
            upgrade: 9,
            rift: 12,
        });
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        let inkblot = db().monsters.find("inkblot").unwrap();
        assert_eq!(rec.book.kills[inkblot], 25);
        assert!(
            rec.book
                .has_achievement(db().achievements.find("wet_ink").unwrap())
        );
        assert!(
            rec.book
                .has_unique(db().uniques.find("hearthkeeper").unwrap())
        );
        assert_eq!(rec.book.pages.count_ones(), 2);
        let save = save_of(&c, &rec, &ticket(2), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.journey.book, c.state.journey.book);

        // Another zone: the one left is in the save, the one entered counts too.
        let mut moved = c.clone();
        moved.state.journey = save.state.journey;
        let there = record_of(&moved, db(), 0, Some("ow:3:3")).unwrap();
        assert_eq!(there.book.zones_visited, rec.book.zones_visited + 1);
        assert_eq!(there.book.achievements, rec.book.achievements);
    }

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

    fn keys(bar: &[&str]) -> Vec<Option<String>> {
        let mut out: Vec<_> = bar.iter().map(|k| Some((*k).to_owned())).collect();
        out.resize(BAR_SIZE, None);
        out
    }

    fn ranks(rows: &[(&str, u8)]) -> BTreeMap<String, u8> {
        rows.iter().map(|&(k, r)| (k.to_owned(), r)).collect()
    }

    /// A tree saved before the skills changed (`tree_version`, classes.md §2.5) comes back in
    /// full: the starting skills stay, the bar and the loadouts lose the rest, and the reason
    /// is kept for the skill panel. Only once.
    #[test]
    fn an_older_tree_is_refunded_once_and_free() {
        let mut c = character();
        assert_eq!(c.class, "warden");
        c.state.journey.tree_version = tree_version("warden") - 1;
        // `gash` is no longer a skill: its ranks count as spent all the same.
        c.state.skill_ranks = ranks(&[("strike", 3), ("cleave", 1), ("whirl", 2), ("gash", 1)]);
        c.state.bar = keys(&["gash", "cleave", "whirl"]);
        c.state.loadouts = vec![LoadoutDto {
            bar: keys(&["strike", "whirl", "cleave"]),
            gear: vec![0; EQUIP_SLOT_COUNT],
        }];
        let gold = c.state.gold;
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        assert_eq!(
            save.state.skill_ranks,
            ranks(&[("strike", 1), ("cleave", 1)])
        );
        assert_eq!(save.state.bar, keys(&["strike", "cleave"]));
        assert_eq!(
            save.state.loadouts[0].bar,
            vec![
                Some("strike".to_owned()),
                None,
                Some("cleave".to_owned()),
                None,
                None,
                None
            ]
        );
        assert_eq!(save.state.gold, gold);
        assert_eq!(save.state.journey.tree_version, tree_version("warden"));
        assert!(save.state.journey.tree_refunded && rec.progress.tree_refunded);

        // Points spent after the refund stay, and the reason waits for them.
        let mut again = c.clone();
        again.items = save.items.clone();
        again.state = save.state.clone();
        again.state.skill_ranks.insert("strike".to_owned(), 2);
        let rec = record_of(&again, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&again, &rec, &ticket(2), db(), 0, Some(ZONE), None);
        assert_eq!(
            save.state.skill_ranks,
            ranks(&[("strike", 2), ("cleave", 1)])
        );
        assert!(save.state.journey.tree_refunded);
    }

    /// A character with nothing but its starting skills gets no refund and no reason line.
    #[test]
    fn an_untouched_tree_gets_no_refund_line() {
        let mut c = character();
        c.state.journey.tree_version = 0;
        c.state.skill_ranks = ranks(&[("strike", 1), ("cleave", 1)]);
        c.state.bar = keys(&["cleave", "strike"]);
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.bar, keys(&["cleave", "strike"]));
        assert!(!save.state.journey.tree_refunded);
        assert_eq!(save.state.journey.tree_version, tree_version("warden"));
    }

    /// A Warden of before its branches (issue 403), with ranks in what moved to a branch, what is gone
    /// and what stayed: every point comes back once, nothing of the old build is left on the bar or in
    /// a loadout, and its gold is its own. A class that did not change keeps its tree.
    #[test]
    fn an_old_warden_loads_with_its_points_back_and_a_legal_bar() {
        let old: &[(&str, u8)] = &[
            ("strike", 5),
            ("strike+", 1),
            ("strike:a", 1),
            ("cleave", 5),
            ("whirl", 5),
            ("reaping", 3),
            ("reaping:b", 1),
            ("ironhide", 1),
            ("leap", 1),
            ("earthsplitter", 3),
            ("laststand", 1),
            ("bloodletter", 3),
            ("openveins", 3),
            ("wrath", 1),
        ];
        let mut c = character();
        c.state.level = 60;
        c.state.journey.tree_version = 6;
        c.state.skill_ranks = ranks(old);
        c.state.bar = keys(&[
            "strike",
            "cleave",
            "whirl",
            "reaping",
            "earthsplitter",
            "laststand",
        ]);
        c.state.loadouts = vec![LoadoutDto {
            bar: c.state.bar.clone(),
            gear: vec![0; EQUIP_SLOT_COUNT],
        }];
        let gold = c.state.gold;
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        assert_eq!(rec.sheet.branches, Branches::default(), "nothing is chosen");
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        let start = ranks(&[("strike", 1), ("cleave", 1)]);
        assert_eq!(save.state.skill_ranks, start);
        assert_eq!(save.state.bar, keys(&["strike", "cleave"]));
        assert_eq!(
            save.state.loadouts[0].bar,
            keys(&["strike", "cleave"]),
            "the loadout has no more"
        );
        assert_eq!(save.state.gold, gold);
        assert!(save.state.journey.tree_refunded);
        // All but the two starting points are free again.
        let free = progression::skill_points(&rec.sheet);
        let earned = rb_sim_world::rpg::tree::points_earned(60, rec.sheet.bonus_points);
        assert_eq!(u32::from(free) + 2, u32::from(earned));

        // It is loaded again as it was saved: nothing more comes back.
        let mut next = c.clone();
        next.state = save.state.clone();
        next.state.skill_ranks = ranks(&[("strike", 3), ("cleave", 4)]);
        let rec = record_of(&next, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&next, &rec, &ticket(2), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.skill_ranks, next.state.skill_ranks);

        // A class that did not change keeps its tree.
        let mut other = character();
        other.class = "cyborg".into();
        other.state.level = 99;
        other.state.journey.tree_version = 6;
        other.state.skill_ranks = ranks(&[("pulselaser", 3), ("attentionbeam", 5)]);
        other.state.bar = keys(&["pulselaser", "attentionbeam"]);
        let rec = record_of(&other, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&other, &rec, &ticket(3), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.skill_ranks, other.state.skill_ranks);
        assert_eq!(save.state.bar, other.state.bar);
        assert!(!save.state.journey.tree_refunded);
    }

    /// An Emberwright of before its branches (issue 403), with ranks in all three schools, a fork
    /// and the key that is gone: as the Warden's, every point comes back once.
    #[test]
    fn an_old_emberwright_loads_with_its_points_back_and_a_legal_bar() {
        let old: &[(&str, u8)] = &[
            ("spark", 5),
            ("spark+", 1),
            ("spark:a", 1),
            ("emberbolt", 5),
            ("frostshard", 3),
            ("chainlightning", 5),
            ("chainlightning:b", 1),
            ("flamewreath", 3),
            ("galestep", 1),
            ("inkfall", 2),
            ("firestorm", 3),
            ("overflow", 1),
        ];
        let mut c = character();
        c.class = "emberwright".into();
        c.state.level = 60;
        c.state.journey.tree_version = 6;
        c.state.skill_ranks = ranks(old);
        c.state.bar = keys(&[
            "spark",
            "emberbolt",
            "chainlightning",
            "flamewreath",
            "inkfall",
            "firestorm",
        ]);
        c.state.loadouts = vec![LoadoutDto {
            bar: c.state.bar.clone(),
            gear: vec![0; EQUIP_SLOT_COUNT],
        }];
        let gold = c.state.gold;
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        assert_eq!(rec.sheet.branches, Branches::default(), "nothing is chosen");
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        let start = ranks(&[("spark", 1), ("emberbolt", 1)]);
        assert_eq!(save.state.skill_ranks, start);
        assert_eq!(save.state.bar, keys(&["spark", "emberbolt"]));
        assert_eq!(save.state.loadouts[0].bar, keys(&["spark", "emberbolt"]));
        assert_eq!(save.state.gold, gold);
        assert!(save.state.journey.tree_refunded);
        let free = progression::skill_points(&rec.sheet);
        let earned = rb_sim_world::rpg::tree::points_earned(60, rec.sheet.bonus_points);
        assert_eq!(u32::from(free) + 2, u32::from(earned));

        // It is loaded again as it was saved: nothing more comes back.
        let mut next = c.clone();
        next.state = save.state.clone();
        next.state.skill_ranks = ranks(&[("spark", 3), ("emberbolt", 4)]);
        let rec = record_of(&next, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&next, &rec, &ticket(2), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.skill_ranks, next.state.skill_ranks);
    }

    /// A Strider of before its branches (issue 403), with ranks in what moved to each branch, a fork
    /// and a key that changed: as the Warden's, every point comes back once.
    #[test]
    fn an_old_strider_loads_with_its_points_back_and_a_legal_bar() {
        let old: &[(&str, u8)] = &[
            ("quickshot", 5),
            ("quickshot+", 1),
            ("twincut", 3),
            ("arrowfan", 5),
            ("arrowfan:a", 1),
            ("venomburst", 5),
            ("venomburst:b", 1),
            ("shadowfang", 3),
            ("tumble", 1),
            ("longdraw", 2),
            ("hundredarrows", 3),
            ("toxicology", 3),
            ("venomous", 1),
        ];
        let mut c = character();
        c.class = "strider".into();
        c.state.level = 60;
        c.state.journey.tree_version = 6;
        c.state.skill_ranks = ranks(old);
        c.state.bar = keys(&[
            "quickshot",
            "arrowfan",
            "venomburst",
            "shadowfang",
            "longdraw",
            "hundredarrows",
        ]);
        c.state.loadouts = vec![LoadoutDto {
            bar: c.state.bar.clone(),
            gear: vec![0; EQUIP_SLOT_COUNT],
        }];
        let gold = c.state.gold;
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        assert_eq!(rec.sheet.branches, Branches::default(), "nothing is chosen");
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        let start = ranks(&[("quickshot", 1), ("arrowfan", 1)]);
        assert_eq!(save.state.skill_ranks, start);
        assert_eq!(save.state.bar, keys(&["quickshot", "arrowfan"]));
        assert_eq!(save.state.loadouts[0].bar, keys(&["quickshot", "arrowfan"]));
        assert_eq!(save.state.gold, gold);
        assert!(save.state.journey.tree_refunded);
        assert_eq!(save.state.journey.tree_version, tree_version("strider"));
        let free = progression::skill_points(&rec.sheet);
        let earned = rb_sim_world::rpg::tree::points_earned(60, rec.sheet.bonus_points);
        assert_eq!(u32::from(free) + 2, u32::from(earned));

        // It is loaded again as it was saved: nothing more comes back.
        let mut next = c.clone();
        next.state = save.state.clone();
        next.state.skill_ranks = ranks(&[("quickshot", 3), ("arrowfan", 4)]);
        let rec = record_of(&next, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&next, &rec, &ticket(2), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.skill_ranks, next.state.skill_ranks);
    }

    /// A Glossator of before its branches (issue 403), with ranks in all three and a key passive:
    /// every point comes back once, and the bar and the loadout are left with the starting skills.
    #[test]
    fn an_old_glossator_loads_with_its_points_back_and_a_legal_bar() {
        let old: &[(&str, u8)] = &[
            ("inkflick", 5),
            ("inkflick+", 1),
            ("strikethrough", 5),
            ("strikethrough:a", 1),
            ("nibstroke", 5),
            ("nibstroke:b", 1),
            ("rubric", 3),
            ("circle", 3),
            ("redline", 3),
            ("write_word", 5),
            ("write_word:a", 1),
            ("read_aloud", 1),
            ("draft_sword", 3),
            ("closereading", 3),
            ("scholiast", 1),
        ];
        let mut c = character();
        c.class = "glossator".into();
        c.state.level = 60;
        c.state.journey.tree_version = 6;
        c.state.skill_ranks = ranks(old);
        c.state.bar = keys(&[
            "nibstroke",
            "strikethrough",
            "circle",
            "redline",
            "write_word",
            "read_aloud",
        ]);
        c.state.loadouts = vec![LoadoutDto {
            bar: c.state.bar.clone(),
            gear: vec![0; EQUIP_SLOT_COUNT],
        }];
        let gold = c.state.gold;
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        assert_eq!(rec.sheet.branches, Branches::default(), "nothing is chosen");
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        assert_eq!(
            save.state.skill_ranks,
            ranks(&[("inkflick", 1), ("strikethrough", 1)])
        );
        assert_eq!(save.state.bar, keys(&["inkflick", "strikethrough"]));
        // A loadout only loses what is gone: nothing takes the free slots.
        assert_eq!(
            save.state.loadouts[0].bar[1].as_deref(),
            Some("strikethrough")
        );
        assert_eq!(save.state.loadouts[0].bar.iter().flatten().count(), 1);
        assert_eq!(save.state.gold, gold);
        assert!(save.state.journey.tree_refunded);
        let free = progression::skill_points(&rec.sheet);
        let earned = rb_sim_world::rpg::tree::points_earned(60, rec.sheet.bonus_points);
        assert_eq!(u32::from(free) + 2, u32::from(earned));

        // Loaded again as it was saved: nothing more comes back.
        let mut next = c.clone();
        next.state = save.state.clone();
        next.state.skill_ranks = ranks(&[("inkflick", 3), ("strikethrough", 4)]);
        let rec = record_of(&next, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&next, &rec, &ticket(2), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.skill_ranks, next.state.skill_ranks);
    }

    /// A Tamer of before its branches (issue 403): every point comes back once, the bar and the
    /// loadouts keep what is still learned, and the companions are the same animals with the same
    /// bonds, the third one too though the passive that gave it a place was refunded.
    #[test]
    fn an_old_tamer_keeps_its_companions_and_gets_its_points_back() {
        let mut c = character();
        c.class = "tamer".into();
        c.state.level = 60;
        c.state.journey.tree_version = 6;
        c.state.skill_ranks = ranks(&[
            ("lash", 5),
            ("sketch_mastiff", 5),
            ("sic", 3),
            ("sketch_finch", 5),
            ("sketch_beetle", 2),
            ("whipcrack", 5),
            ("pounce", 3),
            ("heel", 2),
            ("redraw", 1),
            ("sketch_moth", 3),
            ("great_sketch", 1),
            ("full_page", 1),
            ("pack_leader", 1),
        ]);
        c.state.bar = keys(&[
            "lash",
            "sketch_mastiff",
            "sketch_finch",
            "whipcrack",
            "pounce",
            "great_sketch",
        ]);
        c.state.loadouts = vec![LoadoutDto {
            bar: c.state.bar.clone(),
            gear: vec![0; EQUIP_SLOT_COUNT],
        }];
        let entry = |pet: &str, hp: f32| {
            Some(PetEntryDto {
                pet: pet.into(),
                hp,
                respawn_s: 0.0,
            })
        };
        let pets = PetsDto {
            roster: vec![
                entry("blotmastiff", 1.0),
                entry("quillfinch", 0.5),
                entry("hatchbeetle", 1.0),
            ],
            order: 1,
            bonds: [("hatchbeetle".to_owned(), BondDto { level: 9, xp: 4 })].into(),
            ..PetsDto::default()
        };
        c.state.journey.pets = Some(pets.clone());
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        assert_eq!(rec.sheet.branches, Branches::default(), "nothing is chosen");
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        let start = ranks(&[("lash", 1), ("sketch_mastiff", 1)]);
        assert_eq!(save.state.skill_ranks, start);
        assert_eq!(save.state.bar, keys(&["lash", "sketch_mastiff"]));
        assert_eq!(
            save.state.loadouts[0].bar,
            keys(&["lash", "sketch_mastiff"])
        );
        assert_eq!(save.state.journey.pets, Some(pets));
        assert!(save.state.journey.tree_refunded);
        assert_eq!(save.state.journey.tree_version, tree_version("tamer"));
        let free = progression::skill_points(&rec.sheet);
        let earned = rb_sim_world::rpg::tree::points_earned(60, rec.sheet.bonus_points);
        assert_eq!(u32::from(free) + 2, u32::from(earned));

        // It is loaded again as it was saved: nothing more comes back.
        let mut next = c.clone();
        next.state = save.state.clone();
        next.state.skill_ranks = ranks(&[("lash", 3), ("sketch_mastiff", 4)]);
        let rec = record_of(&next, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&next, &rec, &ticket(2), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.skill_ranks, next.state.skill_ranks);
    }

    /// The chosen branches come back from a save by key; a save from before them chose none,
    /// and one branch the content has dropped is no choice.
    #[test]
    fn the_chosen_branches_round_trip_through_a_save() {
        let db = db();
        let mut c = character();
        c.state.level = 20;
        c.state.journey.tree_version = tree_version("warden");
        c.state.skill_ranks = ranks(&[("strike", 1), ("cleave", 1), ("reaping", 2)]);
        c.state.bar = keys(&["strike", "cleave", "reaping"]);

        // An old save: no field, no choice, and the first skill it learned stays.
        let old = serde_json::to_value(&c.state.journey).unwrap();
        assert!(old.get("branches").is_none());
        c.state.journey = serde_json::from_value(old).unwrap();
        let rec = record_of(&c, db, 0, Some(ZONE)).unwrap();
        assert_eq!(rec.sheet.branches, Branches::default());
        let save = save_of(&c, &rec, &ticket(1), db, 0, Some(ZONE), None);
        assert_eq!(save.state.journey.branches, None);
        assert_eq!(save.state.skill_ranks, c.state.skill_ranks);

        let chosen = |main: &str, second: Option<&str>| {
            Some(BranchesDto {
                main: main.to_owned(),
                second: second.map(str::to_owned),
            })
        };
        c.state.journey.branches = chosen("wall", Some("debt_ledger"));
        let json = serde_json::to_string(&c.state.journey).unwrap();
        c.state.journey = serde_json::from_str(&json).unwrap();
        let rec = record_of(&c, db, 0, Some(ZONE)).unwrap();
        let save = save_of(&c, &rec, &ticket(2), db, 0, Some(ZONE), None);
        assert_eq!(
            save.state.journey.branches,
            chosen("wall", Some("debt_ledger"))
        );
        // The free rank of the main branch's basic, on the attack slot.
        assert_eq!(
            save.state.skill_ranks,
            ranks(&[("bash", 1), ("strike", 1), ("cleave", 1), ("reaping", 2)])
        );
        assert_eq!(save.state.bar, keys(&["bash", "cleave", "reaping"]));

        // The refund of a class release keeps the choice, its basic and the lent slots' rules.
        let mut older = c.clone();
        older.state.journey.tree_version -= 1;
        let rec = record_of(&older, db, 0, Some(ZONE)).unwrap();
        let save = save_of(&older, &rec, &ticket(3), db, 0, Some(ZONE), None);
        assert_eq!(
            save.state.journey.branches,
            chosen("wall", Some("debt_ledger"))
        );
        assert_eq!(
            save.state.skill_ranks,
            ranks(&[("bash", 1), ("strike", 1), ("cleave", 1)])
        );

        // A second that is gone, then a main that is gone.
        c.state.journey.branches = chosen("wall", Some("gone"));
        let rec = record_of(&c, db, 0, Some(ZONE)).unwrap();
        assert_eq!(
            (rec.sheet.branches.main, rec.sheet.branches.second),
            (Some(BranchId(0)), None)
        );
        c.state.journey.branches = chosen("gone", Some("debt_ledger"));
        let rec = record_of(&c, db, 0, Some(ZONE)).unwrap();
        assert_eq!(rec.sheet.branches, Branches::default());
    }

    /// The story companion (§13.10): `state.companion` and its two `place` 4 rows become the
    /// sim's record and save back the same; unknown keys drop out.
    #[test]
    fn the_story_companion_round_trips_through_a_save() {
        let mut c = character();
        let ring = db()
            .item_bases
            .rows()
            .iter()
            .position(|b| b.slot == rb_sim_content::common::BaseSlot::Ring)
            .unwrap();
        let mut weapon = c.items[0].clone();
        (weapon.uid, weapon.place, weapon.slot) = (90, Place::Companion, 0);
        let relic = row(91, Place::Companion, 1, ring);
        c.items.push(weapon);
        c.items.push(relic);
        c.state.companion = CompanionDto {
            role: "mender".into(),
            nodes: BTreeMap::from([(
                "mender".into(),
                vec!["steady_hand".into(), "quick_hand".into()],
            )]),
            down_s: 4.0,
            hp: 0.5,
        };
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        assert_eq!(rec.sheet.inventory.companion[0].unwrap().uid, 90);
        assert_eq!(rec.sheet.inventory.companion[1].unwrap().uid, 91);
        assert_eq!(rec.companion.role, 2);
        assert_eq!(rec.companion.picks, [0, 0, 0b101]);
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.companion, c.state.companion);
        assert_eq!(sorted(save.items), sorted(c.items.clone()));

        c.state.companion.role = "no_such_role".into();
        c.state.companion.nodes = BTreeMap::from([("gone".into(), vec!["x".into()])]);
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        assert_eq!((rec.companion.role, rec.companion.picks), (0, [0; 3]));

        // A character that never had one keeps an empty record.
        let c = character();
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.companion, CompanionDto::default());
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
}

#[cfg(test)]
mod pet_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn db() -> &'static ContentDb {
        use std::sync::OnceLock;
        static C: OnceLock<rb_sim_content::Content> = OnceLock::new();
        &C.get_or_init(|| {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../../../content/gen/content.bin"
            );
            let bytes = std::fs::read(path).expect("run `pnpm generate:content` first");
            rb_sim_content::Content::decode(&bytes).expect("valid content.bin")
        })
        .db
    }

    /// `journey.pets` → the sim's save → `journey.pets`: the roster, the order, the bonds, the
    /// Sketch button's roster and the wait for a fallen pack.
    #[test]
    fn companions_round_trip_through_the_journey() {
        let dto = PetsDto {
            roster: vec![
                Some(PetEntryDto {
                    pet: "blotmastiff".into(),
                    hp: 0.5,
                    respawn_s: 0.0,
                }),
                None,
                Some(PetEntryDto {
                    pet: "quillfinch".into(),
                    hp: 0.0,
                    respawn_s: 4.0,
                }),
            ],
            order: 1,
            bonds: [("quillfinch".to_owned(), BondDto { level: 6, xp: 12 })].into(),
            picks: vec!["quillfinch".into(), String::new(), "hatchbeetle".into()],
            gone_s: 7.5,
        };
        let save = pets_of(Some(&dto), db());
        assert_eq!(save.order, PetOrder::Guard);
        assert!(save.roster[1].is_none());
        assert_eq!(
            save.roster[0].map(|r| (r.1, r.2)),
            Some((0.5, 0.0)),
            "life kept"
        );
        assert_eq!(pets_dto(&save, db()), Some(dto));
        // A companion that left the content drops out; no companions at all saves nothing.
        let gone = PetsDto {
            roster: vec![Some(PetEntryDto {
                pet: "no_such_pet".into(),
                hp: 1.0,
                respawn_s: 0.0,
            })],
            ..PetsDto::default()
        };
        assert_eq!(pets_dto(&pets_of(Some(&gone), db()), db()), None);
        assert_eq!(pets_of(None, db()), PetSave::EMPTY);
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
        assert_eq!(it.rarity, rb_sim_content::common::Rarity::Unique);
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
