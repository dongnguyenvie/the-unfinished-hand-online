//! Story companion (§13.10) and Tamer companion roster conversion.

use std::collections::BTreeMap;

use rb_game_ticket::mmo::{BondDto, CompanionDto, PetEntryDto, PetsDto};
use rb_sim_content::ContentDb;
use rb_sim_content::ids::PetId;
use rb_sim_world::zone::systems::companion::CompanionSave;
use rb_sim_world::zone::systems::pets::{BOND_CAP, Bond, PetOrder, PetSave};

// ---- The story companion ---------------------------------------------------------------------

/// The sim form of `state.companion`; a role or node the content no longer has drops out (the
/// sim drops picks the tree no longer allows).
pub(super) fn companion_of(d: &CompanionDto, db: &ContentDb) -> CompanionSave {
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
pub(super) fn companion_dto(
    s: &CompanionSave,
    base: &CompanionDto,
    db: &ContentDb,
) -> CompanionDto {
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
pub(super) fn pets_of(p: Option<&PetsDto>, db: &ContentDb) -> PetSave {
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
pub(super) fn pets_dto(p: &PetSave, db: &ContentDb) -> Option<PetsDto> {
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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::collections::BTreeMap;

    use rb_game_ticket::mmo::Place;

    use super::super::test_support::{ZONE, character, db, row, sorted, ticket};
    use super::super::{record_of, save_of};
    use super::*;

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
}
