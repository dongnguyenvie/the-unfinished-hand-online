//! The shape checks of a save before it touches the database (§4.4, §16.3). A save that fails
//! here was built wrong by a node (or forged): the worker rejects it whole and flags the
//! character. Ownership of the uids is checked in the transaction (`app::apply_save`).

use std::collections::BTreeSet;

use rb_game_ticket::mmo::{
    BAG_SIZE, BAR_SIZE, COMPANION_SLOTS, CharacterSaveDto, CharacterSavePairDto, CompanionDto,
    EQUIP_SLOTS, ItemDto, LOADOUT_SLOTS, LedgerKind, MASTERY_LEVEL_MAX, Place, STASH_TAB_SIZE,
    STASH_TABS,
};

use super::{MAX_LEDGER, MAX_PK_KILLS, MAX_QUESTS, MAX_VENDETTAS};

/// Companions a tamer keeps, kinds in `content/pets.json` at most, and the bond cap
/// (`rb_sim_world::zone::systems::pets`; the module does not read the sim).
const PET_ROSTER_MAX: usize = 3;
const PET_KINDS_MAX: usize = 8;
const PET_BOND_MAX: u8 = 20;

/// Roles of the story companion, nodes of one tree and the longest key of either
/// (`content/companions.json`).
const COMPANION_ROLES_MAX: usize = 3;
const COMPANION_NODES_MAX: usize = 5;
const COMPANION_KEY_MAX: usize = 32;

fn companion_ok(c: &CompanionDto) -> bool {
    let key = |k: &String| k.len() <= COMPANION_KEY_MAX;
    key(&c.role)
        && c.nodes.len() <= COMPANION_ROLES_MAX
        && c.nodes
            .iter()
            .all(|(role, n)| key(role) && n.len() <= COMPANION_NODES_MAX && n.iter().all(key))
        && (0.0..=600.0).contains(&c.down_s)
        && (0.0..=1.0).contains(&c.hp)
}

