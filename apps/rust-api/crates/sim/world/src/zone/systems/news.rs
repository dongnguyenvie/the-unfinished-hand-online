//! Server news (mmo.md §11.1): the three things the realm hears about, recorded without
//! allocation. The room reads [`ZoneWorld::news`](crate::zone::world::ZoneWorld::news) once a
//! tick and hands each to the node, which limits, words and publishes them off the room loop.
//!
//! - **Boss**: a world boss or a lair boss died. `avatar` earned the most credit, `a` is the
//!   monster def id and `b` how many other players helped.
//! - **Rare find**: `avatar` took a legendary or unique item nobody had held before, from a
//!   monster, boss or chest (a drop with no earlier holder). `a` is the rarity, `b` the unique
//!   row (or [`NO_ID`]), `c` the base row in the high 16 bits and the aspect row (or [`NO_ID`])
//!   in the low ones.
//! - **Duel**: `avatar` won a duel against `other`.
//!
//! A wanderer or Scraper (a bot) never appears in a record, and a duel with one records nothing.

use rb_sim_content::common::Rarity;

use crate::rpg::items::ItemInstance;
use crate::zone::systems::{endgame, pvp};
use crate::zone::world::ZoneWorld;

/// Records one tick can hold; the rest are dropped (news is never worth a stall).
pub const NEWS_MAX: usize = 16;
/// "No row" in a rare-find record.
pub const NO_ID: u32 = 0xFFFF;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum NewsKind {
    Boss = 0,
    Rare = 1,
    Duel = 2,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NewsEvent {
    pub kind: NewsKind,
    pub avatar: u16,
    pub other: u16,
    pub a: u32,
    pub b: u32,
    pub c: u32,
}

impl NewsEvent {
    const EMPTY: Self = Self {
        kind: NewsKind::Boss,
        avatar: 0,
        other: 0,
        a: 0,
        b: 0,
        c: 0,
    };
}

/// The records of the tick, in a fixed array.
#[derive(Clone, Debug)]
pub struct NewsBuf {
    list: [NewsEvent; NEWS_MAX],
    len: usize,
}

impl Default for NewsBuf {
    fn default() -> Self {
        Self {
            list: [NewsEvent::EMPTY; NEWS_MAX],
            len: 0,
        }
    }
}

impl NewsBuf {
    pub fn as_slice(&self) -> &[NewsEvent] {
        &self.list[..self.len]
    }

    fn push(&mut self, e: NewsEvent) {
        if self.len < NEWS_MAX {
            self.list[self.len] = e;
            self.len += 1;
        }
    }
}

/// Forgets the records of the tick before.
pub(crate) fn begin(w: &mut ZoneWorld) {
    w.news.len = 0;
}

/// Monster `m` died: a world boss or a lair boss names who earned the most credit.
pub(crate) fn boss_died(w: &mut ZoneWorld, m: usize) {
    let world = endgame::bosses::is_world_boss(w, m);
    if !world && !endgame::bosses::is_lair_boss(w, m) {
        return;
    }
    let mut top = None::<(u16, f32)>;
    let mut helpers = 0u32;
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] || pvp::wanderer(w, a) {
            continue;
        }
        let credit = if world {
            endgame::bosses::damage_of(w, m, a)
        } else {
            w.monsters.threat[m]
                .entries
                .iter()
                .filter(|e| usize::from(e.0) == a)
                .map(|e| e.1)
                .sum::<f32>()
        };
        let credited = credit > 0.0 || (!world && w.monsters.threat[m].has_credit(a as u16));
        if !credited {
            continue;
        }
        helpers += 1;
        if top.is_none_or(|t| credit > t.1) {
            top = Some((a as u16, credit));
        }
    }
    let Some((avatar, _)) = top else {
        return;
    };
    w.news.push(NewsEvent {
        kind: NewsKind::Boss,
        avatar,
        other: 0,
        a: u32::from(w.monsters.info[m].def.0),
        b: helpers - 1,
        c: 0,
    });
}

