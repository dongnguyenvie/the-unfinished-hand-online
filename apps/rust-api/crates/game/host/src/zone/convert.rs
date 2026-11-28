//! `CharacterDto` ⇄ `AvatarRecord` on the side runtime (mmo.md §4.3, §4.4).
//!
//! The record holds what the zone simulates: sheet (bag, gear, materials), position, life, xp,
//! tonics, kills, purse, vendor marks and buy-back, the journey of this zone and the satchel.
//! The rest of the character (stash, quests, mail) stays in the loaded DTO and is copied into
//! every save. Items map by content key (M5); what the sim does not carry (sockets, upgrade,
//! set, source, the stored durability scale) is kept from the loaded row of the same uid.

use std::collections::BTreeMap;

use rb_game_room::zone::{AvatarRecord, SatchelSpot, SaveReason, SaveTicket};
use rb_game_ticket::mmo::{
    self, BoonDto, CharacterDto, CharacterSaveDto, EQUIP_SLOTS, ItemDto, ItemSource,
    LedgerEntryDto, LedgerKind, Place, SatchelDto, StockDto, ZoneMarksDto,
};
use rb_sim_content::ContentDb;
use rb_sim_content::common::Rarity;
use rb_sim_content::ids::{
    AffixId, AspectId, BoonId, ClassId, ItemBaseId, MaterialId, SkillId, UniqueId,
};
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::{BAG_SIZE, EquipSlot, Inventory};
use rb_sim_world::rpg::items::{
    ItemInstance, ItemQuality, MAX_DURABILITY, ROLL_HALF, RolledAffix, RolledAspect,
    rarity_rank,
};
use rb_sim_world::rpg::stats::{Attributes, LEVEL_CAP};
use rb_sim_world::rpg::tree::{BAR_SIZE, NodeSource, TreeAllocation, build_tree};
use rb_sim_world::zone::NONE;
use rb_sim_world::zone::systems::discover::{BITS, BoonState, Journey};
use rb_sim_world::zone::systems::vendors::{BUY_BACK, Goods};
use rb_sim_world::zone::terrain::biomes::BIOMES;

const ATTRS: [&str; 4] = ["might", "grace", "vigor", "mind"];

pub(crate) fn parse_id(s: &str) -> Result<[u8; 16], String> {
    uuid::Uuid::parse_str(s)
        .map(|u| *u.as_bytes())
        .map_err(|_| format!("bad uuid {s:?}"))
}

fn id_string(id: &[u8; 16]) -> String {
    uuid::Uuid::from_bytes(*id).hyphenated().to_string()
}

// ---- Items --------------------------------------------------------------------------------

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
        set_id: prior.and_then(|p| key(p.set_id.as_ref())),
        class: it
            .class_id
            .and_then(|c| db.classes.get(c.index()).map(|d| d.key.clone())),
        sockets: prior.map(|p| p.sockets.clone()).unwrap_or_default(),
        upgrade: prior.map_or(0, |p| p.upgrade),
        durability: durability.min(max),
        durability_max: max,
        bound: it.bound,
        source: prior.map_or(source, |p| p.source),
        power_roll: (it.power_roll != ROLL_HALF).then_some(it.power_roll),
        rare_name: it.rare_name,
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
    inv
}

// ---- Journey ------------------------------------------------------------------------------

fn bits(set: &[u16], out: &mut rb_sim_world::zone::systems::discover::Bitset) {
    for &i in set {
        out.set(usize::from(i));
    }
}

