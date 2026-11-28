//! Areas (`docs/specs/mmo.md` §12.5): the content areas of this zone resolved to shapes once,
//! membership per avatar recomputed when it moved, and `Entered` / `Left` events from the
//! difference. Area coordinates are world coordinates (Hearthmere's square is at 0, 0).

use rb_sim_content::ContentDb;
use rb_sim_content::ids::{SiteKindId, ZoneId};
use rb_sim_content::world::AreaShape;
use rb_sim_math::len2;

use crate::zone::state::NONE;
use crate::zone::systems::discover::found;
use crate::zone::terrain::DungeonRoomKind;
use crate::zone::terrain::sites::{Site, SiteKind};
use crate::zone::world::ZoneWorld;

use super::log::bitset;
use super::{Ev, QuestEvent, SiteMatch, push};

bitset!(
    /// One bit per area of the zone (at most 256 areas per zone).
    AreaBits,
    4
);

/// Moves shorter than this keep the membership.
const MOVE_EPS2: f32 = 0.25 * 0.25;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Circle { x: f32, z: f32, r2: f32 },
    Rect { x0: f32, z0: f32, x1: f32, z1: f32 },
    All,
}

/// A content area placed in this zone.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ZoneArea {
    /// The `AreaId`.
    pub area: u16,
    pub shape: Shape,
    /// The centre (spawns, teleports, puzzle elements).
    pub x: f32,
    pub z: f32,
}

impl ZoneArea {
    #[inline]
    pub fn contains(&self, x: f32, z: f32) -> bool {
        match self.shape {
            Shape::Circle { x: cx, z: cz, r2 } => len2(x - cx, z - cz) <= r2,
            Shape::Rect { x0, z0, x1, z1 } => x >= x0 && x <= x1 && z >= z0 && z <= z1,
            Shape::All => true,
        }
    }
}

/// What each content site kind is on the terrain, by key.
pub(crate) fn site_matches(db: &ContentDb) -> Vec<SiteMatch> {
    const KINDS: [SiteKind; 7] = [
        SiteKind::Town,
        SiteKind::Market,
        SiteKind::Shrine,
        SiteKind::Camp,
        SiteKind::Ruin,
        SiteKind::Farm,
        SiteKind::Dungeon,
    ];
    db.site_kinds
        .rows()
        .iter()
        .map(|k| match k.key.as_str() {
            "den" => SiteMatch::Den,
            "waystone" => SiteMatch::Waystone,
            "cache" => SiteMatch::Found(found::CACHE),
            "stones" | "standing_stones" => SiteMatch::Found(found::STONES),
            "beacon" => SiteMatch::Found(found::BEACON),
            "land" => SiteMatch::Found(found::LAND),
            key => KINDS
                .iter()
                .find(|s| s.key() == key)
                .map_or(SiteMatch::None, |s| SiteMatch::Kind(*s)),
        })
        .collect()
}

/// Terrain site `s` is of content kind `kind`.
pub(crate) fn site_is(w: &ZoneWorld, s: &Site, kind: SiteKindId) -> bool {
    match w.quests.sites.get(kind.index()) {
        Some(SiteMatch::Kind(k)) => s.kind == *k,
        Some(SiteMatch::Den) => s.den,
        Some(SiteMatch::Waystone) => s.waystone,
        _ => false,
    }
}

