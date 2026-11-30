//! The treasure creature (`docs/specs/mmo.md` §13.2, issue #191): a `flee` monster that never
//! attacks, runs from the nearest avatar, vanishes after its `life`, drips personal loot as it
//! is hit and pays a big personal roll on the kill. Reads `content/gen/content.bin`.

use std::sync::OnceLock;

use rb_sim_content::common::{Element, MonsterRank};
use rb_sim_content::ids::{ClassId, MonsterId, ZoneId};
use rb_sim_content::items::{SpecialKind, SpillDef};
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;

use crate::rpg::build::CharacterSheet;
use crate::zone::state::{AiState, NONE};
use crate::zone::systems::combat;
use crate::zone::systems::loot::DropPayload;
use crate::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use crate::zone::world::{ZoneConfig, ZoneEventKind, ZoneWorld, event_flags};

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

/// Open ground in the wilds, away from the town's safe area.
const AT: (f32, f32) = (90.0, 90.0);

fn thief() -> MonsterId {
    db().spot_rules
        .treasure
        .expect("content names a treasure creature")
}

fn spill() -> SpillDef {
    db().monsters.get(thief().index()).unwrap().spill.unwrap()
}

fn param(key: &str) -> f32 {
    let def = db().monsters.get(thief().index()).unwrap();
    let id = rb_sim_content::ids::ParamId(db().params.find(key).unwrap() as u16);
    def.special.params.get(id).unwrap()
}

struct Field {
    w: ZoneWorld,
}

impl Field {
    fn new() -> Self {
        let cfg = ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(11)
        };
        let t = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0);
        let mut w = ZoneWorld::new(cfg, db(), t).unwrap();
        w.set_zone(ZoneId(db().zones.find("hearthmere").unwrap() as u16));
        Self { w }
    }

    fn join(&mut self, dx: f32, dz: f32) -> u16 {
        let class = ClassId(db().classes.find("warden").unwrap() as u16);
        let mut uid = 1;
        let mut s = CharacterSheet::new_starter(db(), class, &mut Pcg32::new(5, 1), &mut uid);
        s.level = 20;
        self.w.join_avatar(&s, AT.0 + dx, AT.1 + dz).unwrap()
    }

    fn thief(&mut self) -> usize {
        let r = self
            .w
            .spawn_monster(thief(), MonsterRank::Normal, 20, AT.0, AT.1)
            .unwrap();
        usize::from(r.slot)
    }

    fn tick_for(&mut self, seconds: f32) {
        for _ in 0..(seconds * f32::from(self.w.cfg.tick_hz)).round() as u32 {
            self.w.tick();
        }
    }

    fn dist(&self, m: usize, a: u16) -> f32 {
        let p = self.w.monsters.pos[m];
        let v = &self.w.avatars.mv[usize::from(a)];
        rb_sim_math::sqrt(rb_sim_math::len2(p.x - v.x, p.z - v.z))
    }

    fn gems(&self, a: u16) -> u32 {
        self.w.avatars.sheet[usize::from(a)]
            .inventory
            .gems
            .iter()
            .sum()
    }

    fn drops_of(&self, a: u16) -> usize {
        self.w.drops().iter().filter(|d| d.owner == a).count()
    }
}

#[test]
fn the_content_names_a_flee_monster_with_a_spill() {
    let def = db().monsters.get(thief().index()).unwrap();
    assert_eq!(def.special.kind, SpecialKind::Flee);
    assert!(def.spill.is_some());
    assert!(param("life") > 0.0);
    assert!(def.speed < crate::zone::systems::movement::AVATAR_SPEED);
}

#[test]
fn it_runs_from_the_nearest_avatar_and_never_attacks() {
    let mut f = Field::new();
    let a = f.join(4.0, 0.0);
    let m = f.thief();
    let start = f.dist(m, a);
    f.tick_for(2.0);
    assert_eq!(f.w.monsters.ai[m].state, AiState::Chase, "it took fright");
    assert_eq!(f.w.monsters.ai[m].target, NONE, "it targets no one");
    assert!(
        f.dist(m, a) > start + 3.0,
        "it ran away: {start} -> {}",
        f.dist(m, a)
    );
    // Stand next to it for a while: it never swings.
    for _ in 0..60 {
        let p = f.w.monsters.pos[m];
        f.w.avatars.mv[usize::from(a)].x = p.x + 0.8;
        f.w.avatars.mv[usize::from(a)].z = p.z;
        f.w.tick();
        let hit = f.w.events().iter().any(|e| {
            matches!(e.kind, ZoneEventKind::Damage | ZoneEventKind::Miss)
                && e.flags & event_flags::FROM_MONSTER != 0
        });
        assert!(!hit, "a treasure creature never attacks");
        assert!(!f.w.monsters.ai[m].action);
    }
}

