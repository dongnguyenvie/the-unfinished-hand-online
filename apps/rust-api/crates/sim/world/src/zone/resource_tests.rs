//! Class resource rules and spend parameters (issue #205, `docs/content/classes.md` §2.1), on
//! the shipped content: one test per rule (`regen`, `unhurt`, `hurt_loss`, `on_hurt`, `decay`,
//! `on_pet_hit`, `on_spend`, `overflow`, `throttle`) and per spend parameter (`fill`, `vent`,
//! `consume`, `perUnit`, `minUnit`).

use std::sync::OnceLock;

use rb_sim_content::common::Element;
use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::{ClassId, MonsterId, SkillId, StatusId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;

use crate::rpg::build::CharacterSheet;
use crate::rpg::tree::{BAR_SIZE, TreeAllocation, build_tree};
use crate::zone::state::NONE;
use crate::zone::systems::skills::CastRequest;
use crate::zone::systems::{combat, resource, spawner, specials};
use crate::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use crate::zone::world::{
    ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind, ZoneWorld, event_flags,
};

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

fn terrain() -> &'static ZoneTerrain {
    static T: OnceLock<ZoneTerrain> = OnceLock::new();
    T.get_or_init(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0))
}

/// Open ground in the wilds, away from the town's safe area.
const AT: (f32, f32) = (90.0, 90.0);

fn skill_id(key: &str) -> SkillId {
    SkillId(db().skills.find(key).unwrap() as u16)
}

fn status_id(key: &str) -> StatusId {
    StatusId(db().statuses.find(key).unwrap() as u16)
}

/// A level 50 hero of `class` with every class skill at rank 1 and `skill` in bar slot 1.
struct Hero {
    w: ZoneWorld,
    slot: u16,
}

impl Hero {
    fn new(class: &str, skill: &str) -> Self {
        let cfg = ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(11)
        };
        let mut w = ZoneWorld::new(cfg, db(), terrain().clone()).unwrap();
        let class = ClassId(db().classes.find(class).unwrap() as u16);
        let mut uid = 1;
        let mut s = CharacterSheet::new_starter(db(), class, &mut Pcg32::new(5, 1), &mut uid);
        s.inventory = crate::rpg::inventory::Inventory::new();
        s.level = 50;
        s.tree = TreeAllocation::new();
        let tree = build_tree(db(), class);
        for d in db().skills.rows().iter().filter(|d| d.class == class) {
            assert!(s.tree.set_by_key(db(), &tree, &d.key, 1), "{}", d.key);
        }
        let basic = db().classes.get(class.index()).unwrap().start[0];
        s.bar = [None; BAR_SIZE];
        s.bar[0] = Some(basic);
        s.bar[1] = Some(skill_id(skill));
        let slot = w.join_avatar(&s, AT.0, AT.1).unwrap();
        Self { w, slot }
    }

    fn res(&self) -> f32 {
        self.w.avatars.life[usize::from(self.slot)].resource
    }

    fn set(&mut self, resource: f32) {
        self.w.avatars.life[usize::from(self.slot)].resource = resource;
    }

    fn max(&self) -> f32 {
        self.w.avatars.build[usize::from(self.slot)]
            .derived
            .max_resource as f32
    }

    /// Runs `n` ticks with life topped up.
    fn tick(&mut self, n: u32) {
        for _ in 0..n {
            let l = &mut self.w.avatars.life[usize::from(self.slot)];
            l.hp = l.max_hp;
            self.w.tick();
        }
    }

    /// Casts bar slot 1 ahead of the hero; true when the cast happened.
    fn cast(&mut self) -> bool {
        self.w.apply(&[ZoneCommand {
            avatar: self.slot,
            kind: ZoneCommandKind::Cast(CastRequest {
                slot: 1,
                target: None,
                point: Some((AT.0 + 4.0, AT.1)),
            }),
        }]);
        self.w.tick();
        self.w
            .events()
            .iter()
            .any(|e| e.kind == ZoneEventKind::SkillCast && e.actor == self.slot)
    }

    /// Pays for `skill` as a cast would; the `more` it returns.
    fn pay(&mut self, skill: &str) -> f32 {
        let params = self.w.avatars.build[usize::from(self.slot)]
            .skill(skill_id(skill))
            .unwrap()
            .params;
        let k = self.w.skills.keys;
        resource::pay(&mut self.w, usize::from(self.slot), &params, &k).0
    }

    fn affordable(&self, skill: &str) -> bool {
        let params = self.w.avatars.build[usize::from(self.slot)]
            .skill(skill_id(skill))
            .unwrap()
            .params;
        resource::affordable(
            &self.w,
            usize::from(self.slot),
            &params,
            &self.w.skills.keys,
        )
    }

    fn hit(&mut self, amount: u32, dot: bool) {
        let flags = if dot { event_flags::DOT } else { 0 };
        combat::damage_avatar(
            &mut self.w,
            usize::from(self.slot),
            amount,
            NONE,
            Element::Physical,
            flags,
        );
    }

    fn has(&self, status: &str) -> bool {
        self.w.avatars.statuses[usize::from(self.slot)].has(status_id(status))
    }
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.05
}

