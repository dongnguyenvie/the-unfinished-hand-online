//! Act II part 4 (`m4_06_brinewick` through `m4_10_sir_brannoc`) played through the sim on the
//! real overworld terrain of `tidestones` and `hearthmere`, up to the hand-over to Odette.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

use std::collections::{BTreeMap, VecDeque};
use std::sync::OnceLock;

use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::{AreaId, ClassId, MonsterId, NpcId, QuestId, ZoneId};
use rb_sim_content::quests::{
    Action, Condition, Giver, KillTarget, Objective, ObjectiveDef, QuestDef,
};
use rb_sim_content::world::AreaShape;
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::{len2, sqrt};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::stats::stat_points_earned;
use rb_sim_world::zone::systems::quests::{QuestLog, QuestOp, QuestSlot};
use rb_sim_world::zone::systems::skills::{CastRequest, Tonic};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{
    InputFrame, MonsterRef, NONE, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneWorld,
};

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

fn quest_id(key: &str) -> QuestId {
    QuestId(
        db().quests
            .find(key)
            .unwrap_or_else(|| panic!("no quest {key}")) as u16,
    )
}

fn qdef(q: QuestId) -> &'static QuestDef {
    db().quests.get(q.index()).unwrap()
}

fn level_of(c: &Condition) -> u8 {
    match c {
        Condition::LevelGe(n) => *n,
        Condition::All(all) => all.iter().map(level_of).max().unwrap_or(1),
        _ => 1,
    }
}

struct Play {
    w: ZoneWorld,
    t: u64,
    a: u16,
    zone: usize,
    x0: i32,
    z0: i32,
    now: String,
}