#[test]
fn it_waits_unnoticed_and_vanishes_after_its_life() {
    let mut f = Field::new();
    let a = f.join(60.0, 0.0);
    let m = f.thief();
    let generation = f.w.monsters.generation[m];
    // Nobody near: it idles and its clock does not run.
    f.tick_for(param("life") + 2.0);
    assert!(f.w.monsters.used[m]);
    assert_eq!(f.w.monsters.ai[m].state, AiState::Idle);
    assert_eq!(f.w.monsters.ai[m].flee_t, 0.0);
    // Someone walks up: the clock starts and it is gone after `life`, with no kill and no loot.
    let p = f.w.monsters.pos[m];
    f.w.avatars.mv[usize::from(a)].x = p.x + 5.0;
    f.w.avatars.mv[usize::from(a)].z = p.z;
    f.tick_for(param("life") - 1.0);
    assert!(f.w.monsters.used[m], "still running before its life is up");
    f.tick_for(1.5);
    assert!(
        !f.w.monsters.used[m] || f.w.monsters.generation[m] != generation,
        "vanished"
    );
    assert_eq!(f.drops_of(a), 0);
    assert_eq!(f.gems(a), 0);
}

#[test]
fn hits_drip_personal_loot_up_to_the_cap() {
    let mut f = Field::new();
    let a = f.join(3.0, 0.0);
    let b = f.join(-3.0, 0.0);
    let m = f.thief();
    let cap = usize::from(spill().drips);
    for _ in 0..400 {
        f.w.monsters.life[m].hp = f.w.monsters.life[m].max_hp;
        combat::damage_monster(&mut f.w, m, 1, Some(a), Element::Physical, 0);
    }
    assert_eq!(f.drops_of(a), cap, "drips stop at the cap");
    assert_eq!(f.drops_of(b), 0, "drips are the hitter's own");
    assert_eq!(usize::from(f.w.monsters.ai[m].drips), cap);
    assert!(f.w.drops().iter().all(|d| matches!(
        d.payload,
        DropPayload::Gold(n) if n > 0
    ) || matches!(d.payload, DropPayload::Material { count, .. } if count > 0)));
    assert!(
        f.w.drops()
            .iter()
            .any(|d| matches!(d.payload, DropPayload::Gold(_)))
    );
}

#[test]
fn the_kill_pays_chests_and_gems_to_each_avatar_that_earns_it() {
    let mut f = Field::new();
    let a = f.join(3.0, 0.0);
    let b = f.join(-3.0, 0.0);
    let c = f.join(0.0, 6.0);
    let m = f.thief();
    // B lands one hit (it may drip); A takes the kill. Count only what the kill adds.
    combat::damage_monster(&mut f.w, m, 1, Some(b), Element::Physical, 0);
    let before = (f.drops_of(a), f.drops_of(b));
    combat::damage_monster(&mut f.w, m, 1_000_000, Some(a), Element::Physical, 0);
    assert!(f.w.monsters.life[m].dead);
    let sp = spill();
    for (who, was) in [(a, before.0), (b, before.1)] {
        let gems = f.gems(who);
        assert!(
            (u32::from(sp.gems[0])..=u32::from(sp.gems[1])).contains(&gems),
            "gems {gems}"
        );
        // The normal roll plus `chests` chest rolls: at least one gold drop each.
        assert!(
            f.drops_of(who) >= was + 1 + usize::from(sp.chests),
            "drops {}",
            f.drops_of(who) - was
        );
    }
    assert_eq!(f.gems(c), 0, "no hit, no share");
    assert_eq!(f.drops_of(c), 0);
}
