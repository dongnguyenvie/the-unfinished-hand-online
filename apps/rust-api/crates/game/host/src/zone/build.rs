//! Builds a zone room on the side runtime (blocking pool: the terrain takes a while).

use std::sync::Arc;

use rb_game_room::ModeSpec;
use rb_game_room::zone::{ArenaRoster, ZoneRoom, ZoneRoomConfig, ZoneStateRecord};
use rb_game_shard::TickClock;
use rb_game_ticket::directory::ZoneSpecDto;
use rb_game_ticket::mmo::ZoneKey;
use rb_sim_content::ContentDb;
use rb_sim_content::endgame::{BossRule, KEY_AFFIX_ROWS, TIERS, rift_affix_mask};
use rb_sim_content::ids::EventId;
use rb_sim_netcode::{MatchId, TickTimeline, ZONE_TICK_HZ, online_zone};
use rb_sim_world::zone::terrain::{DungeonTheme, ZoneTerrain};

/// `ow:<zx>:<zz>` (§5.1).
#[cfg(test)]
pub(crate) fn overworld_coords(zone_key: &str) -> Option<(i32, i32)> {
    match ZoneKey::parse(zone_key)? {
        ZoneKey::Overworld { zx, zz } => Some((zx, zz)),
        ZoneKey::Dungeon { .. }
        | ZoneKey::Event { .. }
        | ZoneKey::Jail
        | ZoneKey::Arena { .. }
        | ZoneKey::Lair { .. }
        | ZoneKey::Rift { .. } => None,
    }
}

/// The content zone placed at `(zx, zz)` (`zones.json` `at`).
pub(crate) fn content_zone(
    content: &ContentDb,
    zx: i32,
    zz: i32,
) -> Option<rb_sim_content::ids::ZoneId> {
    content
        .zones
        .rows()
        .iter()
        .position(|z| {
            z.at.is_some_and(|[x, z]| i32::from(x) == zx && i32::from(z) == zz)
        })
        .map(|i| rb_sim_content::ids::ZoneId(i as u16))
}

/// The content zone with `jail` set (P27; the validator allows at most one).
pub(crate) fn jail_zone(content: &ContentDb) -> Option<rb_sim_content::ids::ZoneId> {
    content
        .zones
        .rows()
        .iter()
        .position(|z| z.jail)
        .map(|i| rb_sim_content::ids::ZoneId(i as u16))
}

/// The sim's key affix bits (`keys.json` rows) for the saved keys. A key this build's content
/// does not have is left out.
fn affix_mask(keys: &[String], content: &ContentDb) -> u16 {
    keys.iter()
        .filter_map(|k| content.key_affixes.find(k))
        .filter(|&i| i < KEY_AFFIX_ROWS)
        .fold(0, |mask, i| mask | (1 << i))
}

pub(crate) struct ZoneBuild {
    pub instance: MatchId,
    pub mode: &'static ModeSpec,
    pub seed: u64,
    pub zone: ZoneSpecDto,
    pub uid_block: u64,
    pub afk_xp: bool,
    pub state: ZoneStateRecord,
    /// The matchmaking roster in slot order (arena rooms).
    pub roster: Vec<(u8, [u8; 16])>,
}