impl Play {
    fn in_zone(
        zone_key: &str,
        start_x: f32,
        start_z: f32,
        sheet: &CharacterSheet,
        log: &QuestLog,
    ) -> Self {
        let zone = db()
            .zones
            .find(zone_key)
            .unwrap_or_else(|| panic!("no zone {zone_key}"));
        let [zx, zz] = db().zones.get(zone).unwrap().at.unwrap();
        let (zx, zz) = (i32::from(zx), i32::from(zz));
        let (x0, z0, _, _) = ZoneTerrain::zone_bounds(zx, zz);
        let terrain = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, zx, zz);
        let cfg = ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(11)
        };
        let mut w = ZoneWorld::new(cfg, db(), terrain).unwrap();
        w.set_zone(ZoneId(zone as u16));
        let t = 20_000 * 86_400_000;
        w.set_clock(t);
        let a = w.join_avatar(sheet, start_x, start_z).unwrap();
        w.set_quests(a, log);
        let mut p = Self {
            w,
            t,
            a,
            zone,
            x0,
            z0,
            now: String::new(),
        };
        p.step(20);
        p
    }

    fn i(&self) -> usize {
        usize::from(self.a)
    }

    fn sheet(&self) -> CharacterSheet {
        self.w.avatars().sheet[self.i()]
    }

    fn log(&self) -> &QuestLog {
        self.w.quests(self.a).unwrap()
    }

    fn step(&mut self, n: u32) {
        for _ in 0..n {
            self.t += 50;
            self.w.set_clock(self.t);
            self.w.tick();
        }
    }

    fn cmd(&mut self, kind: ZoneCommandKind) {
        let avatar = self.a;
        self.w.apply(&[ZoneCommand { avatar, kind }]);
        self.step(1);
        assert!(
            !self.w.avatars().life[self.i()].dead,
            "{}: the avatar died at {:?}",
            self.now,
            self.pos()
        );
    }

    fn op(&mut self, op: QuestOp) {
        self.cmd(ZoneCommandKind::Quest(op));
    }

    fn slot(&self, q: QuestId) -> Option<QuestSlot> {
        let l = self.log();
        l.slot_of(q.0).map(|s| l.slots[s])
    }

    fn done(&self, q: QuestId) -> bool {
        self.log().done.has(q.index())
    }

    fn flag(&self, key: &str) -> bool {
        self.log().flags.has(db().flags.find(key).unwrap())
    }

    fn pos(&self) -> (f32, f32) {
        let m = &self.w.avatars().mv[self.i()];
        (m.x, m.z)
    }

    fn raise_level(&mut self, level: u8) {
        let mut sheet = self.w.avatars().sheet[self.i()];
        sheet.level = sheet.level.max(level);
        let free = stat_points_earned(sheet.level).saturating_sub(sheet.attributes.spent() as u16);
        let own = free - free / 2;
        sheet.attributes.vigor += free / 2;
        sheet.attributes.might += own;
        sheet.stat_points = 0;
        self.w.set_sheet(self.a, &sheet);
        self.step(1);
    }

    fn area_centre(&self, a: AreaId) -> (f32, f32, f32) {
        let def = db().areas.get(a.index()).unwrap();
        match def.shape {
            AreaShape::Circle { x, z, r } => (x, z, r),
            AreaShape::Rect { x0, z0, x1, z1 } => (
                (x0 + x1) / 2.0,
                (z0 + z1) / 2.0,
                (x1 - x0).min(z1 - z0) / 2.0,
            ),
            AreaShape::Zone => self.pos_as_circle(),
            _ => panic!("{}: area {} is not a circle or zone", self.now, def.key),
        }
    }

    fn pos_as_circle(&self) -> (f32, f32, f32) {
        let (x, z) = self.pos();
        (x, z, 4.0)
    }

    fn path(&self, tx: f32, tz: f32, near: f32) -> Vec<(f32, f32)> {
        let terrain = self.w.terrain();
        let n = 1024_i32;
        let centre = |c: i32| {
            (
                (self.x0 + c % n) as f32 + 0.5,
                (self.z0 + c / n) as f32 + 0.5,
            )
        };
        let (sx, sz) = self.pos();
        let start = (sz.floor() as i32 - self.z0) * n + (sx.floor() as i32 - self.x0);
        let mut from = vec![-1_i32; (n * n) as usize];
        from[start as usize] = start;
        let mut open = VecDeque::from([start]);
        while let Some(c) = open.pop_front() {
            let (x, z) = centre(c);
            if len2(x - tx, z - tz) <= near * near {
                let mut path = vec![(x, z)];
                let mut at = c;
                while at != start {
                    at = from[at as usize];
                    path.push(centre(at));
                }
                path.reverse();
                return path;
            }
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (cx, cz) = (c % n + dx, c / n + dz);
                if !(1..n - 1).contains(&cx) || !(1..n - 1).contains(&cz) {
                    continue;
                }
                let next = cz * n + cx;
                let (nx, nz) = centre(next);
                if from[next as usize] < 0 && terrain.is_circle_walkable(nx, nz, 0.45) {
                    from[next as usize] = c;
                    open.push_back(next);
                }
            }
        }
        panic!("{}: no way on foot to ({tx}, {tz})", self.now);
    }

    fn head_for(&mut self, x: f32, z: f32) {
        let (px, pz) = self.pos();
        let (ex, ez) = (x - px, z - pz);
        let d = sqrt(len2(ex, ez)).max(0.001);
        self.cmd(ZoneCommandKind::Input(InputFrame {
            move_x: ex / d,
            move_z: ez / d,
            flags: 0,
        }));
    }

    fn walk(&mut self, tx: f32, tz: f32, near: f32) {
        let (px, pz) = self.pos();
        if len2(px - tx, pz - tz) <= near * near {
            return;
        }
        for (x, z) in self.path(tx, tz, near) {
            let mut ticks = 0;
            loop {
                let (px, pz) = self.pos();
                if len2(x - px, z - pz) < 0.4 * 0.4 {
                    break;
                }
                self.head_for(x, z);
                ticks += 1;
                assert!(ticks < 200, "{}: stuck near ({px}, {pz})", self.now);
            }
        }
        self.cmd(ZoneCommandKind::Stop);
    }

    fn walk_into(&mut self, a: AreaId) {
        let def = db().areas.get(a.index()).unwrap();
        if matches!(def.shape, AreaShape::Zone) {
            return;
        }
        let (x, z, r) = self.area_centre(a);
        self.walk(x, z, (r * 0.6).max(1.0));
    }

    fn npc(&self, n: NpcId) -> Option<u16> {
        self.w
            .npcs()
            .list
            .iter()
            .position(|s| s.npc == Some(n) && s.owner == self.a)
            .or_else(|| {
                self.w
                    .npcs()
                    .list
                    .iter()
                    .position(|s| s.npc == Some(n) && s.owner == NONE)
            })
            .map(|i| i as u16)
    }

    fn approach(&mut self, n: NpcId) -> u16 {
        let key = &db().npcs.get(n.index()).unwrap().key;
        let slot = self
            .npc(n)
            .unwrap_or_else(|| panic!("{}: {key} is not standing anywhere", self.now));
        let s = self.w.npcs().list[usize::from(slot)];
        self.walk(s.x, s.z, 2.0);
        slot
    }

    fn talk(&mut self, n: NpcId) {
        let slot = self.approach(n);
        self.op(QuestOp::Talk { npc: slot });
        self.read(None);
    }

    fn read(&mut self, offer: Option<QuestId>) -> bool {
        let mut offered = false;
        for _ in 0..60 {
            let view = *self.w.dialogue(self.a).unwrap();
            if !view.is_open() {
                return offered;
            }
            let d = db().dialogues.get(usize::from(view.dialogue)).unwrap();
            let node = &d.nodes[usize::from(view.node)];
            let allowed: Vec<usize> = (0..node.choices.len())
                .filter(|c| view.choices & (1 << c) != 0)
                .collect();
            let offers = |c: &usize, q: Option<QuestId>| {
                node.choices[*c]
                    .actions
                    .iter()
                    .any(|a| matches!(a, Action::OfferQuest(o) if q.is_none_or(|q| q == *o)))
            };
            let wanted = offer.and_then(|q| allowed.iter().copied().find(|c| offers(c, Some(q))));
            let choice = if let Some(c) = wanted {
                offered = true;
                c
            } else {
                *allowed
                    .first()
                    .unwrap_or_else(|| panic!("{}: `{}` has no way on", self.now, node.key))
            };
            self.op(QuestOp::Choose {
                node: view.node,
                choice: choice as u8,
            });
        }
        panic!("{}: the dialogue does not end", self.now);
    }

    fn take(&mut self, q: QuestId) {
        let d = qdef(q);
        self.raise_level(level_of(&d.requires).max(d.level));
        if let Giver::Auto(when) = &d.giver {
            self.raise_level(level_of(when));
        }
        match &d.giver {
            Giver::Npc(n) => {
                let slot = self.approach(*n);
                self.op(QuestOp::Talk { npc: slot });
                if self.slot(q).is_none() && !self.read(Some(q)) {
                    self.op(QuestOp::Talk { npc: slot });
                    assert!(
                        self.read(Some(q)),
                        "{}: the giver never offers it",
                        self.now
                    );
                }
                self.read(None);
                if self.slot(q).is_none() {
                    self.op(QuestOp::Accept { quest: q });
                }
            }
            Giver::Area(a) => self.walk_into(*a),
            Giver::Auto(_) => self.step(40),
            other => panic!("{}: unexpected giver {other:?}", self.now),
        }
        self.step(2);
        assert!(
            self.slot(q).is_some() || self.done(q),
            "{}: the quest was not given",
            self.now
        );
    }

    fn matches(&self, slot: usize, what: &KillTarget) -> bool {
        let m = &self.w.monsters().info[slot];
        let def = db().monsters.get(m.def.index()).unwrap();
        match what {
            KillTarget::Monster(id) => *id == m.def,
            KillTarget::Tag(t) => def.tags.contains(t),
            other => panic!("{}: unexpected kill target {other:?}", self.now),
        }
    }

    fn find(&self, pred: impl Fn(usize) -> bool) -> Option<MonsterRef> {
        let (px, pz) = self.pos();
        let m = self.w.monsters();
        (0..m.used.len())
            .filter(|&s| {
                m.used[s]
                    && m.life[s].hp > 0.0
                    && (m.info[s].personal_to == NONE || m.info[s].personal_to == self.a)
                    && pred(s)
            })
            .min_by(|&x, &y| {
                let d = |s: usize| len2(m.pos[s].x - px, m.pos[s].z - pz);
                d(x).total_cmp(&d(y))
            })
            .and_then(|s| self.w.monster_ref(s as u16))
    }

    fn rest(&mut self) {
        for _ in 0..900 {
            let l = self.w.avatars().life[self.i()];
            let (px, pz) = self.pos();
            let near = |s: usize| {
                let p = self.w.monsters().pos[s];
                len2(p.x - px, p.z - pz) < 144.0
            };
            if l.hp >= l.max_hp * 0.9 || self.find(near).is_some() {
                return;
            }
            self.cmd(ZoneCommandKind::Stop);
        }
    }

    fn fight(&mut self, r: MonsterRef) {
        for tick in 0..6000_u32 {
            if self.w.monster_ref(r.slot) != Some(r)
                || self.w.monsters().life[usize::from(r.slot)].hp <= 0.0
            {
                self.cmd(ZoneCommandKind::Stop);
                return;
            }
            if tick % 200 == 0 {
                let p = self.w.monsters().pos[usize::from(r.slot)];
                self.walk(p.x, p.z, 3.0);
            }
            let l = self.w.avatars().life[self.i()];
            if l.hp < l.max_hp * 0.6 {
                self.cmd(ZoneCommandKind::Tonic(Tonic::Healing));
            }
            if tick % 10 == 5 {
                let p = self.w.monsters().pos[usize::from(r.slot)];
                self.cmd(ZoneCommandKind::Cast(CastRequest {
                    slot: (tick / 10 % 2) as u8,
                    target: Some(r),
                    point: Some((p.x, p.z)),
                }));
            } else {
                self.cmd(ZoneCommandKind::Target {
                    target: Some(r),
                    pursue: true,
                });
            }
        }
        panic!("{}: the monster did not die", self.now);
    }

    fn supply(&mut self, id: MonsterId) -> MonsterRef {
        let def = db().monsters.get(id.index()).unwrap();
        assert!(
            db().spots
                .rows()
                .iter()
                .any(|s| s.zone.index() == self.zone && s.pack.iter().any(|p| p.monster == id)),
            "{}: nothing in this zone supplies `{}`",
            self.now,
            def.key
        );
        let level = self.w.avatars().sheet[self.i()].level.min(20);
        let (px, pz) = self.pos();
        let (x, z) = [(1.5, 0.0), (-1.5, 0.0), (0.0, 1.5), (0.0, -1.5)]
            .map(|(dx, dz)| (px + dx, pz + dz))
            .into_iter()
            .find(|&(x, z)| self.w.terrain().is_walkable(x, z))
            .unwrap_or((px, pz));
        self.w
            .spawn_monster(id, MonsterRank::Normal, level, x, z)
            .unwrap()
    }

    fn work(&mut self, obj: &'static ObjectiveDef, turn: u32) {
        if let Some(a) = obj.area
            && !matches!(obj.kind, Objective::Reach)
            && turn == 0
        {
            self.walk_into(a);
        }
        match &obj.kind {
            Objective::Reach => self.walk_into(obj.area.unwrap()),
            Objective::Talk(n) => self.talk(*n),
            Objective::Interact { object, .. } => {
                if let Some(a) = obj.area {
                    self.walk_into(a);
                }
                self.op(QuestOp::Use {
                    object: *object,
                    element: 0,
                });
            }
            Objective::Kill(what) => {
                self.rest();
                let r = match self.find(|s| self.matches(s, what)) {
                    Some(r) => r,
                    None => match what {
                        KillTarget::Monster(id) => self.supply(*id),
                        KillTarget::Tag(t) => {
                            let id = db()
                                .spots
                                .rows()
                                .iter()
                                .filter(|s| s.zone.index() == self.zone)
                                .flat_map(|s| s.pack.iter())
                                .find(|p| {
                                    db().monsters
                                        .get(p.monster.index())
                                        .unwrap()
                                        .tags
                                        .contains(t)
                                })
                                .map(|p| p.monster)
                                .expect("spot with matching tag");
                            self.supply(id)
                        }
                        other => panic!("{}: no live monster for {other:?}", self.now),
                    },
                };
                self.fight(r);
            }
            Objective::Defend { .. } => match self.find(|_| true) {
                Some(r) => self.fight(r),
                None => self.step(20),
            },
            Objective::Survive => {
                self.walk_into(obj.area.unwrap());
                self.step(100);
            }
            // The quest's `signal` is run by the last line of the talk with whoever stands there.
            Objective::Signal => {
                let area = obj.area.unwrap();
                let n = db()
                    .npcs
                    .rows()
                    .iter()
                    .position(|n| n.area == area)
                    .expect("an npc in the signal's area");
                self.talk(NpcId(n as u16));
            }
            other => panic!("{}: unexpected objective {other:?}", self.now),
        }
    }

    fn stage(&self, key: &str) -> Option<&'static str> {
        let q = quest_id(key);
        self.slot(q)
            .map(|s| qdef(q).stages[usize::from(s.stage)].key.as_str())
    }

    fn play(&mut self, key: &str) {
        self.play_to(key, None);
    }

    /// Plays `key` to its end, or until it enters the stage `until` (one in another zone).
    fn play_to(&mut self, key: &str, until: Option<&str>) {
        let q = quest_id(key);
        self.now = key.into();
        assert!(!self.done(q), "{key} was done before it was played");
        self.rest();
        self.take(q);
        let mut turns: BTreeMap<(u8, usize), u32> = BTreeMap::new();
        for _ in 0..600 {
            if self.done(q) || (until.is_some() && self.stage(key) == until) {
                return;
            }
            self.read(None);
            let slot = self
                .slot(q)
                .unwrap_or_else(|| panic!("{key}: the quest left the log unfinished"));
            let d = qdef(q);
            let stage = &d.stages[usize::from(slot.stage)];
            self.now = format!("{key}, stage `{}`", stage.key);
            // Skip `KillPlayer` in `mode: Any` stages so a solo hero takes the PvE path.
            let Some((n, obj)) = stage.objectives.iter().enumerate().find(|(n, o)| {
                slot.done & (1 << n) == 0 && !matches!(o.kind, Objective::KillPlayer { .. })
            }) else {
                self.step(5);
                continue;
            };
            let turn = turns.entry((slot.stage, n)).or_insert(0);
            let t = *turn;
            *turn += 1;
            assert!(
                t < 80,
                "{}: objective {n} is stuck at {:?}",
                self.now,
                slot.counters
            );
            self.work(obj, t);
            self.step(2);
        }
        panic!("{key} did not finish");
    }
}

