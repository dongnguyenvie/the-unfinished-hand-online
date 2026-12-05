//! Pet, story companion, and combat trigger action checks.

use rb_sim_content::ContentDb;
use rb_sim_content::combat::{Effect, TriggerAction, TriggerOn};
use rb_sim_content::ids::{Kind, ParamId};

use super::Ctx;

/// The most weak soldiers one trigger rule keeps out (the sim's sketch pool holds them).
const TRIGGER_SOLDIERS_MAX: u8 = 2;

pub(super) fn sketch(db: &ContentDb, pet: rb_sim_content::ids::PetId) -> bool {
    db.pets
        .get(pet.index())
        .is_some_and(|p| p.pool == rb_sim_content::combat::PetPool::Sketch)
}

/// Tamer companions (`docs/content/variety.md`): a `summon` skill names one, nothing else does,
/// and every number is in the range the sim's fixed pools hold.
pub(super) fn pets(cx: &mut Ctx) {
    use rb_sim_content::combat::{Behavior, MAX_PET_KINDS, PetAttack, PetPerk, PetPool};
    let db = cx.db;
    if db.pets.len() > MAX_PET_KINDS {
        cx.errs.push(format!(
            "content/pets.json: at most {MAX_PET_KINDS} companions"
        ));
    }
    for (i, p) in db.pets.rows().iter().enumerate() {
        let positive = [
            p.life[0],
            p.damage[0],
            p.speed,
            p.radius,
            p.attack_time,
            p.cooldown,
            p.scale,
        ];
        let non_negative = [
            p.life[1],
            p.damage[1],
            p.armor[0],
            p.armor[1],
            p.range,
            p.taunt,
            p.resummon,
            p.fade,
            p.weapon_share,
        ];
        if positive.iter().any(|v| !(v.is_finite() && *v > 0.0))
            || non_negative.iter().any(|v| !(v.is_finite() && *v >= 0.0))
        {
            cx.err(Kind::Pet, i, &p.key, "a number is out of range");
        }
        if !(1..=3).contains(&p.cap) {
            cx.err(Kind::Pet, i, &p.key, "`cap` is 1..=3");
        }
        match p.pool {
            PetPool::Pet if p.resummon <= 0.0 || p.fade != 0.0 => cx.err(
                Kind::Pet,
                i,
                &p.key,
                "a `pet` companion has a `resummon` and no `fade`",
            ),
            PetPool::Sketch
                if p.fade <= 0.0
                    || p.resummon != 0.0
                    || p.perk.is_some()
                    || p.attack == PetAttack::Mend =>
            {
                cx.err(
                    Kind::Pet,
                    i,
                    &p.key,
                    "a `sketch` soldier has a `fade`, fights, and has no `resummon` or `perk`",
                )
            }
            _ => {}
        }
        // A perk acts on one attack: a bite cleaves, a shot pierces, a mend shields (#203).
        let fits = match p.perk {
            Some(PetPerk::Cleave) => p.attack == PetAttack::Melee,
            Some(PetPerk::Pierce) => p.attack == PetAttack::Ranged,
            Some(PetPerk::Shield) => p.attack == PetAttack::Mend,
            Some(PetPerk::Burst) | None => true,
        };
        if !fits {
            cx.err(
                Kind::Pet,
                i,
                &p.key,
                "`perk` cleave needs a melee, pierce a ranged, shield a mend companion",
            );
        }
    }
    for (i, s) in db.skills.rows().iter().enumerate() {
        // A command with `eraseSketch` names the soldier it draws over a kill.
        let draws = s.behavior == Behavior::Command
            && db
                .params
                .find("eraseSketch")
                .is_some_and(|k| s.params.get(ParamId(k as u16)).is_some());
        match (s.behavior == Behavior::Summon, s.pet) {
            (true, None) => cx.err(Kind::Skill, i, &s.key, "a `summon` skill names its `pet`"),
            (false, Some(pet)) if !(draws && sketch(db, pet)) => cx.err(
                Kind::Skill,
                i,
                &s.key,
                "only a `summon` skill, or a `command` that draws a sketch soldier, has a `pet`",
            ),
            _ => {}
        }
        if let Some(escort) = s.escort {
            let beside = s.behavior == Behavior::Summon
                && sketch(db, escort)
                && s.pet.is_some_and(|p| sketch(db, p));
            // A rally draws a companion kind as a guest for its time (Overflowing).
            let guest = s.behavior == Behavior::Rally && !sketch(db, escort);
            if !(beside || guest) {
                cx.err(
                    Kind::Skill,
                    i,
                    &s.key,
                    "an `escort` is a sketch soldier beside a sketch `pet` of a `summon` skill, \
                     or a companion a `rally` skill draws",
                );
            }
        }
    }
}

