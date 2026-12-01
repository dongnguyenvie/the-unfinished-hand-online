//! The story content (MMO P16, `docs/story/`) played through the sim: the tutorial chain and
//! chapter 1 to the end, on the real Hearthmere terrain and the content as written.
//!
//! The driver takes every quest the way a player does (the giver NPC's dialogue, its area or
//! its auto condition) and reads each objective from the content to do it with zone commands.
//! The avatar walks a path over the terrain, so every place the story sends a player must be
//! reachable on foot. It does not grind: before a quest it is raised to the level the quest asks
//! for, and monsters the zone's own spots would supply are spawned beside the objective (the
//! test checks that a spot of the zone does hold them).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

use std::collections::{BTreeMap, VecDeque};
use std::sync::OnceLock;

use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::{AreaId, ClassId, MaterialId, MonsterId, NpcId, QuestId, ZoneId};
use rb_sim_content::quests::{
    Action, Condition, Giver, ItemRef, KillTarget, Objective, ObjectiveDef, QuestDef,
};
use rb_sim_content::world::AreaShape;
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::{len2, sqrt};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::stats::stat_points_earned;
use rb_sim_world::zone::systems::loot::DropPayload;
use rb_sim_world::zone::systems::quests::{QuestLog, QuestOp, QuestSlot};
use rb_sim_world::zone::systems::skills::{CastRequest, Tonic};
use rb_sim_world::zone::systems::stakes;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{
    InputFrame, MonsterRef, NONE, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneWorld,
};

/// Hearthmere's part of the terrain the test walks: `[MIN, MIN + SIZE)` on both axes.
const MIN: i32 = -384;
const SIZE: i32 = 768;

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

/// The level a condition asks for (`level_ge` at the top or inside `all`).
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
    /// What the driver is doing, for failure messages.
    now: String,
    /// The choice to take at a `by_choice` dialogue.
    pick: u8,
}

