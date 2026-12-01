//! The capstone quests (`docs/specs/mmo.md` §14.2, the P24 follow-up) played from their giver
//! through the zone each one sends the party to: they set the chapter flags in play, and with
//! them the town's rifts open. A teleport stands in for each walk (`tests/story_chapter1.rs`
//! walks), and monsters are left with 1 HP and no barrier: the quest rules are under test.

use std::sync::OnceLock;

use rb_sim_content::ids::{AreaId, ClassId, NpcId, QuestId, ZoneId};
use rb_sim_content::quests::{Action, Giver, KillTarget, Objective};
use rb_sim_content::world::AreaShape;
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::len2;
use rb_sim_rng::Pcg32;

use crate::rpg::build::CharacterSheet;
use crate::zone::systems::endgame::EndgameOp;
use crate::zone::systems::quests::{QuestLog, QuestOp};
use crate::zone::systems::rift::OPEN_KEYSTONE;
use crate::zone::systems::zones::ZoneTarget;
use crate::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use crate::zone::world::{ZoneConfig, ZoneWorld};
use crate::zone::{ZoneCommand, ZoneCommandKind};

fn db() -> &'static ContentDb {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    &CONTENT
        .get_or_init(|| {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../../../content/gen/content.bin"
            );
            Content::decode(&std::fs::read(path).unwrap()).unwrap()
        })
        .db
}

/// A character in one zone of the overworld, driven by teleports: the quest rules are under
/// test here, not the walk (`story_chapter1.rs` walks).
struct Visit {
    w: ZoneWorld,
    a: u16,
}

impl Visit {
    /// Arrives in the zone holding `at`, with the sheet and quest log it left the last one with.
    fn new(zone: usize, terrain: ZoneTerrain, sheet: &CharacterSheet, log: &QuestLog) -> Self {
        let cfg = ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(11)
        };
        let mut w = ZoneWorld::new(cfg, db(), terrain).unwrap();
        w.set_zone(ZoneId(zone as u16));
        let a = w.join_avatar(sheet, 0.0, 4.0).unwrap();
        w.set_quests(a, log);
        let mut v = Self { w, a };
        v.step(20);
        v
    }

    fn step(&mut self, n: u32) {
        for _ in 0..n {
            let l = &mut self.w.avatars.life[usize::from(self.a)];
            l.hp = l.max_hp;
            self.w.tick();
        }
    }

    fn cmd(&mut self, kind: ZoneCommandKind) {
        let avatar = self.a;
        self.w.apply(&[ZoneCommand { avatar, kind }]);
        self.step(1);
    }

    fn log(&self) -> QuestLog {
        *self.w.quests(self.a).unwrap()
    }

    fn sheet(&self) -> CharacterSheet {
        self.w.avatars().sheet[usize::from(self.a)]
    }

    fn stage(&self, q: QuestId) -> Option<u8> {
        let l = self.log();
        l.slot_of(q.0).map(|s| l.slots[s].stage)
    }

    /// Talks to `npc` and reads to the end, taking an offer of `q` or the first way on.
    fn talk(&mut self, npc: NpcId, q: QuestId) {
        let slot = self
            .w
            .npcs()
            .list
            .iter()
            .position(|s| s.npc == Some(npc))
            .expect("the NPC stands in its zone");
        let s = self.w.npcs().list[slot];
        assert!(self.w.gm_teleport(self.a, s.x + 1.0, s.z));
        self.step(2);
        self.cmd(ZoneCommandKind::Quest(QuestOp::Talk { npc: slot as u16 }));
        for _ in 0..60 {
            let view = *self.w.dialogue(self.a).unwrap();
            if !view.is_open() {
                return;
            }
            let node = &db()
                .dialogues
                .get(usize::from(view.dialogue))
                .unwrap()
                .nodes[usize::from(view.node)];
            let allowed: Vec<usize> = (0..node.choices.len())
                .filter(|c| view.choices & (1 << c) != 0)
                .collect();
            let offers = |c: usize, wanted: Option<QuestId>| {
                node.choices[c]
                    .actions
                    .iter()
                    .any(|a| matches!(a, Action::OfferQuest(o) if wanted.is_none_or(|w| w == *o)))
            };
            let choice = allowed
                .iter()
                .copied()
                .find(|&c| offers(c, Some(q)))
                .or_else(|| {
                    // A greeting with other offers: say goodbye (the last line).
                    let hub = (0..node.choices.len()).any(|c| offers(c, None));
                    if hub {
                        allowed.last().copied()
                    } else {
                        allowed.first().copied()
                    }
                })
                .expect("a way on");
            self.cmd(ZoneCommandKind::Quest(QuestOp::Choose {
                node: view.node,
                choice: choice as u8,
            }));
        }
        panic!("the dialogue does not end");
    }

    /// Kills the nearest live monster of `def` with the character's own attacks.
    fn kill(&mut self, def: usize) {
        let me = usize::from(self.a);
        let (px, pz) = (self.w.avatars().mv[me].x, self.w.avatars().mv[me].z);
        let m = self.w.monsters();
        let slot = (0..m.used.len())
            .filter(|&s| m.used[s] && m.life[s].hp > 0.0 && m.info[s].def.index() == def)
            .min_by(|&x, &y| {
                let d = |s: usize| len2(m.pos[s].x - px, m.pos[s].z - pz);
                d(x).total_cmp(&d(y))
            })
            .unwrap_or_else(|| panic!("no `{}` was spawned", db().monsters.get(def).unwrap().key));
        let r = self.w.monster_ref(slot as u16).unwrap();
        let p = self.w.monsters().pos[slot];
        assert!(self.w.gm_teleport(self.a, p.x + 1.0, p.z));
        for _ in 0..600 {
            if self.w.monster_ref(r.slot) != Some(r) || self.w.monsters().life[slot].hp <= 0.0 {
                self.cmd(ZoneCommandKind::Stop);
                self.step(5);
                return;
            }
            let life = &mut self.w.monsters.life[slot];
            life.hp = life.hp.min(1.0);
            life.barrier = 0.0;
            self.cmd(ZoneCommandKind::Target {
                target: Some(r),
                pursue: true,
            });
        }
        panic!("the monster did not die");
    }
}