/// Places the zone's areas.
pub(crate) fn resolve(w: &mut ZoneWorld, zone: ZoneId) {
    w.quests.areas.clear();
    w.quests.area_local.fill(NONE);
    let (ox, oz) = w.terrain.origin();
    let half = crate::zone::terrain::ZONE_HALF as f32;
    let (cx, cz) = (ox as f32 + half, oz as f32 + half);
    for (i, def) in w.db.areas.rows().iter().enumerate() {
        if def.zone != zone || w.quests.areas.len() >= AreaBits::BITS {
            continue;
        }
        // A dungeon-shaped event instance has no place for overworld coordinates.
        if w.quests.event_instance.is_some()
            && matches!(def.shape, AreaShape::Circle { .. } | AreaShape::Rect { .. })
        {
            continue;
        }
        let placed = match def.shape {
            AreaShape::Circle { x, z, r } => Some((Shape::Circle { x, z, r2: r * r }, x, z)),
            AreaShape::Rect { x0, z0, x1, z1 } => Some((
                Shape::Rect {
                    x0: x0.min(x1),
                    z0: z0.min(z1),
                    x1: x0.max(x1),
                    z1: z0.max(z1),
                },
                (x0 + x1) * 0.5,
                (z0 + z1) * 0.5,
            )),
            AreaShape::Site { kind, r } => {
                let mut best: Option<(f32, f32, f32)> = None;
                for s in w.terrain.sites() {
                    if !site_is(w, s, kind) {
                        continue;
                    }
                    let d = len2(s.x - cx, s.z - cz);
                    if best.is_none_or(|b| d < b.0) {
                        best = Some((d, s.x, s.z));
                    }
                }
                if best.is_none() && !w.terrain.dungeon_rooms().is_empty() {
                    let rooms = w.terrain.dungeon_rooms();
                    let want = match w.quests.sites.get(kind.index()) {
                        Some(
                            SiteMatch::Waystone
                            | SiteMatch::Kind(SiteKind::Town | SiteKind::Market),
                        ) => DungeonRoomKind::Entrance,
                        Some(SiteMatch::Kind(SiteKind::Shrine)) => DungeonRoomKind::Hoard,
                        Some(
                            SiteMatch::Den | SiteMatch::Kind(SiteKind::Dungeon | SiteKind::Ruin),
                        ) => DungeonRoomKind::Boss,
                        _ => DungeonRoomKind::Hall,
                    };
                    if let Some(rm) = rooms
                        .iter()
                        .find(|rm| rm.kind == want)
                        .or_else(|| rooms.first())
                    {
                        best = Some((0.0, rm.x, rm.z));
                    }
                }
                best.map(|(_, x, z)| (Shape::Circle { x, z, r2: r * r }, x, z))
            }
            AreaShape::Zone => Some((Shape::All, cx, cz)),
            AreaShape::Entrance { r } => {
                let (x, z) = crate::zone::systems::zones::entry_point(
                    &w.terrain,
                    crate::zone::systems::zones::ZoneEntry::Start,
                    0,
                );
                Some((Shape::Circle { x, z, r2: r * r }, x, z))
            }
        };
        if let Some((shape, x, z)) = placed {
            w.quests.area_local[i] = w.quests.areas.len() as u16;
            w.quests.areas.push(ZoneArea {
                area: i as u16,
                shape,
                x,
                z,
            });
        }
    }
}

/// The placed area `area` (an `AreaId`) of this zone.
#[inline]
pub(crate) fn get(w: &ZoneWorld, area: u16) -> Option<&ZoneArea> {
    let l = *w.quests.area_local.get(usize::from(area))?;
    w.quests.areas.get(usize::from(l))
}

/// Avatar `a` stands in area `area`.
#[inline]
pub(crate) fn inside(w: &ZoneWorld, a: usize, area: u16) -> bool {
    match w.quests.area_local.get(usize::from(area)) {
        Some(&l) if l != NONE => w.quests.inside[a].has(usize::from(l)),
        _ => false,
    }
}

/// `(x, z)` is in area `area`.
#[inline]
pub(crate) fn contains(w: &ZoneWorld, area: u16, x: f32, z: f32) -> bool {
    get(w, area).is_some_and(|z0| z0.contains(x, z))
}

/// Recomputes the membership of avatars that moved; writes `Entered` and `Left`.
pub(crate) fn run(w: &mut ZoneWorld) {
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
        let (px, pz) = w.quests.last_pos[a];
        if px != f32::MAX && len2(x - px, z - pz) < MOVE_EPS2 {
            continue;
        }
        w.quests.last_pos[a] = (x, z);
        let old = w.quests.inside[a];
        let mut now = AreaBits::new();
        for (l, ar) in w.quests.areas.iter().enumerate() {
            if ar.contains(x, z) {
                now.set(l);
            }
        }
        if now == old {
            continue;
        }
        w.quests.inside[a] = now;
        for l in 0..w.quests.areas.len() {
            let (was, is) = (old.has(l), now.has(l));
            if was == is {
                continue;
            }
            let area = w.quests.areas[l].area;
            let mut e = QuestEvent::new(if is { Ev::Entered } else { Ev::Left }, a as u16, area);
            e.x = x;
            e.z = z;
            push(w, e);
        }
    }
}
