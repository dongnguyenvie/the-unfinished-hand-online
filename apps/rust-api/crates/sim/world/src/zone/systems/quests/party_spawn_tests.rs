//! A co-op stage's `party` spawn (§12.4) stays for the party when the member it was spawned for
//! leaves the zone. Reads `content/gen/content.bin` (`blot_nest`, Larkmeadow).

use std::sync::OnceLock;

use rb_sim_content::ids::{ClassId, ZoneId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;

use crate::rpg::build::CharacterSheet;
use crate::zone::systems::quests::{QuestLog, QuestSlot};
use crate::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use crate::zone::world::{ZoneConfig, ZoneWorld};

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

/// Larkmeadow, one avatar per `(x, z, party)`, each holding `blot_nest` at its first stage.
fn field(at: &[(f32, f32, u16)]) -> (ZoneWorld, Vec<u16>, u16) {
    let t = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, -1);
    let mut w = ZoneWorld::new(ZoneConfig::overworld(11), db(), t).unwrap();
    w.set_zone(ZoneId(db().zones.find("larkmeadow").unwrap() as u16));
    let class = ClassId(db().classes.find("warden").unwrap() as u16);
    let mut log = QuestLog::new();
    log.slots[0] = QuestSlot {
        quest: db().quests.find("blot_nest").unwrap() as u16,
        ..QuestSlot::EMPTY
    };
    let mut uid = 1;
    let mut avatars = Vec::new();
    for &(x, z, party) in at {
        let mut s = CharacterSheet::new_starter(db(), class, &mut Pcg32::new(5, 1), &mut uid);
        s.level = 18;
        let a = w.join_avatar(&s, x, z).unwrap();
        w.set_party(a, party);
        w.set_quests(a, &log);
        avatars.push(a);
    }
    let group = db().spawn_groups.find("blot_nest_pack").unwrap() as u16;
    (w, avatars, group)
}

/// Live monsters of `group`, and how many of them avatar `a` owns.
fn pack(w: &ZoneWorld, group: u16, a: u16) -> (usize, usize) {
    let m = w.monsters();
    let live: Vec<usize> = (0..m.used.len())
        .filter(|&i| m.used[i] && !m.life[i].dead && m.info[i].group == group)
        .collect();
    let mine = live.iter().filter(|&&i| m.info[i].personal_to == a).count();
    (live.len(), mine)
}

#[test]
fn a_party_pack_passes_to_the_member_who_stays() {
    // A enters first and spawns the pack; B of the same party shares it.
    let (mut w, av, group) = field(&[(0.0, -1250.0, 3), (0.0, -980.0, 3)]);
    let (a, b) = (av[0], av[1]);
    assert_eq!(pack(&w, group, a), (21, 21), "one pack, A's");
    w.leave(a);
    for _ in 0..50 {
        w.tick();
    }
    assert_eq!(pack(&w, group, b), (21, 21), "the pack stays, now B's");
    w.leave(b);
    w.tick();
    assert_eq!(pack(&w, group, NONE_OWNER).0, 0, "nobody left: it goes");
}

#[test]
fn a_pack_of_another_party_still_goes_with_its_owner() {
    let (mut w, av, group) = field(&[(0.0, -1250.0, 3), (0.0, -980.0, 4)]);
    assert_eq!(pack(&w, group, av[1]).1, 21, "each party has its own pack");
    w.leave(av[0]);
    w.tick();
    assert_eq!(
        pack(&w, group, av[1]),
        (21, 21),
        "A's pack went, B's stayed"
    );
}

const NONE_OWNER: u16 = crate::zone::state::NONE;