/// The highest rarity index (unique).
const RARITY_MAX: u8 = 4;
const QUALITY_MAX: u8 = 2;
const UPGRADE_MAX: u8 = 10;
const SOCKETS_MAX: usize = 3;
/// `PkMode`: Peace, Party, Guild, Faction, FreeKill (P27).
const PK_MODE_MAX: u8 = 4;
const TIER_MAX: u8 = 4;
use super::ladder::MAX_KEYSTONE;
/// Buy-back entries a save may carry (`vendors::BUY_BACK`).
const BUY_BACK_MAX: usize = 12;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveError {
    /// `seq` is 0.
    Seq,
    /// A number does not fit its column or its rule.
    Range(&'static str),
    /// An item sits in a place or slot that set cannot hold.
    Slot {
        uid: u64,
    },
    /// One uid twice in the save.
    DuplicateUid {
        uid: u64,
    },
    /// Two items in one slot.
    DuplicateSlot {
        uid: u64,
    },
    DuplicateQuest,
    TooLong(&'static str),
    /// A PK kill whose killer is not the saving character, or whose victim is no id.
    Killer,
    /// The two saves of a trade do not agree (`validate_pair`).
    Pair(&'static str),
    /// A market operation or mail claim breaks the rules (`market::validate_market`).
    Market(&'static str),
}

impl SaveError {
    /// The reason of the `character_flags` row and the metric label.
    pub fn reason(&self) -> &'static str {
        match self {
            SaveError::Seq => "bad_seq",
            SaveError::Range(_) => "bad_range",
            SaveError::Slot { .. } => "bad_slot",
            SaveError::DuplicateUid { .. } => "duplicate_uid",
            SaveError::DuplicateSlot { .. } => "duplicate_slot",
            SaveError::DuplicateQuest => "duplicate_quest",
            SaveError::TooLong(_) => "too_long",
            SaveError::Killer => "bad_killer",
            SaveError::Pair(_) => "bad_pair",
            SaveError::Market(_) => "bad_market",
        }
    }
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SaveError::Range(what)
            | SaveError::TooLong(what)
            | SaveError::Pair(what)
            | SaveError::Market(what) => {
                write!(f, "{}: {what}", self.reason())
            }
            SaveError::Slot { uid }
            | SaveError::DuplicateUid { uid }
            | SaveError::DuplicateSlot { uid } => write!(f, "{}: uid {uid}", self.reason()),
            _ => f.write_str(self.reason()),
        }
    }
}

fn fits_i16(v: u64) -> bool {
    v <= i16::MAX as u64
}

fn fits_i64(v: u64) -> bool {
    v <= i64::MAX as u64
}

fn range(ok: bool, what: &'static str) -> Result<(), SaveError> {
    if ok {
        Ok(())
    } else {
        Err(SaveError::Range(what))
    }
}

fn check_item(it: &ItemDto) -> Result<(), SaveError> {
    // Every u64 is a uid of some block (24 + 40 bits); bigint keeps all 64 bits (P26).
    range(it.uid != 0, "item uid")?;
    range(it.rarity <= RARITY_MAX, "item rarity")?;
    range(it.quality <= QUALITY_MAX, "item quality")?;
    range(it.upgrade <= UPGRADE_MAX, "item upgrade")?;
    range(fits_i16(u64::from(it.ilvl)), "item ilvl")?;
    range(
        fits_i16(u64::from(it.durability_max)) && it.durability <= it.durability_max,
        "item durability",
    )?;
    range(it.sockets.len() <= SOCKETS_MAX, "item sockets")?;
    range(!it.base.is_empty(), "item base")
}

/// Checks every item of one owner set: places allowed, slots in range and unique.
fn check_set(
    items: &[ItemDto],
    allowed: &[(Place, u16)],
    uids: &mut BTreeSet<u64>,
) -> Result<(), SaveError> {
    let mut slots = BTreeSet::new();
    for it in items {
        check_item(it)?;
        let fits = allowed.iter().any(|(p, n)| *p == it.place && it.slot < *n);
        if !fits {
            return Err(SaveError::Slot { uid: it.uid });
        }
        if !uids.insert(it.uid) {
            return Err(SaveError::DuplicateUid { uid: it.uid });
        }
        if !slots.insert((it.place.code(), it.slot)) {
            return Err(SaveError::DuplicateSlot { uid: it.uid });
        }
    }
    Ok(())
}

/// The shape checks of `save`.
pub fn validate_save(save: &CharacterSaveDto) -> Result<(), SaveError> {
    if save.seq == 0 {
        return Err(SaveError::Seq);
    }
    range(fits_i64(save.epoch) && fits_i64(save.seq), "epoch or seq")?;
    let s = &save.state;
    range((1..=99).contains(&s.level), "level")?;
    range(fits_i64(s.xp) && fits_i64(s.gold), "xp or gold")?;
    range(
        fits_i64(s.mastery_xp) && fits_i64(s.rested_xp) && fits_i64(s.played_s),
        "mastery_xp, rested_xp or played_s",
    )?;
    range(
        fits_i16(u64::from(s.bonus_points))
            && fits_i16(u64::from(s.stat_points))
            && fits_i16(u64::from(s.mastery_level))
            && fits_i16(u64::from(s.potions)),
        "points or potions",
    )?;
    range(i32::try_from(s.pk_decay_s).is_ok(), "pk_decay_s")?;
    range(s.pk_mode <= PK_MODE_MAX, "pk_mode")?;
    range(
        (1..=TIER_MAX).contains(&s.world_tier) && s.world_tier <= s.journey.tier_unlocked.max(1),
        "world_tier",
    )?;
    range(s.journey.keystone <= MAX_KEYSTONE, "keystone")?;
    range(
        s.journey.pets.as_ref().is_none_or(|p| {
            p.roster.len() <= PET_ROSTER_MAX
                && p.order <= 1
                && p.picks.len() <= PET_ROSTER_MAX
                && p.picks.iter().all(|k| k.len() <= 64)
                && (0.0..=600.0).contains(&p.gone_s)
                && p.bonds.len() <= PET_KINDS_MAX
                && p.bonds
                    .values()
                    .all(|b| (1..=PET_BOND_MAX).contains(&b.level))
                && p.roster.iter().flatten().all(|e| {
                    e.pet.len() <= 64
                        && (0.0..=1.0).contains(&e.hp)
                        && (0.0..=600.0).contains(&e.respawn_s)
                })
        }),
        "pets",
    )?;
    range(companion_ok(&s.companion), "companion")?;
    range(s.bar.len() == BAR_SIZE, "bar")?;
    range(
        s.loadouts.len() <= LOADOUT_SLOTS
            && s.loadouts
                .iter()
                .all(|l| l.gear.len() <= EQUIP_SLOTS.len() && l.bar.len() <= BAR_SIZE),
        "loadouts",
    )?;
    // §13.3: 5 stat points per level above 1; mastery only at the cap, a board point per level.
    let stat_points: u64 =
        s.attributes.values().map(|&v| u64::from(v)).sum::<u64>() + u64::from(s.stat_points);
    range(stat_points <= u64::from(s.level - 1) * 5, "stat points")?;
    range(
        s.mastery_level <= MASTERY_LEVEL_MAX && (s.mastery_level == 0 || s.level == 99),
        "mastery_level",
    )?;
    range(
        s.mastery_board.values().map(|&v| u32::from(v)).sum::<u32>() <= u32::from(s.mastery_level),
        "mastery_board",
    )?;
    range(s.rest.meditation_s <= 86_400, "meditation")?;
    range(s.pos_x.is_finite() && s.pos_z.is_finite(), "position")?;
    range(!s.zone_key.is_empty(), "zone_key")?;
    if let Some(rep) = save.reputation {
        range((0..=1_000_000).contains(&rep), "reputation")?;
    }
    if save.ledger.len() > MAX_LEDGER {
        return Err(SaveError::TooLong("ledger"));
    }
    if save.quests.len() > MAX_QUESTS {
        return Err(SaveError::TooLong("quests"));
    }
    if save.pk_kills.len() > MAX_PK_KILLS {
        return Err(SaveError::TooLong("pk_kills"));
    }
    // Far above what one save interval can earn.
    range(save.cup_points <= 100_000, "cup_points")?;
    if save.vendettas.len() > MAX_VENDETTAS {
        return Err(SaveError::TooLong("vendettas"));
    }
    let mut uids = BTreeSet::new();
    check_set(
        &save.items,
        &[
            (Place::Bag, BAG_SIZE),
            (Place::Equip, EQUIP_SLOTS.len() as u16),
            (Place::Companion, COMPANION_SLOTS),
        ],
        &mut uids,
    )?;
    check_set(
        &save.stash,
        &[(Place::Stash, STASH_TABS * STASH_TAB_SIZE)],
        &mut uids,
    )?;
    if s.journey.buy_back.len() > BUY_BACK_MAX {
        return Err(SaveError::TooLong("buy_back"));
    }
    for it in &s.journey.buy_back {
        // A sold item is in no bag: the same uid in the buy-back list and a bag would dupe it.
        check_item(it)?;
        if !uids.insert(it.uid) {
            return Err(SaveError::DuplicateUid { uid: it.uid });
        }
    }
    let mut quests = BTreeSet::new();
    for q in &save.quests {
        if !quests.insert(q.quest.as_str()) {
            return Err(SaveError::DuplicateQuest);
        }
        range(fits_i16(u64::from(q.stage)), "quest stage")?;
        range(i32::try_from(q.completions).is_ok(), "quest completions")?;
    }
    if save
        .pk_kills
        .iter()
        .any(|k| k.killer != save.character_id || uuid::Uuid::parse_str(&k.victim).is_err())
    {
        return Err(SaveError::Killer);
    }
    let bad = |s: &str| uuid::Uuid::parse_str(s).is_err();
    range(
        save.vendettas
            .iter()
            .all(|v| !bad(&v.id) && !bad(&v.target) && v.target != save.character_id),
        "vendetta",
    )?;
    Ok(())
}

/// The `Trade` entries of `save` naming `partner`: `(items in, items out, gold in, gold out)`.
pub fn trade_entries(
    save: &CharacterSaveDto,
    partner: &str,
) -> (BTreeSet<u64>, BTreeSet<u64>, i64, i64) {
    let (mut inn, mut out, mut gin, mut gout) = (BTreeSet::new(), BTreeSet::new(), 0i64, 0i64);
    for e in save
        .ledger
        .iter()
        .filter(|e| e.kind == LedgerKind::Trade && e.reference.as_deref() == Some(partner))
    {
        match (e.item_uid, e.amount.signum()) {
            (Some(u), 1) => {
                inn.insert(u);
            }
            (Some(u), -1) => {
                out.insert(u);
            }
            (None, 1) => gin = gin.saturating_add(e.amount),
            (None, -1) => gout = gout.saturating_add(-e.amount),
            _ => {}
        }
    }
    (inn, out, gin, gout)
}

/// `save` with the trades that never committed taken back out (P20, `trade_aborts`): the
/// uids it got are dropped from its items and buy-back, the gold it got comes off its purse
/// (not below 0). What it gave came back by mail at the abort.
pub fn strip_aborted(
    save: &CharacterSaveDto,
    strip: &BTreeSet<u64>,
    gold_in: u64,
) -> CharacterSaveDto {
    let mut s = save.clone();
    s.items.retain(|i| !strip.contains(&i.uid));
    s.state.journey.buy_back.retain(|i| !strip.contains(&i.uid));
    s.state.gold = s.state.gold.saturating_sub(gold_in);
    for l in &mut s.state.loadouts {
        for uid in &mut l.gear {
            if strip.contains(uid) {
                *uid = 0;
            }
        }
    }
    s
}

/// The checks of a trade commit (§16.2) on top of [`validate_save`] of each side: two
/// characters, and the two ledgers mirror each other: what one got the other gave, and each
/// item given is in the receiver's save and in no save of the giver.
pub fn validate_pair(p: &CharacterSavePairDto) -> Result<(), SaveError> {
    let (a, b) = (&p.a, &p.b);
    if a.character_id == b.character_id {
        return Err(SaveError::Pair("one character on both sides"));
    }
    let (a_in, a_out, a_gin, a_gout) = trade_entries(a, &b.character_id);
    let (b_in, b_out, b_gin, b_gout) = trade_entries(b, &a.character_id);
    if a_in != b_out || b_in != a_out || a_gin != b_gout || b_gin != a_gout {
        return Err(SaveError::Pair("ledgers do not mirror"));
    }
    if a_in.is_empty() && b_in.is_empty() && a_gin == 0 && b_gin == 0 {
        return Err(SaveError::Pair("nothing traded"));
    }
    let holds = |s: &CharacterSaveDto, u: &u64| s.items.iter().any(|i| i.uid == *u);
    let bound = |s: &CharacterSaveDto, u: &u64| s.items.iter().any(|i| i.uid == *u && i.bound);
    for u in &a_in {
        if !holds(a, u) || holds(b, u) || bound(a, u) {
            return Err(SaveError::Pair("item b gave is not only in a's save"));
        }
    }
    for u in &b_in {
        if !holds(b, u) || holds(a, u) || bound(b, u) {
            return Err(SaveError::Pair("item a gave is not only in b's save"));
        }
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::domain::starter::{class, starter_items, starter_state};
    use rb_game_ticket::mmo::{LedgerEntryDto, SaveReason};

    pub(crate) fn save() -> CharacterSaveDto {
        let w = class("warden").unwrap();
        CharacterSaveDto {
            character_id: "c".into(),
            epoch: 1,
            seq: 1,
            requires_seq: 0,
            reason: SaveReason::Periodic,
            state: starter_state(w),
            items: starter_items(w, &[1, 2]),
            stash: Vec::new(),
            quests: Vec::new(),
            ledger: Vec::new(),
            pk_kills: Vec::new(),
            cup_points: 0,
            reputation: None,
            vendettas: Vec::new(),
            saved_unix_ms: 0,
            market: Vec::new(),
            mail_claims: Vec::new(),
        }
    }

    #[test]
    fn accepts_a_starter_save() {
        assert_eq!(validate_save(&save()), Ok(()));
    }

    #[test]
    fn refuses_bad_shapes() {
        let mut s = save();
        s.seq = 0;
        assert_eq!(validate_save(&s), Err(SaveError::Seq));

        let mut s = save();
        s.items[1].uid = 1;
        assert_eq!(validate_save(&s), Err(SaveError::DuplicateUid { uid: 1 }));

        let mut s = save();
        s.items[1].slot = s.items[0].slot;
        assert_eq!(validate_save(&s), Err(SaveError::DuplicateSlot { uid: 2 }));

        let mut s = save();
        s.items[0].place = Place::Stash;
        assert_eq!(validate_save(&s), Err(SaveError::Slot { uid: 1 }));

        let mut s = save();
        s.stash.push(s.items.pop().unwrap());
        assert_eq!(validate_save(&s), Err(SaveError::Slot { uid: 2 }));

        let mut s = save();
        s.state.gold = u64::MAX;
        assert!(matches!(validate_save(&s), Err(SaveError::Range(_))));

        let mut s = save();
        s.state.stat_points = 1;
        assert!(matches!(validate_save(&s), Err(SaveError::Range(_))));

        let mut s = save();
        s.state.mastery_level = 1;
        assert!(matches!(validate_save(&s), Err(SaveError::Range(_))));

        let mut s = save();
        s.state.level = 99;
        s.state.mastery_level = 1;
        s.state.mastery_board.insert("keen_point".into(), 2);
        assert!(matches!(validate_save(&s), Err(SaveError::Range(_))));

        let mut s = save();
        s.state.world_tier = 3;
        assert!(matches!(validate_save(&s), Err(SaveError::Range(_))));
    }

    fn trade(kind_amount: i64, uid: Option<u64>, partner: &str) -> LedgerEntryDto {
        LedgerEntryDto {
            kind: LedgerKind::Trade,
            amount: kind_amount,
            item_uid: uid,
            reference: Some(partner.to_owned()),
        }
    }

    /// `a` gives its bag item 77 and gets 50 gold from `b`.
    fn pair() -> CharacterSavePairDto {
        let mut a = save();
        a.character_id = "a".into();
        let mut b = save();
        b.character_id = "b".into();
        b.items = starter_items(class("warden").unwrap(), &[3, 4]);
        let mut it = a.items[0].clone();
        it.uid = 77;
        it.bound = false;
        it.place = Place::Bag;
        it.slot = 0;
        b.items.push(it);
        a.ledger = vec![trade(-1, Some(77), "b"), trade(50, None, "b")];
        b.ledger = vec![trade(1, Some(77), "a"), trade(-50, None, "a")];
        CharacterSavePairDto { trade_id: 9, a, b }
    }

    #[test]
    fn a_mirrored_trade_passes() {
        assert_eq!(validate_pair(&pair()), Ok(()));
    }

    #[test]
    fn a_trade_that_would_dupe_or_lose_is_refused() {
        // The given item still in the giver's save: a dupe.
        let mut p = pair();
        let it = p.b.items.last().unwrap().clone();
        p.a.items.push(it);
        assert!(matches!(validate_pair(&p), Err(SaveError::Pair(_))));
        // The given item in neither save: a loss.
        let mut p = pair();
        p.b.items.pop();
        assert!(matches!(validate_pair(&p), Err(SaveError::Pair(_))));
        // Ledgers that do not mirror (gold made from nothing).
        let mut p = pair();
        p.a.ledger[1].amount = 500;
        assert!(matches!(validate_pair(&p), Err(SaveError::Pair(_))));
        // One character on both sides.
        let mut p = pair();
        p.b.character_id = "a".into();
        assert!(matches!(validate_pair(&p), Err(SaveError::Pair(_))));
        // A bound item never trades.
        let mut p = pair();
        p.b.items.last_mut().unwrap().bound = true;
        assert!(matches!(validate_pair(&p), Err(SaveError::Pair(_))));
    }

    #[test]
    fn the_companion_has_two_gear_slots_and_a_small_record() {
        let mut s = save();
        s.items[0].place = Place::Companion;
        s.items[0].slot = 1;
        s.state.companion.role = "archer".into();
        s.state.companion.hp = 0.5;
        assert_eq!(validate_save(&s), Ok(()));
        s.items[0].slot = COMPANION_SLOTS;
        assert_eq!(validate_save(&s), Err(SaveError::Slot { uid: 1 }));
        s.items[0].slot = 0;
        s.state.companion.nodes = [("guard".to_owned(), vec!["n".to_owned(); 6])].into();
        assert_eq!(validate_save(&s), Err(SaveError::Range("companion")));
        s.state.companion.nodes.clear();
        s.state.companion.hp = f32::NAN;
        assert_eq!(validate_save(&s), Err(SaveError::Range("companion")));
        // A stash row is never the companion's.
        let mut s = save();
        let mut it = s.items.pop().unwrap();
        it.place = Place::Companion;
        s.stash.push(it);
        assert_eq!(validate_save(&s), Err(SaveError::Slot { uid: 2 }));
    }

    #[test]
    fn a_buy_back_item_cannot_also_be_in_the_bag() {
        let mut s = save();
        let it = s.items[0].clone();
        s.state.journey.buy_back.push(it);
        assert_eq!(validate_save(&s), Err(SaveError::DuplicateUid { uid: 1 }));
    }
}