// ---------------------------------------------------------------------------------------------
// Rules

#[test]
fn regen_refills_a_pool() {
    let mut h = Hero::new("strider", "arrowfan");
    h.set(0.0);
    h.tick(20);
    assert!(h.res() > 5.0, "{}", h.res());
}

#[test]
fn unhurt_multiplies_regen_after_quiet() {
    let rate = |quiet: f32| {
        let mut h = Hero::new("strider", "arrowfan");
        h.set(0.0);
        let l = &mut h.w.avatars.life[usize::from(h.slot)];
        l.calm = 0.0;
        l.hurt_t = quiet;
        h.tick(10);
        h.res()
    };
    let (hurt, unhurt) = (rate(0.0), rate(5.0));
    assert!(close(unhurt, hurt * 2.0), "{hurt} → {unhurt}");
}

#[test]
fn hurt_loss_takes_resource_per_hit_not_per_tick_of_damage_over_time() {
    let mut h = Hero::new("strider", "arrowfan");
    h.set(50.0);
    h.hit(10, false);
    assert!(close(h.res(), 40.0), "{}", h.res());
    h.hit(10, true);
    assert!(close(h.res(), 40.0), "a DoT costs nothing: {}", h.res());
    assert_eq!(h.w.avatars.life[usize::from(h.slot)].hurt_t, 0.0);
}

#[test]
fn on_hurt_builds_rage_from_life_lost() {
    let mut h = Hero::new("warden", "cleave");
    h.set(0.0);
    let max_hp = h.w.avatars.life[usize::from(h.slot)].max_hp;
    h.hit((max_hp * 0.1).round() as u32, false);
    // 10 % of life × 1.2 per %.
    assert!((h.res() - 12.0).abs() < 0.5, "{}", h.res());
}

#[test]
fn decay_counts_from_calm_or_from_the_last_cast() {
    // Warden: out of combat (calm > 6 s) Resolve falls 4/s; in a fight it holds.
    let mut h = Hero::new("warden", "cleave");
    h.set(50.0);
    h.w.avatars.life[usize::from(h.slot)].calm = 0.0;
    h.tick(20);
    assert!(close(h.res(), 50.0), "{}", h.res());
    h.w.avatars.life[usize::from(h.slot)].calm = 10.0;
    h.tick(20);
    let want = 50.0 - 4.0 * 20.0 * h.w.dt();
    assert!(close(h.res(), want), "{} vs {want}", h.res());

    // Glossator: Wet Ink dries 10/s 2.5 s after the last cast, hurt or not.
    let mut h = Hero::new("glossator", "strikethrough");
    h.set(50.0);
    h.w.avatars.life[usize::from(h.slot)].cast_t = 0.0;
    h.tick(20);
    assert!(close(h.res(), 50.0), "{}", h.res());
    // 3.5 s after the cast: one second of drying.
    h.tick(50);
    assert!(close(h.res(), 40.0), "{}", h.res());
}

#[test]
fn on_pet_hit_gives_rapport_once_per_icd() {
    let mut h = Hero::new("tamer", "sic");
    h.set(0.0);
    resource::pet_hit(&mut h.w, usize::from(h.slot), 0.0);
    resource::pet_hit(&mut h.w, usize::from(h.slot), 0.0);
    let gen_mul = h.w.avatars.build[usize::from(h.slot)].derived.gen_mul;
    assert!(
        close(h.res(), 2.0 * gen_mul),
        "the second hit is inside the icd: {}",
        h.res()
    );
    h.tick(5);
    let before = h.res();
    resource::pet_hit(&mut h.w, usize::from(h.slot), 0.0);
    assert!(
        close(h.res() - before, 2.0 * gen_mul),
        "{before} → {}",
        h.res()
    );
    // Not a Tamer: no rule, nothing gained.
    let mut h = Hero::new("glossator", "strikethrough");
    h.set(0.0);
    resource::pet_hit(&mut h.w, usize::from(h.slot), 0.0);
    assert_eq!(h.res(), 0.0);
}

