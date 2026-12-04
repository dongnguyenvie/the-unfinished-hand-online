//! What a slain Scraper pays: the kill of an elite of the content row `monster`.

use rb_sim_content::common::MonsterRank;

use crate::zone::state::AFFIX_SLOTS;
use crate::zone::systems::{combat, spawner};
use crate::zone::world::ZoneWorld;

/// Scraper `s` fell after player `p` had hurt it. An elite of its level falls in its place at
/// once, credited to the player: xp, loot, quest kills and what else a kill gives come from the
/// monster's path, with the party's share. The body is taken away when the tick ends (quests read
/// it until then), so no client sees one.
pub(super) fn pay(w: &mut ZoneWorld, s: usize, p: u16) {
    let Some(def) = w.db.scrapers.monster else {
        return;
    };
    let at = w.avatars.mv[s];
    let level = w.avatars.sheet[s].level;
    let plain = Some(([0; AFFIX_SLOTS], 0));
    let Some(body) = spawner::spawn(w, def, MonsterRank::Elite, level, at.x, at.z, 0, plain) else {
        return;
    };
    let m = usize::from(body.slot);
    w.monsters.threat[m].credit(p);
    combat::slay(w, m, Some(p));
    w.scrapers.bodies.push(body);
}
