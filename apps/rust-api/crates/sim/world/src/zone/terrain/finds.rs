// Ported from Brushwild (MIT) src/world/finds.js — see THIRD_PARTY_NOTICES.md

use rb_sim_rng::hash01;

use super::CELL_SIZE_F;
use super::noise::hypot2;
use super::props::PropId;
use super::sites::{ENDS, ROOTS, Site, StructureSpec, place_name_parts};

pub const FIND_CELL: f32 = 96.0;
pub const MAX_FIND_STRUCTURES: usize = 4;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindKind {
    Cache = 0,
    Stones = 1,
    Beacon = 2,
}

impl FindKind {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Cache => "cache",
            Self::Stones => "stones",
            Self::Beacon => "beacon",
        }
    }

    pub const fn clear(self) -> f32 {
        match self {
            Self::Cache => 4.5,
            Self::Stones => 7.0,
            Self::Beacon => 8.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Find {
    pub kind: FindKind,
    pub i: i32,
    pub j: i32,
    pub x: f32,
    pub z: f32,
    pub clear: f32,
    pub root_idx: u8,
    pub end_idx: u8,
    pub structure_count: u8,
    pub structures: [StructureSpec; MAX_FIND_STRUCTURES],
}

impl Find {
    #[inline]
    pub fn structures(&self) -> &[StructureSpec] {
        &self.structures[..self.structure_count as usize]
    }

    pub fn display_name(&self) -> String {
        match self.kind {
            FindKind::Cache => "Cache".to_owned(),
            FindKind::Stones => format!(
                "{}{} Stones",
                ROOTS[self.root_idx as usize], ENDS[self.end_idx as usize]
            ),
            FindKind::Beacon => format!(
                "{}{} Beacon",
                ROOTS[self.root_idx as usize], ENDS[self.end_idx as usize]
            ),
        }
    }
}

pub fn build_find_at(
    i: i32,
    j: i32,
    seed: i32,
    mut height_fn: impl FnMut(f32, f32) -> f32,
    near_site: Option<&Site>,
) -> Option<Find> {
    if hash01(i, j, seed.wrapping_add(701)) >= 0.62 {
        return None;
    }
    let c = CELL_SIZE_F;
    let x = (((i as f32 + 0.2 + 0.6 * hash01(i, j, seed.wrapping_add(702))) * FIND_CELL / c)
        .floor()
        + 0.5)
        * c;
    let z = (((j as f32 + 0.2 + 0.6 * hash01(i, j, seed.wrapping_add(703))) * FIND_CELL / c)
        .floor()
        + 0.5)
        * c;
    let h = height_fn(x, z);
    let flat = (height_fn(x + 3.0, z) - h).abs() < 1.2 && (height_fn(x, z + 3.0) - h).abs() < 1.2;
    if !(h > 1.4 && h < 15.0 && flat) {
        return None;
    }
    if let Some(s) = near_site
        && hypot2(s.x - x, s.z - z) < s.clear + 16.0
    {
        return None;
    }

    let roll = hash01(i, j, seed.wrapping_add(704)) * 10.0;
    let kind = if roll <= 5.0 {
        FindKind::Cache
    } else if roll <= 8.0 {
        FindKind::Stones
    } else {
        FindKind::Beacon
    };

    let rand = |k: i32| {
        hash01(
            i.wrapping_mul(5).wrapping_add(k),
            j.wrapping_mul(11).wrapping_sub(k),
            seed.wrapping_add(710).wrapping_add(k),
        )
    };

    let (root_idx, end_idx) = place_name_parts(i.wrapping_add(400), j.wrapping_sub(300), seed);
    let mut structures = [StructureSpec::default(); MAX_FIND_STRUCTURES];
    let structure_count = match kind {
        FindKind::Cache => {
            structures[0] = StructureSpec {
                prop: PropId::Chest,
                x,
                z,
                rot: rand(1) * 6.28,
                scale: 1.0,
                seed: None,
                pal: 0,
            };
            structures[1] = StructureSpec {
                prop: PropId::Cairn,
                x: x + if rand(2) < 0.5 { c } else { -c },
                z: z + if rand(3) < 0.5 { c } else { 0.0 },
                rot: rand(4) * 6.28,
                scale: 1.25,
                seed: None,
                pal: 0,
            };
            2
        }
        FindKind::Stones => {
            structures[0] = StructureSpec {
                prop: PropId::Crystal,
                x,
                z,
                rot: rand(1) * 6.28,
                scale: 1.3,
                seed: None,
                pal: 0,
            };
            structures[1] = StructureSpec {
                prop: PropId::Stone,
                x: x + c,
                z: z + c,
                rot: 0.8,
                scale: 0.62,
                seed: Some(rand(2)),
                pal: 0,
            };
            structures[2] = StructureSpec {
                prop: PropId::Stone,
                x: x - c,
                z: z + c,
                rot: -0.8,
                scale: 0.62,
                seed: Some(rand(3)),
                pal: 0,
            };
            structures[3] = StructureSpec {
                prop: PropId::Stone,
                x,
                z: z - c,
                rot: 3.14,
                scale: 0.62,
                seed: Some(rand(4)),
                pal: 0,
            };
            4
        }
        FindKind::Beacon => {
            structures[0] = StructureSpec {
                prop: PropId::Beacon,
                x,
                z,
                rot: rand(1) * 6.28,
                scale: 1.0,
                seed: None,
                pal: 0,
            };
            structures[1] = StructureSpec {
                prop: PropId::Signpost,
                x: x + c,
                z: z + c,
                rot: rand(2) * 6.28,
                scale: 1.0,
                seed: None,
                pal: 0,
            };
            2
        }
    };

    Some(Find {
        kind,
        i,
        j,
        x,
        z,
        clear: kind.clear(),
        root_idx,
        end_idx,
        structure_count,
        structures,
    })
}