fn hearthmere() -> ZoneTerrain {
    let town = db().zones.find("hearthmere").unwrap();
    zone_terrain(town, (0.0, 0.0))
}

fn zone_terrain(zone: usize, around: (f32, f32)) -> ZoneTerrain {
    let [zx, zz] = db().zones.get(zone).unwrap().at.expect("an overworld zone");
    ZoneTerrain::generate_overworld_rect(
        DEFAULT_WORLD_SEED,
        i32::from(zx),
        i32::from(zz),
        around.0.floor() as i32 - 96,
        around.1.floor() as i32 - 96,
        192,
        192,
    )
}

fn circle(area: AreaId) -> (f32, f32) {
    match db().areas.get(area.index()).unwrap().shape {
        AreaShape::Circle { x, z, .. } => (x, z),
        _ => panic!("the area is not a circle"),
    }
}

/// Takes capstone quest `key` from its giver in Hearthmere, does each stage where the content
/// puts it, and hands the character's log back.
fn play_capstone(key: &str, sheet: &mut CharacterSheet, log: &mut QuestLog) {
    let q = QuestId(db().quests.find(key).expect(key) as u16);
    let def = db().quests.get(q.index()).unwrap();
    let Giver::Npc(giver) = def.giver else {
        panic!("{key}: given by an NPC");
    };
    let town = db().zones.find("hearthmere").unwrap();
    let mut v = Visit::new(town, hearthmere(), sheet, log);
    v.talk(giver, q);
    if v.stage(q).is_none() && !v.log().done.has(q.index()) {
        v.cmd(ZoneCommandKind::Quest(QuestOp::Accept { quest: q }));
    }
    assert!(v.stage(q).is_some(), "{key}: not given");
    let mut away: Option<(usize, Visit)> = None;
    for _ in 0..200 {
        if v.log().done.has(q.index()) && away.is_none() {
            break;
        }
        let here = away.as_ref().map_or(&v, |a| &a.1);
        if here.log().done.has(q.index()) {
            break;
        }
        let Some(stage) = here.stage(q) else {
            panic!("{key}: the quest left the log unfinished");
        };
        let slot = here.log().slot_of(q.0).unwrap();
        let done = here.log().slots[slot].done;
        let objective = def.stages[usize::from(stage)]
            .objectives
            .iter()
            .enumerate()
            .find(|(n, _)| done & (1 << n) == 0)
            .map(|(_, o)| o);
        let Some(obj) = objective else {
            away.as_mut().map_or(&mut v, |a| &mut a.1).step(5);
            continue;
        };
        match &obj.kind {
            Objective::Talk(n) => {
                if let Some((_, there)) = away.take() {
                    v = Visit::new(town, hearthmere(), &there.sheet(), &there.log());
                }
                v.talk(*n, q);
                v.step(5);
            }
            Objective::Reach | Objective::Kill(_) => {
                let area = obj.area.expect("an area");
                let zone = db().areas.get(area.index()).unwrap().zone.index();
                if away.as_ref().is_none_or(|a| a.0 != zone) {
                    let from = away.as_ref().map_or(&v, |a| &a.1);
                    let (s, l) = (from.sheet(), from.log());
                    away = Some((
                        zone,
                        Visit::new(zone, zone_terrain(zone, circle(area)), &s, &l),
                    ));
                }
                let there = &mut away.as_mut().unwrap().1;
                match &obj.kind {
                    Objective::Kill(KillTarget::Monster(m)) => {
                        there.kill(m.index());
                    }
                    Objective::Reach => {
                        let (x, z) = circle(area);
                        assert!(there.w.gm_teleport(there.a, x, z), "{key}: the cairn");
                        there.step(20);
                    }
                    other => panic!("{key}: unexpected objective {other:?}"),
                }
            }
            other => panic!("{key}: unexpected objective {other:?}"),
        }
    }
    let end = away.as_ref().map_or(&v, |a| &a.1);
    assert!(end.log().done.has(q.index()), "{key}: not finished");
    *sheet = end.sheet();
    *log = end.log();
}