#[test]
fn on_spend_turns_spent_resolve_into_barrier() {
    let mut h = Hero::new("warden", "cleave");
    h.set(80.0);
    let cost = h.w.avatars.build[usize::from(h.slot)]
        .skill(skill_id("cleave"))
        .unwrap()
        .params
        .get(h.w.skills.keys.cost)
        .unwrap();
    assert!(h.cast());
    let l = h.w.avatars.life[usize::from(h.slot)];
    let want = l.max_hp * 0.001 * cost * h.w.avatars.build[usize::from(h.slot)].derived.barrier_gen;
    assert!(
        l.barrier > 0.0 && (l.barrier - want).abs() < 1.0,
        "{} vs {want}",
        l.barrier
    );
}

#[test]
fn overflow_overheats_then_empties() {
    let mut h = Hero::new("emberwright", "emberbolt");
    h.set(h.max() - 5.0);
    assert!(h.cast(), "a fill skill casts at any Heat");
    assert!(close(h.res(), h.max()), "{}", h.res());
    assert!(h.has("overheat"));
    let over = h.w.avatars.life[usize::from(h.slot)].overflow;
    assert!(over > 3.5, "{over}");
    // Nothing is gained and nothing decays while it lasts.
    combat::gain(&mut h.w, usize::from(h.slot), -1.0, false);
    combat::gain(&mut h.w, usize::from(h.slot), 10.0, false);
    assert!(close(h.res(), h.max() - 1.0), "{}", h.res());
    // A cast while Overheated burns the caster (3 % of life).
    // Past Ember Bolt's cooldown, inside the 4 s.
    let wait = (3.2 / h.w.dt()).ceil() as u32;
    h.tick(wait);
    let l = h.w.avatars.life[usize::from(h.slot)];
    h.w.avatars.life[usize::from(h.slot)].hp = l.max_hp;
    let before = h.w.avatars.life[usize::from(h.slot)].hp;
    let ok = {
        h.w.apply(&[ZoneCommand {
            avatar: h.slot,
            kind: ZoneCommandKind::Cast(CastRequest {
                slot: 1,
                target: None,
                point: Some((AT.0 + 4.0, AT.1)),
            }),
        }]);
        h.w.tick();
        h.w.events()
            .iter()
            .any(|e| e.kind == ZoneEventKind::SkillCast)
    };
    assert!(ok);
    let burnt = before - h.w.avatars.life[usize::from(h.slot)].hp;
    assert!(burnt >= l.max_hp * 0.03 - 1.0, "burnt {burnt}");
    // Then the fill empties and the status is gone.
    h.tick((1.5 / h.w.dt()).ceil() as u32);
    assert_eq!(h.res(), 0.0);
    assert!(!h.has("overheat"));
    assert_eq!(h.w.avatars.life[usize::from(h.slot)].overflow, 0.0);
}

#[test]
fn a_vent_ends_the_overflow() {
    let mut h = Hero::new("emberwright", "icelance");
    h.set(h.max() - 1.0);
    combat::gain(&mut h.w, usize::from(h.slot), 5.0, false);
    assert!(h.has("overheat"));
    assert!(h.cast());
    assert!(!h.has("overheat"));
    assert_eq!(h.w.avatars.life[usize::from(h.slot)].overflow, 0.0);
    assert!(close(h.res(), h.max() - 30.0), "{}", h.res());
}

#[test]
fn throttle_slows_casts_under_a_fraction_of_the_pool() {
    let mut h = Hero::new("cyborg", "attentionbeam");
    h.set(h.max());
    assert_eq!(resource::cast_slow(&h.w, usize::from(h.slot)), 1.0);
    h.set(h.max() * 0.2);
    assert!(close(resource::cast_slow(&h.w, usize::from(h.slot)), 1.3));
    // No other class has the rule.
    let mut h = Hero::new("strider", "arrowfan");
    h.set(0.0);
    assert_eq!(resource::cast_slow(&h.w, usize::from(h.slot)), 1.0);
}

// ---------------------------------------------------------------------------------------------
// Spend parameters

#[test]
fn fill_adds_on_cast() {
    let mut h = Hero::new("emberwright", "emberbolt");
    h.set(0.0);
    assert!(h.cast());
    let gen_mul = h.w.avatars.build[usize::from(h.slot)].derived.gen_mul;
    assert!(close(h.res(), 15.0 * gen_mul), "{}", h.res());
}