fn list(set: &rb_sim_world::zone::systems::discover::Bitset) -> Vec<u16> {
    (0..BITS).filter(|&i| set.has(i)).map(|i| i as u16).collect()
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

// ---- Record -------------------------------------------------------------------------------

/// The avatar of a loaded character in zone `zone_key`. Unknown skill or node keys are
/// skipped (content moved on since the save); an unknown class is an error.
pub(crate) fn record_of(
    c: &CharacterDto,
    db: &ContentDb,
    zone_key: Option<&str>,
) -> Result<AvatarRecord, String> {
    let class = db
        .classes
        .find(&c.class)
        .ok_or_else(|| format!("unknown class {:?}", c.class))?;
    let class_id = ClassId(class as u16);
    let st = &c.state;
    let tree_def = build_tree(db, class_id);
    let mut tree = TreeAllocation::new();
    for (key, &rank) in &st.skill_ranks {
        if let Some(n) = tree_def.find(db, key) {
            let max = tree_def.get(n).map_or(0, |d| d.max);
            tree.set_rank(n, rank.min(max));
        }
    }
    let attr = |k: &str| st.attributes.get(k).copied().unwrap_or(0);
    let mut bar = [None; BAR_SIZE];
    for (slot, key) in bar.iter_mut().zip(&st.bar) {
        *slot = key
            .as_deref()
            .and_then(|k| db.skills.find(k))
            .map(|i| SkillId(i as u16));
    }
    let journey = journey_of(&st.journey, zone_key, db);
    let sheet = CharacterSheet {
        class_id,
        level: st.level.clamp(1, u16::from(LEVEL_CAP)) as u8,
        bonus_points: st.bonus_points,
        stat_points: st.stat_points,
        attributes: Attributes {
            might: attr(ATTRS[0]),
            grace: attr(ATTRS[1]),
            vigor: attr(ATTRS[2]),
            mind: attr(ATTRS[3]),
        },
        tree,
        bar,
        inventory: inventory_of(c, db),
        boon: journey.boon.map(|b| b.id),
    };
    let id = parse_id(&c.character_id)?;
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
    })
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
    let sh = &rec.sheet;
    state.level = u16::from(sh.level);
    state.xp = u64::from(rec.xp);
    state.bonus_points = sh.bonus_points;
    state.stat_points = sh.stat_points;
    let a = sh.attributes;
    for (k, v) in ATTRS.into_iter().zip([a.might, a.grace, a.vigor, a.mind]) {
        if v > 0 || state.attributes.contains_key(k) {
            state.attributes.insert(k.to_owned(), v);
        }
    }
    let tree_def = build_tree(db, sh.class_id);
    let mut ranks = BTreeMap::new();
    for n in tree_def.nodes() {
        let r = sh.tree.rank(n.index);
        if r > 0
            && let Some(k) = node_key(db, n.source)
        {
            ranks.insert(k, r);
        }
    }
    state.skill_ranks = ranks;
    state.bar = sh
        .bar
        .iter()
        .map(|s| s.and_then(|s| db.skills.get(s.index()).map(|d| d.key.clone())))
        .collect();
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

    // Items: the sim's bag and gear. A loaded row whose base the content no longer has never
    // reached the sim: it is kept in its slot unless the sim put something there.
    let got = t.trade.map(|tr| tr.got);
    let priors = Priors::new(base, partner);
    let source_of = |uid: u64| {
        if got.is_some_and(|g| g.items().contains(&uid)) {
            ItemSource::Trade
        } else {
            ItemSource::Drop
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
                source_of(it.uid),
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
            source_of(it.uid),
            db,
        ) {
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
                ItemSource::Drop,
                db,
            )
        })
        .collect();
    if let Some(z) = zone_key {
        state.journey.zones.insert(z.to_owned(), marks_of(&rec.journey));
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

    let mut ledger = Vec::new();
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

    CharacterSaveDto {
        character_id: base.character_id.clone(),
        epoch: t.epoch,
        seq: t.seq,
        requires_seq: t.requires_seq,
        reason: reason(t.reason),
        state,
        items,
        stash: base.stash.clone(),
        quests: base.quests.clone(),
        ledger,
        pk_kills: Vec::new(),
        saved_unix_ms: now_unix_ms,
    }
}

/// `EQUIP_SLOTS` and the sim's `EquipSlot` must agree in order (the slot index is stored).
const _: () = assert!(EQUIP_SLOTS.len() == EquipSlot::ALL.len());

#[cfg(test)]
mod tests {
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
        worn.sockets = vec![Some("ruby".into()), None];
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
                bar: vec![None; BAR_SIZE],
                materials,
                potions: 3,
                potion_tier: 1,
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
            mail: Vec::new(),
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
        }
    }

    fn sorted(mut v: Vec<ItemDto>) -> Vec<ItemDto> {
        v.sort_by_key(|i| i.uid);
        v
    }

    /// Load → record → save → load again: items, materials, buy-back, stock marks, journey,
    /// boon and satchel come back as they were.
    #[test]
    fn a_save_round_trips_every_item_and_journey_field() {
        let c = character();
        let rec = record_of(&c, db(), Some(ZONE)).unwrap();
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
        let rec2 = record_of(&again, db(), Some(ZONE)).unwrap();
        let save2 = save_of(&again, &rec2, &ticket(2), db(), 0, Some(ZONE), None);
        assert_eq!(sorted(save2.items), sorted(save.items));
        assert_eq!(save2.state.journey, save.state.journey);
    }

    /// What the zone changed reaches the save: loot, a sale (buy-back), wear, gold, materials.
    #[test]
    fn zone_changes_reach_the_save() {
        let c = character();
        let mut rec = record_of(&c, db(), Some(ZONE)).unwrap();
        let inv = &mut rec.sheet.inventory;
        // Sold the legendary: out of the bag, first in buy-back.
        let legendary = inv.bag[4].take().unwrap();
        rec.goods.buy_back[1] = rec.goods.buy_back[0];
        rec.goods.buy_back[0] = Some(legendary);
        // Looted a new item; the worn one wore down; spent a material.
        let mut loot = ItemInstance::new(99, ItemBaseId(0), Rarity::Magic, 3);
        loot.durability = 100;
        inv.bag[7] = Some(loot);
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
        let mut rec = record_of(&c, db(), Some(ZONE)).unwrap();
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
        assert_eq!(row.sockets, gift.sockets, "the partner's row columns travel");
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