fn run_part4(start_level: u8) {
    let cid = ClassId(db().classes.find("warden").unwrap() as u16);
    let mut uid = 1;
    let mut sheet = CharacterSheet::new_starter(db(), cid, &mut Pcg32::new(5, 1), &mut uid);
    sheet.level = start_level;
    let free = stat_points_earned(sheet.level).saturating_sub(sheet.attributes.spent() as u16);
    sheet.attributes.vigor += free / 2;
    sheet.attributes.might += free - free / 2;
    sheet.stat_points = 0;

    let mut log = QuestLog::default();
    log.flags.set(db().flags.find("first_term_done").unwrap());
    log.flags.set(db().flags.find("saw_aldos_road").unwrap());
    log.done.set(quest_id("m3_10_aldos_road").index());
    for q in [
        "m4_01_field_trial",
        "m4_02_sallow_ferry",
        "m4_03_grandmother_blot",
        "m4_04_the_withy_fens",
        "m4_05_ghost_roads",
    ] {
        log.done.set(quest_id(q).index());
    }

    // The Tidestones: Brinewick and Linnet's tide-pool
    let mut p = Play::in_zone("tidestones", -1120.0, -1056.0, &sheet, &log);
    p.play("m4_06_brinewick");
    assert!(p.flag("read_brinewick_walls"));
    p.play("m4_07_linnets_lines");
    assert!(p.flag("knows_isel"));
    assert!(p.flag("linnet_trust_2"));

    // Hearthmere: the Studio brief, then Market Row
    let sheet = p.sheet();
    let log = *p.log();
    let mut p = Play::in_zone("hearthmere", 0.0, 4.0, &sheet, &log);
    p.play_to("m4_08_hold_a_stone", Some("hold"));
    p.play("m4_09_tamsins_lessons");

    // The Tidestones: the stone, then Sir Brannoc
    let sheet = p.sheet();
    let log = *p.log();
    let mut p = Play::in_zone("tidestones", -1120.0, -1056.0, &sheet, &log);
    p.play("m4_08_hold_a_stone");
    p.play("m4_10_sir_brannoc");
    assert!(p.flag("brannoc_asked"));

    // Hearthmere: the story leads on to Odette's capstone
    let sheet = p.sheet();
    let log = *p.log();
    let mut p = Play::in_zone("hearthmere", 0.0, 4.0, &sheet, &log);
    p.now = "m4_11_odette_on_the_step".into();
    let capstone = quest_id("m4_11_odette_on_the_step");
    p.raise_level(24);
    let odette = NpcId(db().npcs.find("odette").unwrap() as u16);
    p.talk(odette);
    p.op(QuestOp::Accept { quest: capstone });
    assert!(p.slot(capstone).is_some(), "Odette does not hand it over");
}

#[test]
fn act2_part4_chain_plays_in_order() {
    run_part4(21);
}

#[test]
fn act2_part4_works_for_level_60_character() {
    run_part4(60);
}