#[test]
fn vent_removes_up_to_n_and_per_unit_pays_per_point() {
    let mut h = Hero::new("emberwright", "icelance");
    h.set(50.0);
    let more = h.pay("icelance");
    assert!(close(h.res(), 20.0), "{}", h.res());
    assert!(close(more, 30.0 * 0.015), "{more}");
    // Only what there is.
    h.set(12.0);
    let more = h.pay("icelance");
    assert_eq!(h.res(), 0.0);
    assert!(close(more, 12.0 * 0.015), "{more}");
}

#[test]
fn consume_spends_all_and_min_unit_gates_the_cast() {
    let mut h = Hero::new("glossator", "strikethrough");
    h.set(10.0);
    assert!(!h.affordable("strikethrough"), "under minUnit");
    assert!(!h.cast());
    assert!(
        h.res() > 9.0,
        "nothing paid (it dries a little): {}",
        h.res()
    );
    h.set(60.0);
    assert!(h.affordable("strikethrough"));
    let more = h.pay("strikethrough");
    assert_eq!(h.res(), 0.0);
    assert!(close(more, 60.0 * 0.012), "{more}");
    h.set(60.0);
    assert!(h.cast());
    assert_eq!(h.res(), 0.0);
}

#[test]
fn a_pool_cost_is_never_negative() {
    // A `cost` taken below zero by upgrades must not give resource back.
    let mut h = Hero::new("tamer", "sic");
    h.set(50.0);
    let mut params = h.w.avatars.build[usize::from(h.slot)]
        .skill(skill_id("sic"))
        .unwrap()
        .params;
    let k = h.w.skills.keys;
    params.set(k.cost, -10.0);
    resource::pay(&mut h.w, usize::from(h.slot), &params, &k);
    assert!(h.res() <= 50.0, "{}", h.res());
}

// ---------------------------------------------------------------------------------------------
// Idle curves: what each class's bar does for 20 s with no casts

/// Idles a hero of `class` for 20 s from `start` and checks the bar after every second against
/// `want(second)`, within `tol`. `fighting` lands a 1-damage hit at the start of each second,
/// which keeps the hero in combat (`calm` and `hurt_t` start again).
fn idle(class: &str, skill: &str, start: f32, fighting: bool, tol: f32, want: impl Fn(f32) -> f32) {
    let mut h = Hero::new(class, skill);
    let a = usize::from(h.slot);
    let second = (1.0 / h.w.dt()).round() as u32;
    // One tick first, so the build is settled. Then the fight (or the last cast) ends now.
    h.tick(1);
    h.set(start);
    let l = &mut h.w.avatars.life[a];
    (l.calm, l.hurt_t, l.cast_t) = (0.0, 0.0, 0.0);
    for t in 1..=20 {
        if fighting {
            h.hit(1, false);
        }
        h.tick(second);
        let (got, want) = (h.res(), want(t as f32));
        assert!(
            (got - want).abs() <= tol,
            "{class} fighting={fighting} at {t} s: {got}, want {want}"
        );
    }
}

/// Resolve falls 4/s after 6 s calm; in a fight it only grows from the hits.
#[test]
fn idle_curve_warden() {
    idle("warden", "cleave", 50.0, false, 0.3, |t| {
        (50.0 - 4.0 * (t - 6.0).max(0.0)).max(0.0)
    });
    let h = Hero::new("warden", "cleave");
    let a = usize::from(h.slot);
    // 1.2 for each % of life lost.
    let per_hit = 100.0 / h.w.avatars.life[a].max_hp * 1.2;
    idle("warden", "cleave", 50.0, true, 0.1, |t| 50.0 + per_hit * t);
}

/// Heat dries 8/s from 2 s after the last cast, in a fight or not.
#[test]
fn idle_curve_emberwright() {
    for fighting in [false, true] {
        idle("emberwright", "emberbolt", 90.0, fighting, 0.5, |t| {
            (90.0 - 8.0 * (t - 2.0).max(0.0)).max(0.0)
        });
    }
}

/// Wet Ink dries 10/s from 2.5 s after the last cast, in a fight or not.
#[test]
fn idle_curve_glossator() {
    for fighting in [false, true] {
        idle("glossator", "strikethrough", 90.0, fighting, 0.6, |t| {
            (90.0 - 10.0 * (t - 2.5).max(0.0)).max(0.0)
        });
    }
}

