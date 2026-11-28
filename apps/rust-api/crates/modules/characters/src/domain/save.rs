//! The shape checks of a save before it touches the database (§4.4, §16.3). A save that fails
//! here was built wrong by a node (or forged): the worker rejects it whole and flags the
//! character. Ownership of the uids is checked in the transaction (`app::apply_save`).

use std::collections::BTreeSet;

use rb_game_ticket::mmo::{
    BAG_SIZE, BAR_SIZE, CharacterSaveDto, EQUIP_SLOTS, ItemDto, LOADOUT_SLOTS, MASTERY_LEVEL_MAX,
    Place, STASH_TAB_SIZE, STASH_TABS,
};

use super::{MAX_LEDGER, MAX_PK_KILLS, MAX_QUESTS};

/// The highest rarity index (unique).
const RARITY_MAX: u8 = 4;
const QUALITY_MAX: u8 = 2;
const UPGRADE_MAX: u8 = 10;
const SOCKETS_MAX: usize = 3;
const PK_MODE_MAX: u8 = 3;
const TIER_MAX: u8 = 4;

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
        }
    }
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SaveError::Range(what) | SaveError::TooLong(what) => {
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
    range(fits_i64(it.uid) && it.uid != 0, "item uid")?;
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
    if save.ledger.len() > MAX_LEDGER {
        return Err(SaveError::TooLong("ledger"));
    }
    if save.quests.len() > MAX_QUESTS {
        return Err(SaveError::TooLong("quests"));
    }
    if save.pk_kills.len() > MAX_PK_KILLS {
        return Err(SaveError::TooLong("pk_kills"));
    }
    let mut uids = BTreeSet::new();
    check_set(
        &save.items,
        &[
            (Place::Bag, BAG_SIZE),
            (Place::Equip, EQUIP_SLOTS.len() as u16),
        ],
        &mut uids,
    )?;
    check_set(
        &save.stash,
        &[(Place::Stash, STASH_TABS * STASH_TAB_SIZE)],
        &mut uids,
    )?;
    let mut quests = BTreeSet::new();
    for q in &save.quests {
        if !quests.insert(q.quest.as_str()) {
            return Err(SaveError::DuplicateQuest);
        }
        range(fits_i16(u64::from(q.stage)), "quest stage")?;
        range(i32::try_from(q.completions).is_ok(), "quest completions")?;
    }
    for e in &save.ledger {
        range(e.item_uid.is_none_or(fits_i64), "ledger item uid")?;
    }
    if save
        .pk_kills
        .iter()
        .any(|k| k.killer != save.character_id || uuid::Uuid::parse_str(&k.victim).is_err())
    {
        return Err(SaveError::Killer);
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::domain::starter::{class, starter_items, starter_state};
    use rb_game_ticket::mmo::SaveReason;

    pub(crate) fn save() -> CharacterSaveDto {
        let w = class("warden").unwrap();
        CharacterSaveDto {
            character_id: "c".into(),
            epoch: 1,
            seq: 1,
            reason: SaveReason::Periodic,
            state: starter_state(w),
            items: starter_items(w, &[1, 2]),
            stash: Vec::new(),
            quests: Vec::new(),
            ledger: Vec::new(),
            pk_kills: Vec::new(),
            saved_unix_ms: 0,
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
}