/// §14.2 and the P24 follow-up: the capstone quests set the chapter flags in play, and with
/// them the statue and the obelisk open.
#[test]
fn the_capstone_quests_open_the_higher_tiers() {
    let flag = |log: &QuestLog, key: &str| log.flags.has(db().flags.find(key).unwrap());
    let class = ClassId(db().classes.find("warden").unwrap() as u16);
    let mut uid = 1;
    let mut sheet = CharacterSheet::new_starter(db(), class, &mut Pcg32::new(5, 1), &mut uid);
    sheet.level = 99;
    let mut log = QuestLog::default();
    log.flags.set(db().flags.find("first_term_done").unwrap());

    play_capstone("m4_11_odette_on_the_step", &mut sheet, &mut log);
    assert!(flag(&log, "chapter_2") && !flag(&log, "chapter_3"));
    play_capstone("m6_09_not_him", &mut sheet, &mut log);
    assert!(flag(&log, "chapter_3"));
    assert!(!flag(&log, "chapter_5"));
    play_capstone("m8_02_the_gutter", &mut sheet, &mut log);
    assert!(flag(&log, "chapter_4") && flag(&log, "chapter_5"));

    let town = db().zones.find("hearthmere").unwrap();
    log.keystone = 2;
    let mut v = Visit::new(town, hearthmere(), &sheet, &log);
    assert!(v.w.gm_teleport(v.a, 10.0, -6.0), "the town square");
    v.step(2);
    v.cmd(ZoneCommandKind::Endgame(EndgameOp::OpenRift(OPEN_KEYSTONE)));
    let opened = v.w.transfers().first().map(|t| t.target);
    assert!(
        matches!(opened, Some(ZoneTarget::Rift { level: 2, .. })),
        "{opened:?}"
    );
}
