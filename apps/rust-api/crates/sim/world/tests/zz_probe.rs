mod class_plans;
use class_plans::*;
use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::MonsterId;
use rb_sim_world::zone::*;
#[test]
fn probe() {
    for name in [
        "strider: wind_bow",
        "strider: bramble",
        "strider: needle",
        "emberwright",
    ] {
        let plan = PLANS.iter().find(|p| p.name == name).unwrap();
        let sheet = hero(plan, 60, 1060);
        let (x, z) = open_ground();
        let mut w = ZoneWorld::new(ZoneConfig::dungeon(11), db(), terrain().clone()).unwrap();
        let a = w.join_avatar(&sheet, x, z).unwrap();
        let cragling = MonsterId(db().monsters.find("cragling").unwrap() as u16);
        let m = w
            .spawn_monster(cragling, MonsterRank::Boss, 60, x + 5.0, z)
            .unwrap();
        let mut casts = std::collections::BTreeMap::new();
        let mut by = std::collections::BTreeMap::new();
        let mut mind = Mind::default();
        let mut walked = 0.0f32;
        let mut last = (
            w.avatars().mv[usize::from(a)].x,
            w.avatars().mv[usize::from(a)].z,
        );
        for _ in 0..600 {
            let life = w.avatars().life[usize::from(a)];
            w.set_vitals(a, life.max_hp, life.resource);
            let p = w.monsters().pos[usize::from(m.slot)];
            if plan.runs {
                let (move_x, move_z) = circle(&w, a, Foe::Monster(m));
                w.apply(&[ZoneCommand {
                    avatar: a,
                    kind: ZoneCommandKind::Input(InputFrame {
                        move_x,
                        move_z,
                        flags: 0,
                    }),
                }]);
            }
            if let Some(slot) = pick(&w, plan, a, Foe::Monster(m), 1, &mut mind) {
                w.apply(&[ZoneCommand {
                    avatar: a,
                    kind: ZoneCommandKind::Cast(CastRequest {
                        slot: slot as u8,
                        target: Some(m),
                        point: Some((p.x, p.z)),
                    }),
                }]);
            }
            w.tick();
            let mv = w.avatars().mv[usize::from(a)];
            walked += ((mv.x - last.0).powi(2) + (mv.z - last.1).powi(2)).sqrt();
            last = (mv.x, mv.z);
            for e in w.events() {
                if e.kind == ZoneEventKind::SkillCast && e.actor == a {
                    *casts.entry(e.value).or_insert(0) += 1;
                }
                if e.kind == ZoneEventKind::Damage
                    && e.actor == a
                    && e.flags & event_flags::TO_MONSTER != 0
                {
                    *by.entry((
                        e.flags & event_flags::DOT != 0,
                        e.flags & event_flags::CRIT != 0,
                    ))
                    .or_insert(0u64) += u64::from(e.value);
                }
            }
        }
        let named: Vec<_> = casts
            .iter()
            .map(|(k, v)| (db().skills.get(*k as usize).unwrap().key.clone(), *v))
            .collect();
        println!(
            "{name} walked {walked:.0} casts {:?}\n  dmg(dot,crit) {:?}",
            named, by
        );
    }
}