/// Breath only rises while idle: 12/s, doubled after 2 s unhurt, ×1.6 after 5 s calm. A hit
/// takes 10, so a hit a second nets +2/s.
#[test]
fn idle_curve_strider() {
    idle("strider", "arrowfan", 0.0, false, 2.0, |t| {
        let quiet = 12.0 * t.min(2.0) + 24.0 * (t - 2.0).clamp(0.0, 3.0);
        (quiet + 38.4 * (t - 5.0).max(0.0)).min(100.0)
    });
    idle("strider", "arrowfan", 50.0, true, 0.2, |t| 50.0 + 2.0 * t);
}

/// Rapport only rises while idle: 2/s, ×1.6 after 5 s calm.
#[test]
fn idle_curve_tamer() {
    idle("tamer", "sic", 10.0, false, 0.3, |t| {
        10.0 + 2.0 * t + 1.2 * (t - 5.0).max(0.0)
    });
    idle("tamer", "sic", 10.0, true, 0.2, |t| 10.0 + 2.0 * t);
}

/// Compute only rises while idle: 80/s of 400.
#[test]
fn idle_curve_cyborg() {
    for fighting in [false, true] {
        idle("cyborg", "attentionbeam", 0.0, fighting, 4.5, |t| {
            (80.0 * t).min(400.0)
        });
    }
}

// ---------------------------------------------------------------------------------------------
// Ground clouds are damage over time to the resource rules

/// Leaves a monster's cloud under the hero for `seconds`, ticking every 0.5 s, with no monster
/// left to attack.
fn stand_in_cloud(h: &mut Hero, seconds: f32) {
    let id = MonsterId(db().monsters.find("puffcap").unwrap() as u16);
    let m =
        h.w.spawn_monster(id, MonsterRank::Normal, 50, AT.0, AT.1)
            .unwrap()
            .slot as usize;
    specials::cloud(
        &mut h.w,
        m,
        AT.0,
        AT.1,
        6.0,
        seconds,
        0.5,
        0.45,
        Element::Poison,
    );
    spawner::free_monster(&mut h.w, m);
}

/// Runs `seconds`, life topped up; the ticks that cost life, and whether the resource ever fell.
fn soak_ticks(h: &mut Hero, seconds: f32) -> (u32, bool) {
    let (mut hits, mut fell) = (0, false);
    for _ in 0..(seconds / h.w.dt()).round() as u32 {
        let before = h.res();
        h.tick(1);
        fell |= h.res() < before - 1.0e-3;
        hits +=
            h.w.events()
                .iter()
                .filter(|e| {
                    e.kind == ZoneEventKind::Damage
                        && e.other == h.slot
                        && e.value > 0
                        && e.flags & event_flags::QUIET != 0
                        && e.flags & event_flags::DOT == 0
                })
                .count() as u32;
    }
    (hits, fell)
}

#[test]
fn a_ground_cloud_takes_no_breath_but_a_direct_hit_does() {
    let mut h = Hero::new("strider", "arrowfan");
    h.tick(1);
    h.set(20.0);
    stand_in_cloud(&mut h, 4.0);
    let (hits, fell) = soak_ticks(&mut h, 4.0);
    assert!(hits >= 3, "the cloud hurt the hero: {hits}");
    assert!(!fell, "Breath only rises in a cloud");
    assert!(h.res() > 60.0, "{}", h.res());

    let before = h.res();
    h.hit(10, false);
    assert!(close(h.res(), before - 10.0), "{before} → {}", h.res());

    // A floor burst hits once: a direct hit, though it is a quiet cloud too.
    let before = h.res();
    specials::floor_burst(
        &mut h.w,
        AT.0,
        AT.1,
        6.0,
        0.01,
        0.45,
        Element::Fire,
        50.0,
        50,
    );
    // A dodge takes nothing, so only a burst that landed must cost.
    let (hits, fell) = soak_ticks(&mut h, 0.1);
    assert_eq!(fell, hits > 0, "{before} → {}", h.res());
    assert_eq!(hits, 1, "the burst landed");
}

#[test]
fn a_ground_cloud_builds_no_resolve() {
    let mut h = Hero::new("warden", "cleave");
    h.tick(1);
    h.set(20.0);
    // Just out of a fight, so Resolve does not decay before the first tick lands.
    h.w.avatars.life[usize::from(h.slot)].calm = 0.0;
    stand_in_cloud(&mut h, 4.0);
    let (hits, _) = soak_ticks(&mut h, 4.0);
    assert!(hits >= 3, "the cloud hurt the hero: {hits}");
    assert!(close(h.res(), 20.0), "{}", h.res());
}