/// Every effect list in the content, with the row that holds it.
fn effect_lists(db: &ContentDb) -> Vec<(Kind, usize, &str, &[Effect])> {
    let mut out = Vec::new();
    for (i, s) in db.skills.rows().iter().enumerate() {
        out.push((Kind::Skill, i, s.key.as_str(), &s.enhance.effects[..]));
        for u in &s.upgrades {
            out.push((Kind::Skill, i, s.key.as_str(), &u.effects[..]));
        }
    }
    for (i, p) in db.passives.rows().iter().enumerate() {
        out.push((Kind::Passive, i, p.key.as_str(), &p.effects[..]));
    }
    for (i, p) in db.key_passives.rows().iter().enumerate() {
        out.push((Kind::KeyPassive, i, p.key.as_str(), &p.effects[..]));
    }
    for (i, b) in db.branches.rows().iter().enumerate() {
        out.push((Kind::Branch, i, b.key.as_str(), &b.effects[..]));
    }
    for (i, a) in db.aspects.rows().iter().enumerate() {
        out.push((Kind::Aspect, i, a.key.as_str(), &a.effects[..]));
    }
    for (i, s) in db.statuses.rows().iter().enumerate() {
        out.push((Kind::Status, i, s.key.as_str(), &s.effects[..]));
    }
    out
}

/// What a trigger's actions need of their trigger: a `spread` reads the foe that died, a
/// `sketch` draws a soldier the sim's pool holds (`near` looks at the spot of a kill), and a
/// free `cast` aims where the cast in progress does.
pub(super) fn actions(cx: &mut Ctx) {
    let db = cx.db;
    for (kind, i, key, effects) in effect_lists(db) {
        for e in effects {
            let Effect::Trigger { on, actions, .. } = e else {
                continue;
            };
            for action in actions {
                match *action {
                    TriggerAction::Spread { count, radius, .. }
                        if *on != TriggerOn::Kill || count == 0 || radius <= 0.0 =>
                    {
                        cx.err(
                            kind,
                            i,
                            key,
                            "a `spread` action needs an `on: kill` trigger, a `count` and a `radius`",
                        );
                    }
                    TriggerAction::Sketch {
                        pet,
                        count,
                        cap,
                        near,
                        ..
                    } => {
                        if !(sketch(db, pet)
                            && (1..=TRIGGER_SOLDIERS_MAX).contains(&cap)
                            && (1..=cap).contains(&count))
                        {
                            cx.err(
                                kind,
                                i,
                                key,
                                format!(
                                    "a `sketch` action draws a sketch soldier, `count` <= `cap` <= {TRIGGER_SOLDIERS_MAX}"
                                ),
                            );
                        }
                        if near < 0.0 || (near > 0.0 && *on != TriggerOn::Kill) {
                            cx.err(
                                kind,
                                i,
                                key,
                                "a `sketch` with `near` needs an `on: kill` trigger",
                            );
                        }
                    }
                    TriggerAction::Cast { .. } if *on != TriggerOn::Cast => {
                        cx.err(kind, i, key, "a `cast` action needs an `on: cast` trigger");
                    }
                    _ => {}
                }
            }
        }
    }
}

/// The story companion (mmo.md §13.10): exactly one row per role, bodies in the sim's ranges and
/// a small tree whose nodes open from earlier ones.
pub(super) fn companions(cx: &mut Ctx) {
    use rb_sim_content::combat::{COMPANION_NODES, COMPANION_ROLES, CompanionEffect, PetAttack};
    let db = cx.db;
    if db.companions.is_empty() {
        return;
    }
    if db.companions.len() != COMPANION_ROLES {
        cx.errs.push(format!(
            "content/companions.json: exactly {COMPANION_ROLES} roles"
        ));
    }
    if db.flags.find("companion_corvin").is_none() {
        cx.errs.push(
            "content/companions.json: the `companion_corvin` flag unlocks the companion".to_owned(),
        );
    }
    for (i, c) in db.companions.rows().iter().enumerate() {
        let b = &c.body;
        let positive = [
            b.life[0],
            b.damage[0],
            b.speed,
            b.radius,
            b.attack_time,
            b.cooldown,
            b.resummon,
            b.scale,
        ];
        let non_negative = [
            b.life[1],
            b.damage[1],
            b.armor[0],
            b.armor[1],
            b.range,
            b.taunt,
        ];
        if positive.iter().any(|v| !(v.is_finite() && *v > 0.0))
            || non_negative.iter().any(|v| !(v.is_finite() && *v >= 0.0))
            || b.perk.is_some()
        {
            cx.err(Kind::Companion, i, &c.key, "a body number is out of range");
        }
        if !(3..=COMPANION_NODES).contains(&c.nodes.len()) {
            cx.err(
                Kind::Companion,
                i,
                &c.key,
                format!("a tree has 3..={COMPANION_NODES} nodes"),
            );
        }
        for (n, node) in c.nodes.iter().enumerate() {
            let fits = match node.effect {
                CompanionEffect::Cleave => b.attack == PetAttack::Melee,
                CompanionEffect::Pierce => b.attack == PetAttack::Ranged,
                CompanionEffect::Mend | CompanionEffect::Shield => b.attack == PetAttack::Mend,
                _ => true,
            };
            let ordered = node.requires.iter().all(|&r| usize::from(r) < n);
            let unique = c.nodes[..n].iter().all(|o| o.key != node.key);
            if !fits || !ordered || !unique || !(node.value.is_finite() && node.value > 0.0) {
                cx.err(
                    Kind::Companion,
                    i,
                    &c.key,
                    format!("node `{}` is not valid", node.key),
                );
            }
        }
    }
}