impl Play {
    fn new(class: &str) -> Self {
        let zone = ZoneId(db().zones.find("hearthmere").unwrap() as u16);
        let terrain = ZoneTerrain::generate_overworld_rect(
            DEFAULT_WORLD_SEED,
            0,
            0,
            MIN,
            MIN,
            SIZE as u32,
            SIZE as u32,
        );
        let cfg = ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(11)
        };
        let mut w = ZoneWorld::new(cfg, db(), terrain).unwrap();
        w.set_zone(zone);
        // World hour 18: the night watch of chapter 1 is open. A world day is 2 h (M15), so
        // every UTC midnight starts one.
        let t = 20_000 * 86_400_000 + 18 * (stakes::DAY_SECONDS * 1000 / 24);
        assert_eq!(stakes::world_hour(t) as u8, 18);
        w.set_clock(t);
        let cid = ClassId(db().classes.find(class).unwrap() as u16);
        let mut uid = 1;
        let sheet = CharacterSheet::new_starter(db(), cid, &mut Pcg32::new(5, 1), &mut uid);
        let a = w.join_avatar(&sheet, 0.0, 4.0).unwrap();
        let mut p = Self {
            w,
            t,
            a,
            now: String::new(),
            pick: 0,
        };
        p.step(20);
        p
    }

    fn i(&self) -> usize {
        usize::from(self.a)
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
        if self.w.avatars().life[self.i()].dead {
            let m = self.w.monsters();
            let near: Vec<(&str, u8, f32)> = (0..m.used.len())
                .filter(|&s| m.used[s] && m.life[s].hp > 0.0)
                .map(|s| {
                    let (x, z) = self.pos();
                    let def = db().monsters.get(m.info[s].def.index()).unwrap();
                    let d = sqrt(len2(m.pos[s].x - x, m.pos[s].z - z));
                    (def.key.as_str(), m.info[s].level, d)
                })
                .collect();
            panic!(
                "{}: the avatar died at {:?}; monsters {near:?}",
                self.now,
                self.pos()
            );
        }
    }

    fn op(&mut self, op: QuestOp) {
        self.cmd(ZoneCommandKind::Quest(op));
    }

    fn log(&self) -> &QuestLog {
        self.w.quests(self.a).unwrap()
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

    /// Raises the avatar to `level` if it is below it, and spends its free stat points the
    /// plain way (half on vigor, half on the class's own attribute).
    fn raise_level(&mut self, level: u8) {
        let mut sheet = self.w.avatars().sheet[self.i()];
        sheet.level = sheet.level.max(level);
        let free = stat_points_earned(sheet.level).saturating_sub(sheet.attributes.spent() as u16);
        let own = free - free / 2;
        sheet.attributes.vigor += free / 2;
        match db()
            .classes
            .get(sheet.class_id.index())
            .unwrap()
            .key
            .as_str()
        {
            "warden" => sheet.attributes.might += own,
            "emberwright" => sheet.attributes.mind += own,
            _ => sheet.attributes.grace += own,
        }
        sheet.stat_points = 0;
        self.w.set_sheet(self.a, &sheet);
        self.step(1);
    }

    fn area_centre(&self, a: AreaId) -> (f32, f32, f32) {
        let def = db().areas.get(a.index()).unwrap();
        match def.shape {
            AreaShape::Circle { x, z, r } => (x, z, r),
            _ => panic!("{}: area {} is not a circle", self.now, def.key),
        }
    }

    // -----------------------------------------------------------------------------------------
    // Walking

    /// A walkable path from the avatar to within `near` of `(tx, tz)`, over 1-unit cells.
    fn path(&self, tx: f32, tz: f32, near: f32) -> Vec<(f32, f32)> {
        let terrain = self.w.terrain();
        let centre = |c: i32| ((MIN + c % SIZE) as f32 + 0.5, (MIN + c / SIZE) as f32 + 0.5);
        let (sx, sz) = self.pos();
        let start = (sz.floor() as i32 - MIN) * SIZE + (sx.floor() as i32 - MIN);
        let mut from = vec![-1_i32; (SIZE * SIZE) as usize];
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
                let (cx, cz) = (c % SIZE + dx, c / SIZE + dz);
                if !(1..SIZE - 1).contains(&cx) || !(1..SIZE - 1).contains(&cz) {
                    continue;
                }
                let n = cz * SIZE + cx;
                let (nx, nz) = centre(n);
                if from[n as usize] < 0 && terrain.is_circle_walkable(nx, nz, 0.45) {
                    from[n as usize] = c;
                    open.push_back(n);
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
        let (x, z, r) = self.area_centre(a);
        self.walk(x, z, (r * 0.6).max(1.0));
    }

    // -----------------------------------------------------------------------------------------
    // People

    /// The slot of the NPC `n` this avatar can see.
    fn npc(&self, n: NpcId) -> Option<u16> {
        self.w
            .npcs()
            .list
            .iter()
            .position(|s| s.npc == Some(n) && (s.owner == NONE || s.owner == self.a))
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

    /// Reads the open dialogue to its end. With `offer`, takes the choice that offers that
    /// quest; otherwise the first choice allowed that offers nothing.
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
            let choosing = node
                .choices
                .iter()
                .any(|c| c.actions.iter().any(|a| matches!(a, Action::Choose { .. })));
            let hub = node
                .choices
                .iter()
                .enumerate()
                .any(|(c, _)| offers(&c, None));
            let choice = if let Some(c) = wanted {
                offered = true;
                c
            } else if choosing {
                allowed[usize::from(self.pick)]
            } else if hub {
                // A greeting with offers: say goodbye (the last line).
                *allowed.last().unwrap()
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

    // -----------------------------------------------------------------------------------------
    // Taking a quest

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
                    // The NPC opened on a story line first; ask again.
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

    // -----------------------------------------------------------------------------------------
    // Fighting and gathering

    fn matches(&self, slot: usize, what: &KillTarget) -> bool {
        let m = &self.w.monsters().info[slot];
        let def = db().monsters.get(m.def.index()).unwrap();
        match what {
            KillTarget::Monster(id) => *id == m.def,
            KillTarget::Tag(t) => def.tags.contains(t),
            other => panic!("{}: unexpected kill target {other:?}", self.now),
        }
    }

    /// The nearest live monster this avatar may fight that `pred` accepts.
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

    /// Waits out of the fight for hp to come back, as a player would between packs.
    fn rest(&mut self) {
        for _ in 0..900 {
            let l = self.w.avatars().life[self.i()];
            let (px, pz) = self.pos();
            let near = |s: usize| {
                let p = self.w.monsters().pos[s];
                len2(p.x - px, p.z - pz) < 144.0
            };
            // Never with something at one's heels.
            if l.hp >= l.max_hp * 0.9 || self.find(near).is_some() {
                return;
            }
            self.cmd(ZoneCommandKind::Stop);
        }
    }

    fn inside(&self, a: AreaId) -> bool {
        let (x, z, r) = self.area_centre(a);
        let (px, pz) = self.pos();
        len2(x - px, z - pz) <= r * r
    }

    fn fight(&mut self, r: MonsterRef) {
        for tick in 0..2400_u32 {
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
            if l.hp < l.max_hp * 0.5 {
                self.cmd(ZoneCommandKind::Tonic(Tonic::Healing));
            }
            if tick % 10 == 5 {
                self.cast((tick / 10 % 2) as u8, Some(r));
            } else {
                self.cmd(ZoneCommandKind::Target {
                    target: Some(r),
                    pursue: true,
                });
            }
        }
        panic!("{}: the monster did not die", self.now);
    }

    fn cast(&mut self, slot: u8, target: Option<MonsterRef>) {
        let point = target.map(|r| {
            let p = self.w.monsters().pos[usize::from(r.slot)];
            (p.x, p.z)
        });
        self.cmd(ZoneCommandKind::Cast(CastRequest {
            slot,
            target,
            point,
        }));
    }

    /// A monster the zone's spots hold, beside the avatar.
    fn supply(&mut self, id: MonsterId) -> MonsterRef {
        let zone = db().zones.find("hearthmere").unwrap();
        let def = db().monsters.get(id.index()).unwrap();
        assert!(
            db().spots
                .rows()
                .iter()
                .any(|s| s.zone.index() == zone && s.pack.iter().any(|p| p.monster == id)),
            "{}: nothing in Hearthmere supplies `{}`",
            self.now,
            def.key
        );
        let level = self.w.avatars().sheet[self.i()].level.min(4);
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

    fn pick_up(&mut self) {
        loop {
            let a = self.a;
            let next = self
                .w
                .drops()
                .iter()
                .find(|d| {
                    (d.owner == NONE || d.owner == a)
                        && matches!(d.payload, DropPayload::Material { .. })
                })
                .map(|d| (d.id, d.x, d.z));
            let Some((id, x, z)) = next else {
                return;
            };
            // A drop can lie against a wall or a bench: close enough is enough.
            self.walk(x, z, 2.0);
            // The path goes by tile centres and may stop just out of an item's reach (2.0): then
            // lean toward it, as a player would. There may be no free ground any nearer.
            for _ in 0..40 {
                let (px, pz) = self.pos();
                if len2(px - x, pz - z) < 1.8 * 1.8 {
                    break;
                }
                self.head_for(x, z);
            }
            self.cmd(ZoneCommandKind::Stop);
            for _ in 0..100 {
                if !self.w.drops().iter().any(|d| d.id == id) {
                    break;
                }
                self.cmd(ZoneCommandKind::PickUp { drop: id });
            }
            assert!(
                !self.w.drops().iter().any(|d| d.id == id),
                "{}: a drop could not be taken",
                self.now
            );
        }
    }

    fn materials(&self, m: MaterialId) -> u32 {
        self.w.avatars().sheet[self.i()].inventory.materials[m.index()]
    }

    /// Hunts one monster that drops `material`.
    fn gather(&mut self, material: MaterialId) {
        self.rest();
        let droppers: Vec<MonsterId> = (0..db().monsters.len())
            .filter(|&m| {
                let d = db().monsters.get(m).unwrap();
                d.mats.iter().any(|x| x.material == material)
            })
            .map(|m| MonsterId(m as u16))
            .collect();
        let key = &db().materials.get(material.index()).unwrap().key;
        assert!(
            !droppers.is_empty(),
            "{}: no monster drops `{key}`",
            self.now
        );
        let zone = db().zones.find("hearthmere").unwrap();
        let local = droppers
            .iter()
            .copied()
            .find(|id| {
                db().spots
                    .rows()
                    .iter()
                    .any(|s| s.zone.index() == zone && s.pack.iter().any(|p| p.monster == *id))
            })
            .unwrap_or(droppers[0]);
        let r = match self.find(|s| droppers.contains(&self.w.monsters().info[s].def)) {
            Some(r) => r,
            None => self.supply(local),
        };
        self.fight(r);
        self.step(10);
        self.pick_up();
    }

    // -----------------------------------------------------------------------------------------
    // Objectives

    /// One move towards objective `obj` of quest `q`.
    fn work(&mut self, q: QuestId, obj: &'static ObjectiveDef, turn: u32) {
        if let Some(a) = obj.area
            && !matches!(obj.kind, Objective::Escort { .. } | Objective::Reach)
            && turn == 0
        {
            self.walk_into(a);
        }
        match &obj.kind {
            Objective::Talk(n) => self.talk(*n),
            Objective::Deliver { item, npc } => {
                if let ItemRef::Material(m) = item {
                    while self.materials(*m) < u32::from(obj.count) {
                        self.gather(*m);
                    }
                }
                self.talk(*npc);
            }
            Objective::Reach => {
                let a = obj.area.unwrap();
                if turn > 0 {
                    // Already standing in it: step out, so that entering counts.
                    let (x, z, r) = self.area_centre(a);
                    self.walk(x, z + r + 3.0, 1.0);
                }
                self.walk_into(a);
            }
            Objective::Interact { object, .. } => {
                if let Some(a) = obj.area {
                    self.walk_into(a);
                }
                self.op(QuestOp::Use {
                    object: *object,
                    element: 0xFF,
                });
            }
            Objective::Kill(what) => {
                self.rest();
                // A kill counts inside the objective's area.
                if let Some(a) = obj.area
                    && !self.inside(a)
                {
                    self.walk_into(a);
                }
                let r = match self.find(|s| self.matches(s, what)) {
                    Some(r) => r,
                    None => {
                        let id = match what {
                            KillTarget::Monster(id) => *id,
                            _ => MonsterId(db().monsters.find("inkblot").unwrap() as u16),
                        };
                        self.supply(id)
                    }
                };
                self.fight(r);
                self.step(10);
                self.pick_up();
            }
            Objective::UseSkill { .. } => {
                let sproutling = MonsterId(db().monsters.find("sproutling").unwrap() as u16);
                let r = match self.find(|_| true) {
                    Some(r) => r,
                    None => self.supply(sproutling),
                };
                self.cmd(ZoneCommandKind::Target {
                    target: Some(r),
                    pursue: true,
                });
                self.step(15);
                // The basic skill builds the resource the core skill spends.
                self.cast(0, self.w.monster_ref(r.slot));
                self.step(15);
                self.cast(1, self.w.monster_ref(r.slot));
            }
            Objective::Collect { item, .. } => {
                let ItemRef::Material(m) = item else {
                    panic!("{}: collect of a non-material", self.now);
                };
                self.gather(*m);
            }
            Objective::Escort { npc, .. } => self.escort(q, *npc),
            Objective::Puzzle(p) => self.solve(q, p.index()),
            Objective::Defend { .. } => match self.find(|_| true) {
                Some(r) => self.fight(r),
                None => self.step(20),
            },
            Objective::Survive => self.step(20),
            Objective::QuestsDone { .. } => panic!("{}: not part of chapter 1", self.now),
            other => panic!("{}: unexpected objective {other:?}", self.now),
        }
    }

    /// Follows the escorted NPC along its path and clears its ambushes.
    fn escort(&mut self, q: QuestId, npc: NpcId) {
        let stage = self.slot(q).unwrap().stage;
        for _ in 0..4000 {
            if self.slot(q).is_none_or(|s| s.stage != stage) {
                self.cmd(ZoneCommandKind::Stop);
                return;
            }
            let Some(slot) = self.npc(npc) else {
                panic!("{}: the escorted NPC is gone (the escort failed)", self.now);
            };
            let n = self.w.npcs().list[usize::from(slot)];
            let ambush = self.find(|s| {
                let p = self.w.monsters().pos[s];
                len2(p.x - n.x, p.z - n.z) < 144.0
            });
            if let Some(r) = ambush {
                self.fight(r);
                continue;
            }
            let (px, pz) = self.pos();
            if len2(n.x - px, n.z - pz) > 9.0 {
                self.walk(n.x, n.z, 2.0);
            } else {
                self.cmd(ZoneCommandKind::Stop);
            }
        }
        panic!("{}: the escort did not arrive", self.now);
    }

    /// Solves an order puzzle by trying every element over and over: a wrong one does not
    /// reset it, so each round gets at least one step further.
    fn solve(&mut self, q: QuestId, puzzle: usize) {
        let p = db().puzzles.get(puzzle).unwrap();
        assert!(!p.reset_on_fail, "{}: trying would reset it", self.now);
        let (cx, cz, _) = self.area_centre(p.area);
        let start = self.slot(q).unwrap().stage;
        for _ in 0..=p.elements.len() {
            for (i, el) in p.elements.iter().enumerate() {
                if self.slot(q).is_none_or(|s| s.stage != start) {
                    return;
                }
                self.walk(cx + el.at[0], cz + el.at[1], 0.8);
                self.op(QuestOp::Use {
                    object: el.object,
                    element: i as u8,
                });
                self.step(2);
            }
        }
        panic!("{}: the puzzle was not solved", self.now);
    }

    /// Takes quest `key` and plays it to the end.
    fn play(&mut self, key: &str) {
        let q = quest_id(key);
        self.now = key.into();
        assert!(!self.done(q), "{key} was done before it was played");
        self.rest();
        self.take(q);
        let mut turns: BTreeMap<(u8, usize), u32> = BTreeMap::new();
        for _ in 0..600 {
            if self.done(q) {
                return;
            }
            // Dialogue a stage opened by itself (`start_dialogue`).
            self.read(None);
            let slot = self.slot(q).unwrap_or_else(|| {
                panic!("{key}: the quest left the log unfinished");
            });
            let d = qdef(q);
            let stage = &d.stages[usize::from(slot.stage)];
            self.now = format!("{key}, stage `{}`", stage.key);
            let Some((n, obj)) = stage
                .objectives
                .iter()
                .enumerate()
                .find(|(n, _)| slot.done & (1 << n) == 0)
            else {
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
            self.work(q, obj, t);
            self.step(2);
        }
        panic!("{key} did not finish");
    }
}

/// The tutorial chain and chapter 1, in the order a player meets it. A class without a
/// first-line lesson (`m1_04_first_line_<class>`) goes from Pell's page to the board.
fn chapter_one(class: &str) -> Vec<String> {
    let first_line = format!("m1_04_first_line_{class}");
    let first_line = db().quests.find(&first_line).map(|_| first_line.as_str());
    ["m1_01_wet_ink", "m1_02_swept_step", "m1_03_pells_page"]
        .into_iter()
        .chain(first_line)
        .chain([
            "m1_05_the_board",
            "m1_06_odettes_tonics",
            "m1_07_linnets_critique",
            "m1_08_the_stone",
            "m1_09_lines_in_the_plaza",
            "m1_10_the_cellar",
            "m2_01_blots",
            "m2_02_the_herald",
            "m2_03_through_the_keyhole",
            "m2_04_what_the_inkbound_are",
            "m2_05_heat_writing",
            "m2_06_gall_night_watch",
            "m2_06_plumb_tracing",
            "m2_06_whiting_bench",
            "m2_07_into_the_cellar",
            "m2_08_heart_of_the_cellar",
            "m2_09_the_mending",
            "m2_10_ask_your_master",
        ])
        .map(String::from)
        .collect()
}

fn play_chapter_one(class: &str, pick: u8, studio: &str) {
    let mut p = Play::new(class);
    p.pick = pick;
    for key in chapter_one(class) {
        p.play(&key);
    }
    assert!(p.flag("first_term_done"), "chapter 1 is not finished");
    assert!(p.flag(studio), "the Mending did not set `{studio}`");
    assert!(p.flag("read_the_hand_scraped_us"));
    p.play("m3_01_field_term");
    assert!(p.flag("paired_linnet"));
}

#[test]
fn a_warden_plays_the_tutorial_and_chapter_one_to_the_end() {
    play_chapter_one("warden", 0, "studio_sepia");
}

#[test]
fn an_emberwright_plays_chapter_one_and_mends_beside() {
    play_chapter_one("emberwright", 1, "studio_graphite");
}

#[test]
fn a_strider_plays_chapter_one_and_wipes() {
    play_chapter_one("strider", 2, "studio_chalk");
}

#[test]
fn classes_without_a_first_line_reach_the_board() {
    for class in ["cyborg", "glossator", "tamer"] {
        let mut p = Play::new(class);
        for key in chapter_one(class)
            .iter()
            .take_while(|k| *k != "m1_06_odettes_tonics")
        {
            p.play(key);
        }
        assert!(
            p.done(quest_id("m1_05_the_board")),
            "{class} did not reach the board"
        );
    }
}

#[test]
fn hearthmere_side_quests_can_be_finished() {
    let mut p = Play::new("warden");
    p.raise_level(10);
    for key in ["hearthmere_marls_cellar", "hearthmere_the_millrace"] {
        p.play(key);
    }
}

#[test]
fn corvin_walks_with_you_can_be_taken_and_finished_after_the_herald_quests() {
    let mut p = Play::new("warden");
    for key in chapter_one("warden")
        .iter()
        .take_while(|k| *k != "m2_05_heat_writing")
    {
        p.play(key);
    }
    p.raise_level(8);
    // The hero stands on the Swept Step after m2_04; the quest is offered on entering it.
    p.walk_into(
        db().areas
            .find("commons")
            .map(|i| AreaId(i as u16))
            .unwrap(),
    );
    p.play("corvin_walks_with_you");
    assert!(p.flag("companion_corvin"), "Corvin did not join");
}

#[test]
fn story_areas_lie_on_open_ground_in_their_zones() {
    let story = db().areas.rows().iter().filter_map(|a| match a.shape {
        AreaShape::Circle { x, z, r } => Some((a, x, z, r)),
        _ => None,
    });
    let mut checked = 0;
    for (a, x, z, r) in story {
        let zone = db().zones.get(a.zone.index()).unwrap();
        let Some([zx, zz]) = zone.at else {
            continue;
        };
        let (cx, cz) = (f32::from(zx) * 1024.0, f32::from(zz) * 1024.0);
        assert!(
            (x - cx).abs() + r <= 512.0 && (z - cz).abs() + r <= 512.0,
            "area {} leaves {}'s square",
            a.key,
            zone.key
        );
        if a.key.ends_with("_walk_cairn") || zone.key == "hearthmere" {
            let t = ZoneTerrain::generate_overworld_rect(
                DEFAULT_WORLD_SEED,
                i32::from(zx),
                i32::from(zz),
                x.floor() as i32 - 16,
                z.floor() as i32 - 16,
                32,
                32,
            );
            let reach = r.min(4.0) as i32;
            assert!(
                (-reach..=reach).any(|i| (-reach..=reach).any(|j| t.is_circle_walkable(
                    x + i as f32,
                    z + j as f32,
                    0.45
                ))),
                "area {} has no ground to stand on",
                a.key
            );
            checked += 1;
        }
    }
    assert!(checked > 60, "only {checked} areas checked");
}

/// An area-given quest that opens while the hero already stands in its area (here the level the
/// Herald asks for, reached at the South Road) is given there, with its NPC, without walking out
/// and back in.
#[test]
fn an_area_quest_opening_inside_its_area_is_given_there() {
    let mut p = Play::new("warden");
    for key in chapter_one("warden") {
        if key == "m2_02_the_herald" {
            break;
        }
        p.play(&key);
    }
    let q = quest_id("m2_02_the_herald");
    let corvin = NpcId(db().npcs.find("corvin").unwrap() as u16);
    let mut sheet = p.w.avatars().sheet[p.i()];
    sheet.level = 5;
    p.w.set_sheet(p.a, &sheet);
    p.now = "the South Road at level 5".into();
    p.walk_into(AreaId(db().areas.find("south_road").unwrap() as u16));
    p.step(30);
    assert!(p.slot(q).is_none(), "the Herald was given below its level");
    assert!(p.npc(corvin).is_none(), "Corvin stands before the quest");
    p.raise_level(6);
    p.step(30);
    assert!(
        p.slot(q).is_some(),
        "the Herald was not given inside the South Road"
    );
    assert!(
        p.npc(corvin).is_some(),
        "Corvin did not appear on the South Road"
    );
}
