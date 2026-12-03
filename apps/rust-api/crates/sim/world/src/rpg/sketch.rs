//! The one Sketch button (`docs/content/class-branches.md`, P8): the skills whose row has
//! `sketchButton` share one slot of the bar. What it draws is the roster chosen in the skill panel
//! (`zone::systems::pets::orders`).

use rb_sim_content::ContentDb;
use rb_sim_content::ids::{ParamId, SkillId};

use crate::rpg::tree::BAR_SIZE;

/// Whether `skill` is one of the button's.
pub fn on_button(db: &ContentDb, skill: SkillId) -> bool {
    let Some(key) = db.params.find("sketchButton").map(|i| ParamId(i as u16)) else {
        return false;
    };
    db.skills
        .get(skill.index())
        .is_some_and(|d| d.params.get(key).is_some_and(|v| v > 0.0))
}

/// The slot of `bar` the button holds.
fn slot_of(db: &ContentDb, bar: &[Option<SkillId>; BAR_SIZE]) -> Option<usize> {
    bar.iter().position(|s| s.is_some_and(|s| on_button(db, s)))
}

/// Whether `skill` has no slot of its own to take: the button is on `bar` already.
pub fn taken(db: &ContentDb, bar: &[Option<SkillId>; BAR_SIZE], skill: SkillId) -> bool {
    on_button(db, skill) && slot_of(db, bar).is_some()
}

/// Before `skill`, not on `bar`, goes into `slot`: the button, if `skill` is one of its and it
/// sits elsewhere, moves there, and what was there takes its old place.
pub fn make_way(
    db: &ContentDb,
    bar: &mut [Option<SkillId>; BAR_SIZE],
    slot: usize,
    skill: SkillId,
) {
    if on_button(db, skill)
        && let Some(old) = slot_of(db, bar)
    {
        bar.swap(slot, old);
    }
}

/// Leaves the first of the button's skills on `bar` and takes the others off.
pub fn one_button(db: &ContentDb, bar: &mut [Option<SkillId>; BAR_SIZE]) {
    let Some(first) = slot_of(db, bar) else {
        return;
    };
    for slot in &mut bar[first + 1..] {
        if slot.is_some_and(|s| on_button(db, s)) {
            *slot = None;
        }
    }
}