pub(crate) fn build_zone(
    b: ZoneBuild,
    content: &'static ContentDb,
    content_hash: u64,
    clock: TickClock,
) -> Result<(Box<ZoneRoom>, Arc<TickTimeline>), String> {
    let mut zone = online_zone(b.mode.id).ok_or("not a zone mode")?;
    let key = ZoneKey::parse(&b.zone.zone_key).ok_or_else(|| {
        format!(
            "zone key {:?} is not a zone this node builds",
            b.zone.zone_key
        )
    })?;
    zone.seed = b.seed;
    zone.afk_xp = b.afk_xp;
    zone.world_seed = b.zone.world_seed;
    zone.world_tier = b.zone.tier.clamp(1, TIERS);
    if let ZoneKey::Dungeon { zx, zz, .. } = key {
        zone.key_affixes = affix_mask(&b.zone.key_affixes, content);
        // The fill's monster level comes from the zone the door stands in (§14.2).
        zone.delve = true;
        zone.delve_band = content_zone(content, zx, zz)
            .and_then(|z| content.zones.get(z.index()))
            .map_or([0, 0], |z| z.band);
    }
    let (terrain, zone_row, event_row) = match key {
        ZoneKey::Overworld { zx, zz } if b.mode.id == 5 => (
            ZoneTerrain::generate_overworld(b.zone.world_seed, zx, zz),
            content_zone(content, zx, zz),
            None,
        ),
        ZoneKey::Dungeon { theme, .. } if theme <= 1 && matches!(b.mode.id, 6 | 7) => {
            let theme = DungeonTheme::from_u8(theme);
            (
                ZoneTerrain::generate_dungeon(key.dungeon_seed(b.zone.world_seed), theme),
                None,
                None,
            )
        }
        ZoneKey::Event {
            event,
            bucket,
            theme,
            max_players,
            ..
        } if theme <= 1
            && matches!(b.mode.id, 6 | 7)
            && content.events.get(usize::from(event)).is_some() =>
        {
            zone.max_avatars = zone.max_avatars.min(u16::from(max_players.max(1)));
            let theme = DungeonTheme::from_u8(theme);
            (
                ZoneTerrain::generate_dungeon(key.dungeon_seed(b.zone.world_seed), theme),
                None,
                Some((EventId(event), bucket)),
            )
        }
        // A boss lair (P24, §14.4): the boss row names the theme; the sim places the boss.
        ZoneKey::Lair { boss, .. } if b.mode.id == 7 => {
            let Some(BossRule::Lair { theme, .. }) =
                content.bosses.get(usize::from(boss)).map(|d| d.rule)
            else {
                return Err(format!("zone key {:?} names no lair", b.zone.zone_key));
            };
            zone.lair = boss;
            let theme = DungeonTheme::from_u8(theme);
            (
                ZoneTerrain::generate_dungeon(key.dungeon_seed(b.zone.world_seed), theme),
                None,
                None,
            )
        }
        // A rift (P25, §14.3): a dungeon layout of the instance's own, on the rift tier
        // (`rifts.json` `tier`), whatever tier its entrants play.
        // The weekly rift (#198): seed, theme, level and affixes from the week alone, the same
        // for every party and every rebuilt room (`rift::weekly`).
        ZoneKey::Rift { week, .. } if b.mode.id == 11 && week != 0 => {
            let wr = rb_sim_world::zone::systems::rift::weekly(content, b.zone.world_seed, week);
            zone.rift = Some(wr.level);
            zone.rift_week = wr.week;
            zone.world_tier = content.rifts.tier.clamp(1, TIERS);
            zone.key_affixes = wr.affixes;
            (
                ZoneTerrain::generate_dungeon(wr.seed, DungeonTheme::from_u8(wr.theme)),
                None,
                None,
            )
        }
        ZoneKey::Rift { level, .. } if b.mode.id == 11 => {
            zone.rift = Some(level);
            zone.world_tier = content.rifts.tier.clamp(1, TIERS);
            let seed = key.dungeon_seed(b.zone.world_seed);
            // A keystone rift runs key affixes by its level (P26), picked from its key so a
            // rebuilt room runs the same ones; a normal rift (level 0) none.
            zone.key_affixes = rift_affix_mask(
                content.rifts.affix_count(level),
                content.key_affixes.len(),
                u64::from(seed as u32).rotate_left(29),
            );
            let theme = DungeonTheme::from_u8((seed & 1) as u8);
            (ZoneTerrain::generate_dungeon(seed, theme), None, None)
        }
        // The jail (P27, mmo.md §15.6) runs in dungeon mode 6 on one crypt layout, with the
        // content zone that sets `jail` (its desk, warden and penance quests).
        ZoneKey::Jail if b.mode.id == 6 => {
            zone.jail = true;
            (
                ZoneTerrain::generate_dungeon(
                    key.dungeon_seed(b.zone.world_seed),
                    DungeonTheme::from_u8(0),
                ),
                jail_zone(content),
                None,
            )
        }
        // An arena match (P28, mmo.md §15.8): modes 8–10 for 1..=3 players a side.
        ZoneKey::Arena { team_size } if b.mode.id == 7 + u16::from(team_size) && zone.arena => (
            ZoneTerrain::generate_dungeon(
                key.dungeon_seed(b.zone.world_seed),
                DungeonTheme::from_u8(0),
            ),
            None,
            None,
        ),
        _ => {
            return Err(format!(
                "zone key {:?} does not fit mode {}",
                b.zone.zone_key, b.mode.id
            ));
        }
    };
    let mut cfg = ZoneRoomConfig::new(b.instance, b.mode, zone, terrain);
    cfg.uid_block = b.uid_block;
    cfg.state = b.state;
    cfg.content_hash = content_hash;
    cfg.content_zone = zone_row;
    cfg.event_instance = event_row;
    if zone.arena {
        let mut roster = ArenaRoster::default();
        for (slot, user) in b.roster {
            if let Some(u) = roster.users.get_mut(usize::from(slot)) {
                *u = user;
                roster.len = roster.len.max(slot + 1);
            }
        }
        cfg.arena = Some(roster);
    }
    let timeline = Arc::new(TickTimeline::new(clock.now_us(), ZONE_TICK_HZ));
    let room = ZoneRoom::new(cfg, content, timeline.clone()).map_err(|e| e.to_string())?;
    Ok((Box::new(room), timeline))
}

#[cfg(test)]
mod tests {
    use super::overworld_coords;

    #[test]
    fn overworld_keys_parse() {
        assert_eq!(overworld_coords("ow:0:0"), Some((0, 0)));
        assert_eq!(overworld_coords("ow:-3:2"), Some((-3, 2)));
        assert_eq!(overworld_coords("dg:crypt:1"), None);
        assert_eq!(overworld_coords("dg:0:0:3:1"), None);
        assert_eq!(overworld_coords("ow:1"), None);
    }

    /// The API writes `WORLD_SEED` into every zone spec; the sim's default terrain is the same.
    #[test]
    fn world_seed_matches_the_sim() {
        assert_eq!(
            rb_game_ticket::directory::WORLD_SEED,
            rb_sim_world::zone::terrain::DEFAULT_WORLD_SEED
        );
    }
}