/// Avatar `a` took `item` from a drop nobody had held (`from` was 0).
pub(crate) fn item_taken(w: &mut ZoneWorld, a: usize, item: &ItemInstance) {
    if !matches!(item.rarity, Rarity::Legendary | Rarity::Unique) || pvp::wanderer(w, a) {
        return;
    }
    let unique = item.unique.map_or(NO_ID, |u| u32::from(u.0));
    let aspect = item.aspect.map_or(NO_ID, |s| u32::from(s.id.0));
    w.news.push(NewsEvent {
        kind: NewsKind::Rare,
        avatar: a as u16,
        other: 0,
        a: item.rarity as u32,
        b: unique,
        c: (u32::from(item.base.0) << 16) | aspect,
    });
}

/// `winner` beat `loser` in a duel; a bot on either side records nothing.
pub(crate) fn duel_won(w: &mut ZoneWorld, winner: usize, loser: usize) {
    if pvp::wanderer(w, winner) || pvp::wanderer(w, loser) {
        return;
    }
    w.news.push(NewsEvent {
        kind: NewsKind::Duel,
        avatar: winner as u16,
        other: loser as u16,
        a: 0,
        b: 0,
        c: 0,
    });
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use rb_sim_content::endgame::BossRule;
    use rb_sim_content::common::{MonsterRank, Rarity};
    use rb_sim_content::ids::{ClassId, ItemBaseId, MonsterId};
    use rb_sim_content::{Content, ContentDb};
    use rb_sim_rng::Pcg32;

    use super::*;
    use crate::rpg::build::CharacterSheet;
    use crate::rpg::items::{RollOptions, generate_item};
    use crate::zone::systems::loot::{self, DropPayload};
    use crate::zone::systems::pvp::PvpRestore;
    use crate::zone::systems::{combat, endgame};
    use crate::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
    use crate::zone::world::ZoneConfig;

    static CONTENT: LazyLock<Content> = LazyLock::new(|| {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../../content/gen/content.bin"
        );
        let bytes = std::fs::read(path).expect("content/gen/content.bin missing");
        Content::decode(&bytes).expect("valid content.bin")
    });

    static TERRAIN: LazyLock<ZoneTerrain> =
        LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 1, 0));

    fn db() -> &'static ContentDb {
        &CONTENT.db
    }

    fn sheet(level: u8) -> CharacterSheet {
        let mut rng = Pcg32::new(7, 1);
        let mut uid = 1;
        let mut s = CharacterSheet::new_starter(db(), ClassId(0), &mut rng, &mut uid);
        s.level = level;
        s
    }

    fn world_with_avatars(specs: &[(bool, bool)]) -> (ZoneWorld, Vec<usize>) {
        let mut w = ZoneWorld::new(
            ZoneConfig {
                spawning: false,
                ..ZoneConfig::overworld(11)
            },
            db(),
            TERRAIN.clone(),
        )
        .expect("zone world");
        let mut ids = Vec::new();
        for (i, &(wanderer, scraper)) in specs.iter().enumerate() {
            let slot = w
                .join_avatar(&sheet(25), 10.0 + i as f32 * 0.5, 10.0)
                .expect("avatar slot");
            w.set_pvp(
                slot,
                &PvpRestore {
                    key: 100 + i as u64,
                    wanderer,
                    scraper,
                    ..PvpRestore::default()
                },
            );
            ids.push(slot as usize);
        }
        (w, ids)
    }

    fn boss_def() -> MonsterId {
        db().bosses
            .rows()
            .iter()
            .find(|b| matches!(b.rule, BossRule::World { .. }))
            .expect("world boss in content")
            .monster
    }

    fn normal_def() -> MonsterId {
        MonsterId(0)
    }

    #[test]
    fn world_boss_kill_names_top_credit_and_excludes_bots() {
        // 0: real, 1: real (top credit), 2: wanderer, 3: scraper
        let (mut w, ids) = world_with_avatars(&[
            (false, false),
            (false, false),
            (true, false),
            (true, true),
        ]);
        let def = boss_def();
        let r = w
            .spawn_monster(def, MonsterRank::Boss, 25, 10.0, 10.0)
            .expect("boss slot");
        let m = usize::from(r.slot);
        endgame::bosses::track(&mut w, r);
        endgame::bosses::on_damage(&mut w, m, ids[0] as u16, 120.0);
        endgame::bosses::on_damage(&mut w, m, ids[1] as u16, 500.0);
        endgame::bosses::on_damage(&mut w, m, ids[2] as u16, 9999.0);
        endgame::bosses::on_damage(&mut w, m, ids[3] as u16, 9999.0);

        begin(&mut w);
        combat::slay(&mut w, m, Some(ids[2] as u16));

        let evs = w.news();
        assert_eq!(evs.len(), 1);
        assert_eq!(evs[0].kind, NewsKind::Boss);
        assert_eq!(evs[0].avatar, ids[1] as u16);
        assert_eq!(evs[0].a, u32::from(def.0));
        assert_eq!(evs[0].b, 1, "only the one other real player counts");
    }

    #[test]
    fn lair_boss_and_normal_monster_and_bot_only_kills() {
        let (mut w, ids) = world_with_avatars(&[(false, false), (true, false)]);
        let bdef = boss_def();
        let r = w
            .spawn_monster(bdef, MonsterRank::Boss, 25, 10.0, 10.0)
            .expect("lair boss");
        let m = usize::from(r.slot);
        w.endgame.bosses.lair = Some(r);
        w.monsters.threat[m].add(ids[0] as u16, 300.0);
        w.monsters.threat[m].add(ids[1] as u16, 900.0);

        begin(&mut w);
        combat::slay(&mut w, m, Some(ids[0] as u16));
        assert_eq!(w.news().len(), 1);
        assert_eq!(w.news()[0].kind, NewsKind::Boss);
        assert_eq!(w.news()[0].avatar, ids[0] as u16);
        assert_eq!(w.news()[0].b, 0, "bot does not count as helper");

        // Bot-only lair boss kill emits nothing.
        let r2 = w
            .spawn_monster(bdef, MonsterRank::Boss, 25, 12.0, 10.0)
            .expect("lair boss 2");
        let m2 = usize::from(r2.slot);
        w.endgame.bosses.lair = Some(r2);
        w.monsters.threat[m2].add(ids[1] as u16, 900.0);
        begin(&mut w);
        combat::slay(&mut w, m2, Some(ids[1] as u16));
        assert!(w.news().is_empty(), "bot-only kill emits no news");

        // Regular non-boss monster emits nothing.
        let rn = w
            .spawn_monster(normal_def(), MonsterRank::Normal, 25, 14.0, 10.0)
            .expect("normal monster");
        let n = usize::from(rn.slot);
        w.monsters.threat[n].add(ids[0] as u16, 50.0);
        begin(&mut w);
        combat::slay(&mut w, n, Some(ids[0] as u16));
        assert!(w.news().is_empty(), "normal monster emits no news");
    }

    #[test]
    fn rare_find_triggers_for_fresh_legendary_and_unique_only() {
        let (mut w, ids) = world_with_avatars(&[(false, false), (true, false)]);
        let real = ids[0];
        let bot = ids[1];
        let mut rng = Pcg32::new(42, 1);

        let leg = generate_item(
            db(),
            &mut rng,
            1001,
            &RollOptions {
                ilvl: 25,
                rarity: Some(Rarity::Legendary),
                base: Some(ItemBaseId(0)),
                class_id: Some(ClassId(0)),
                ..RollOptions::default()
            },
        );
        let rare = generate_item(
            db(),
            &mut rng,
            1002,
            &RollOptions {
                ilvl: 25,
                rarity: Some(Rarity::Rare),
                base: Some(ItemBaseId(0)),
                class_id: Some(ClassId(0)),
                ..RollOptions::default()
            },
        );
        let uniq = generate_item(
            db(),
            &mut rng,
            1003,
            &RollOptions {
                ilvl: 25,
                rarity: Some(Rarity::Unique),
                base: Some(ItemBaseId(0)),
                class_id: Some(ClassId(0)),
                ..RollOptions::default()
            },
        );

        // Fresh legendary drop picked up by real player -> news.
        begin(&mut w);
        let pos = w.avatars.mv[real];
        let did = loot::spawn(
            &mut w,
            DropPayload::Item(leg),
            real as u16,
            pos.x,
            pos.z,
            pos.x,
            pos.z,
            false,
        )
        .expect("drop");
        loot::want(&mut w, real, did);
        for _ in 0..12 {
            loot::run(&mut w);
        }
        assert_eq!(w.news().len(), 1);
        assert_eq!(w.news()[0].kind, NewsKind::Rare);
        assert_eq!(w.news()[0].avatar, real as u16);
        assert_eq!(w.news()[0].a, Rarity::Legendary as u32);

        // Fresh unique drop picked up by real player -> news.
        begin(&mut w);
        let did_u = loot::spawn(
            &mut w,
            DropPayload::Item(uniq),
            real as u16,
            pos.x,
            pos.z,
            pos.x,
            pos.z,
            false,
        )
        .expect("unique drop");
        loot::want(&mut w, real, did_u);
        for _ in 0..12 {
            loot::run(&mut w);
        }
        assert_eq!(w.news().len(), 1);
        assert_eq!(w.news()[0].kind, NewsKind::Rare);
        assert_eq!(w.news()[0].a, Rarity::Unique as u32);

        // Rare (not legendary/unique) -> no news.
        begin(&mut w);
        let did_r = loot::spawn(
            &mut w,
            DropPayload::Item(rare),
            real as u16,
            pos.x,
            pos.z,
            pos.x,
            pos.z,
            false,
        )
        .expect("rare drop");
        loot::want(&mut w, real, did_r);
        for _ in 0..12 {
            loot::run(&mut w);
        }
        assert!(w.news().is_empty());

        // Thrown-out legendary picked up again -> no news.
        begin(&mut w);
        assert!(loot::throw(&mut w, real as u16, leg));
        let thrown_id = w.drops.list.last().expect("thrown drop").id;
        loot::want(&mut w, real, thrown_id);
        for _ in 0..12 {
            loot::run(&mut w);
        }
        assert!(w.news().is_empty(), "thrown item must not emit rare news");

        // Fresh legendary picked up by a bot -> no news.
        begin(&mut w);
        let bpos = w.avatars.mv[bot];
        let did_b = loot::spawn(
            &mut w,
            DropPayload::Item(leg),
            bot as u16,
            bpos.x,
            bpos.z,
            bpos.x,
            bpos.z,
            false,
        )
        .expect("bot drop");
        loot::want(&mut w, bot, did_b);
        for _ in 0..12 {
            loot::run(&mut w);
        }
        assert!(w.news().is_empty(), "bot pickup must not emit rare news");
    }

    #[test]
    fn duel_won_excludes_bots() {
        let (mut w, ids) = world_with_avatars(&[
            (false, false),
            (false, false),
            (true, false),
            (true, true),
        ]);

        begin(&mut w);
        duel_won(&mut w, ids[0], ids[1]);
        assert_eq!(w.news().len(), 1);
        assert_eq!(w.news()[0].kind, NewsKind::Duel);
        assert_eq!(w.news()[0].avatar, ids[0] as u16);
        assert_eq!(w.news()[0].other, ids[1] as u16);

        begin(&mut w);
        duel_won(&mut w, ids[0], ids[2]);
        duel_won(&mut w, ids[2], ids[0]);
        duel_won(&mut w, ids[0], ids[3]);
        duel_won(&mut w, ids[3], ids[0]);
        assert!(w.news().is_empty(), "duels with bots emit nothing");
    }
}
