//! Builds a zone room on the side runtime (blocking pool: the terrain takes a while).

use std::sync::Arc;

use rb_game_room::ModeSpec;
use rb_game_room::zone::{ZoneRoom, ZoneRoomConfig};
use rb_game_shard::TickClock;
use rb_game_ticket::directory::ZoneSpecDto;
use rb_game_ticket::mmo::ZoneKey;
use rb_sim_content::ContentDb;
use rb_sim_content::common::Difficulty;
use rb_sim_netcode::{MatchId, TickTimeline, ZONE_TICK_HZ, online_zone};
use rb_sim_world::zone::terrain::{DungeonTheme, ZoneTerrain};

/// `ow:<zx>:<zz>` (§5.1).
#[cfg(test)]
pub(crate) fn overworld_coords(zone_key: &str) -> Option<(i32, i32)> {
    match ZoneKey::parse(zone_key)? {
        ZoneKey::Overworld { zx, zz } => Some((zx, zz)),
        ZoneKey::Dungeon { .. } | ZoneKey::Jail => None,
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

/// World tier I–IV (§14.1) → the rules' difficulty.
const fn difficulty(tier: u8) -> Difficulty {
    match tier {
        0 | 1 => Difficulty::Normal,
        2 => Difficulty::Veteran,
        _ => Difficulty::Nightmare,
    }
}

pub(crate) struct ZoneBuild {
    pub instance: MatchId,
    pub mode: &'static ModeSpec,
    pub seed: u64,
    pub zone: ZoneSpecDto,
    pub uid_block: u64,
    pub afk_xp: bool,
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
    zone.difficulty = difficulty(b.zone.tier);
    // The quest engine's zone (P15) matches areas on the overworld terrain; a dungeon or raid
    // has its own terrain and no zone areas.
    let (terrain, zone_row) = match key {
        ZoneKey::Overworld { zx, zz } if b.mode.id == 5 => (
            ZoneTerrain::generate_overworld(b.zone.world_seed, zx, zz),
            content_zone(content, zx, zz),
        ),
        ZoneKey::Dungeon { theme, .. } if theme <= 1 && matches!(b.mode.id, 6 | 7) => {
            let theme = DungeonTheme::from_u8(theme);
            (
                ZoneTerrain::generate_dungeon(key.dungeon_seed(b.zone.world_seed), theme),
                None,
            )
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
            )
        }
        _ => {
            return Err(format!(
                "zone key {:?} does not fit mode {}",
                b.zone.zone_key, b.mode.id
            ));
        }
    };
    let mut cfg = ZoneRoomConfig::new(b.instance, b.mode, zone, terrain);
    cfg.uid_block = b.uid_block;
    cfg.content_hash = content_hash;
    cfg.content_zone = zone_row;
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
