// Ported from Brushwild (MIT) src/world/sites.js — see THIRD_PARTY_NOTICES.md

use rb_sim_math::{PI, atan2, sin_cos};
use rb_sim_rng::hash01;

use super::biomes::BiomeId;
use super::props::PropId;
use super::{ROAD_L, ZONE_SIZE};

pub const MAX_SITE_STRUCTURES: usize = 20;
/// Where a town's tier statue (west) and rift obelisk (east) stand, from its centre: inside the
/// plaza, off the road axes, clear of the townsfolk, lamps, stalls and well.
const ENDGAME_PROP_DX: f32 = 10.5;
const ENDGAME_PROP_DZ: f32 = 3.2;
pub const MAX_SITE_NPCS: usize = 4;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteKind {
    Town = 0,
    Market = 1,
    Shrine = 2,
    Camp = 3,
    Ruin = 4,
    Farm = 5,
    Dungeon = 6,
}

impl SiteKind {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Town => "town",
            Self::Market => "market",
            Self::Shrine => "shrine",
            Self::Camp => "camp",
            Self::Ruin => "ruin",
            Self::Farm => "farm",
            Self::Dungeon => "dungeon",
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteGround {
    Cobble = 0,
    Dirt = 1,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DelveKind {
    Crypt = 0,
    Cave = 1,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteNpcRole {
    Alchemist = 0,
    Warden = 1,
    Smith = 2,
    Stash = 3,
    Tinker = 4,
}

impl SiteNpcRole {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Alchemist => "alchemist",
            Self::Warden => "warden",
            Self::Smith => "smith",
            Self::Stash => "stash",
            Self::Tinker => "tinker",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StructureSpec {
    pub prop: PropId,
    pub x: f32,
    pub z: f32,
    pub rot: f32,
    pub scale: f32,
    pub seed: Option<f32>,
    pub pal: u8,
}

impl Default for StructureSpec {
    fn default() -> Self {
        Self {
            prop: PropId::Tree,
            x: 0.0,
            z: 0.0,
            rot: 0.0,
            scale: 1.0,
            seed: None,
            pal: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SiteNpc {
    pub role: SiteNpcRole,
    pub x: f32,
    pub z: f32,
    pub name_idx: u8,
}

impl Default for SiteNpc {
    fn default() -> Self {
        Self {
            role: SiteNpcRole::Alchemist,
            x: 0.0,
            z: 0.0,
            name_idx: 0,
        }
    }
}

/// Procedural site on the `ROAD_L` (256-unit) cell grid. `Copy` and heap-free so chunk generation
/// allocates nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub kind: SiteKind,
    pub i: i32,
    pub j: i32,
    pub x: f32,
    pub z: f32,
    pub r: f32,
    pub fade: f32,
    pub h: f32,
    pub plaza: f32,
    pub clear: f32,
    pub safe: f32,
    pub ground: SiteGround,
    pub waystone: bool,
    pub town: bool,
    pub den: bool,
    pub delve: Option<DelveKind>,
    pub door: [f32; 2],
    pub biome: BiomeId,
    pub root_idx: u8,
    pub end_idx: u8,
    pub structure_count: u8,
    pub structures: [StructureSpec; MAX_SITE_STRUCTURES],
    pub npc_count: u8,
    pub npcs: [SiteNpc; MAX_SITE_NPCS],
}

pub const ROOTS: [&str; 26] = [
    "Ald", "Bram", "Cor", "Dun", "Eld", "Fen", "Gar", "Hal", "Ith", "Kel", "Lor", "Mar", "Nor",
    "Oak", "Pen", "Quil", "Ros", "Sel", "Tor", "Ul", "Ver", "Wyn", "Ash", "Brin", "Cal", "Thorn",
];

pub const ENDS: [&str; 15] = [
    "wick", "stead", "mere", "holt", "ford", "combe", "garth", "low", "den", "by", "rest",
    "hollow", "well", "moor", "reach",
];

pub const FIRST_NAMES: [&str; 16] = [
    "Agnes", "Wat", "Hild", "Osric", "Maud", "Edda", "Rolf", "Ysolde", "Gil", "Bertha", "Cuthbert",
    "Lise", "Aldo", "Nell", "Piers", "Ines",
];

pub const HEARTHMERE_NPCS: [&str; 4] = ["Odette", "Bram", "Tamsin", "Pell"];

#[inline]
pub fn face_toward(px: f32, pz: f32, tx: f32, tz: f32) -> f32 {
    atan2(-(tx - px), tz - pz)
}

#[inline]
pub fn place_name_parts(i: i32, j: i32, seed: i32) -> (u8, u8) {
    let r = ((hash01(i, j, seed.wrapping_add(601)) * ROOTS.len() as f32) as usize)
        .min(ROOTS.len() - 1) as u8;
    let e = ((hash01(i, j, seed.wrapping_add(602)) * ENDS.len() as f32) as usize)
        .min(ENDS.len() - 1) as u8;
    (r, e)
}

pub fn format_place_name(i: i32, j: i32, seed: i32) -> String {
    let (r, e) = place_name_parts(i, j, seed);
    format!("{}{}", ROOTS[r as usize], ENDS[e as usize])
}

impl Site {
    #[inline]
    pub fn structures(&self) -> &[StructureSpec] {
        &self.structures[..self.structure_count as usize]
    }

    #[inline]
    pub fn npcs(&self) -> &[SiteNpc] {
        &self.npcs[..self.npc_count as usize]
    }

    /// Formats the display name exactly as `src/world/sites.js` builds it.
    pub fn display_name(&self) -> String {
        let base = format!(
            "{}{}",
            ROOTS[self.root_idx as usize], ENDS[self.end_idx as usize]
        );
        match self.kind {
            SiteKind::Town => "Hearthmere".to_owned(),
            SiteKind::Market => base,
            SiteKind::Shrine => format!("{base} Shrine"),
            SiteKind::Camp => format!("{base} Camp"),
            SiteKind::Ruin => format!("Ruins of {base}"),
            SiteKind::Farm => format!("{base} Farm"),
            SiteKind::Dungeon => match self.delve {
                Some(DelveKind::Cave) => {
                    if self.end_idx == 11 {
                        format!("Caves of {base}")
                    } else {
                        format!("{base} Hollow")
                    }
                }
                _ => format!("Crypt of {base}"),
            },
        }
    }

    pub fn npc_name(&self, npc: &SiteNpc) -> String {
        if self.kind == SiteKind::Town {
            return HEARTHMERE_NPCS[(npc.name_idx as usize).min(3)].to_owned();
        }
        if npc.role == SiteNpcRole::Tinker {
            let root = ROOTS[self.root_idx as usize];
            let end = ENDS[self.end_idx as usize];
            let mut prefix = String::with_capacity(8);
            for ch in root.chars().chain(end.chars()).take(3) {
                prefix.push(ch);
            }
            return format!("{prefix}a the Tinker");
        }
        FIRST_NAMES[(npc.name_idx as usize).min(FIRST_NAMES.len() - 1)].to_owned()
    }
}

fn market_at(i: i32, j: i32, seed: i32) -> bool {
    const MARKET: i32 = 5;
    let big_i = (i + 2).div_euclid(MARKET);
    let big_j = (j + 2).div_euclid(MARKET);
    if big_i == 0 && big_j == 0 {
        return false;
    }
    let want_i = big_i * MARKET - 2 + (hash01(big_i, big_j, seed.wrapping_add(551)) * 5.0) as i32;
    let want_j = big_j * MARKET - 2 + (hash01(big_i, big_j, seed.wrapping_add(552)) * 5.0) as i32;
    i == want_i && j == want_j
}

fn push_struct(
    list: &mut [StructureSpec; MAX_SITE_STRUCTURES],
    count: &mut u8,
    spec: StructureSpec,
) {
    let idx = *count as usize;
    if idx < MAX_SITE_STRUCTURES {
        list[idx] = spec;
        *count += 1;
    }
}

fn town_layout(x: f32, z: f32, seed_off: f32) -> ([StructureSpec; MAX_SITE_STRUCTURES], u8) {
    let mut structures = [StructureSpec::default(); MAX_SITE_STRUCTURES];
    let mut n = 0_u8;
    push_struct(
        &mut structures,
        &mut n,
        StructureSpec {
            prop: PropId::Waystone,
            x,
            z,
            rot: 0.0,
            scale: 1.0,
            seed: None,
            pal: 0,
        },
    );
    for k in 0..4_i32 {
        for off in [-18_i32, 18_i32] {
            let a = (45 + k * 90 + off) as f32 * (PI / 180.0);
            let (sa, ca) = sin_cos(a);
            let hx = x + ca * 19.5;
            let hz = z + sa * 19.5;
            let idx = k * 2 + i32::from(off > 0);
            let s = ((idx as f32) / 8.0 + 0.05 + seed_off).rem_euclid(1.0);
            push_struct(
                &mut structures,
                &mut n,
                StructureSpec {
                    prop: PropId::House,
                    x: hx,
                    z: hz,
                    rot: face_toward(hx, hz, x, z),
                    scale: 1.0,
                    seed: Some(s),
                    pal: 0,
                },
            );
        }
        let la = (45 + k * 90) as f32 * (PI / 180.0);
        let (ls, lc) = sin_cos(la);
        push_struct(
            &mut structures,
            &mut n,
            StructureSpec {
                prop: PropId::Lamp,
                x: x + lc * 12.5,
                z: z + ls * 12.5,
                rot: 0.0,
                scale: 1.0,
                seed: None,
                pal: 0,
            },
        );
    }
    push_struct(
        &mut structures,
        &mut n,
        StructureSpec {
            prop: PropId::Stall,
            x: x + 9.5,
            z: z - 4.5,
            rot: face_toward(x + 9.5, z - 4.5, x, z),
            scale: 1.0,
            seed: Some((0.2 + seed_off).rem_euclid(1.0)),
            pal: 0,
        },
    );
    push_struct(
        &mut structures,
        &mut n,
        StructureSpec {
            prop: PropId::Stall,
            x: x - 9.5,
            z: z - 4.5,
            rot: face_toward(x - 9.5, z - 4.5, x, z),
            scale: 1.0,
            seed: Some((0.8 + seed_off).rem_euclid(1.0)),
            pal: 0,
        },
    );
    push_struct(
        &mut structures,
        &mut n,
        StructureSpec {
            prop: PropId::Well,
            x: x - 6.5,
            z: z + 8.5,
            rot: 0.4,
            scale: 1.0,
            seed: None,
            pal: 0,
        },
    );
    push_struct(
        &mut structures,
        &mut n,
        StructureSpec {
            prop: PropId::Chest,
            x,
            z: z - 12.5,
            rot: 0.0,
            scale: 1.0,
            seed: None,
            pal: 0,
        },
    );
    // The endgame props (mmo.md §14.2, §14.3): the world tier statue and the rift obelisk.
    for (prop, dx) in [
        (PropId::TierStatue, -ENDGAME_PROP_DX),
        (PropId::RiftObelisk, ENDGAME_PROP_DX),
    ] {
        let (px, pz) = (x + dx, z + ENDGAME_PROP_DZ);
        push_struct(
            &mut structures,
            &mut n,
            StructureSpec {
                prop,
                x: px,
                z: pz,
                rot: face_toward(px, pz, x, z),
                scale: 1.0,
                seed: None,
                pal: 0,
            },
        );
    }
    (structures, n)
}

fn townsfolk(x: f32, z: f32, idxs: [u8; 4]) -> [SiteNpc; MAX_SITE_NPCS] {
    [
        SiteNpc {
            role: SiteNpcRole::Alchemist,
            x: x + 10.36,
            z: z - 4.91,
            name_idx: idxs[0],
        },
        SiteNpc {
            role: SiteNpcRole::Warden,
            x: x - 10.36,
            z: z - 4.91,
            name_idx: idxs[1],
        },
        SiteNpc {
            role: SiteNpcRole::Smith,
            x: x + 5.5,
            z: z + 9.5,
            name_idx: idxs[2],
        },
        SiteNpc {
            role: SiteNpcRole::Stash,
            x: x + 1.6,
            z: z - 10.6,
            name_idx: idxs[3],
        },
    ]
}

const FARM_SUITS: [BiomeId; 5] = [
    BiomeId::Meadow,
    BiomeId::Wheat,
    BiomeId::Amberwood,
    BiomeId::Birchwood,
    BiomeId::Grove,
];

const CAVE_BIOMES: [BiomeId; 7] = [
    BiomeId::Pinewood,
    BiomeId::Highland,
    BiomeId::Frost,
    BiomeId::Cinder,
    BiomeId::Capwood,
    BiomeId::Marsh,
    BiomeId::Shore,
];

#[inline]
fn dry(natural: f32) -> bool {
    natural > 1.6 && natural < 15.0
}

/// A zone spans `[k * 1024 - 512, k * 1024 + 512)`: a coordinate on its low edge moves [`EDGE_INSET`] inward,
/// past the gate band ([`GATE_INSET`](crate::zone::systems::zones::GATE_INSET)) and the door's reach.
fn edge_inset(v: f32) -> f32 {
    const EDGE_INSET: f32 = 24.0;
    let m = (v + 512.0).rem_euclid(ZONE_SIZE as f32);
    if m < 1.0 { v + EDGE_INSET } else { v }
}

pub fn build_site_at(i: i32, j: i32, seed: i32, natural: f32, biome: BiomeId) -> Option<Site> {
    let x = (i as f32) * ROAD_L;
    let z = (j as f32) * ROAD_L;

    let kind = if i == 0 && j == 0 {
        SiteKind::Town
    } else if market_at(i, j, seed) {
        SiteKind::Market
    } else if hash01(i, j, seed.wrapping_add(501)) < 0.82 {
        let farm_ok = FARM_SUITS.contains(&biome);
        let pool: [(SiteKind, f32, bool); 5] = [
            (SiteKind::Shrine, 3.0, true),
            (SiteKind::Camp, 2.0, true),
            (SiteKind::Ruin, 2.0, true),
            (SiteKind::Farm, 2.0, farm_ok),
            (SiteKind::Dungeon, 1.6, true),
        ];
        let mut total = 0.0_f32;
        for &(_, w, ok) in &pool {
            if ok {
                total += w;
            }
        }
        let mut roll = hash01(i, j, seed.wrapping_add(503)) * total;
        let mut picked = None;
        for &(k, w, ok) in &pool {
            if !ok {
                continue;
            }
            roll -= w;
            if roll <= 0.0 {
                picked = Some(k);
                break;
            }
        }
        picked?
    } else {
        return None;
    };

    // A dungeon door on a zone edge would sit under the gate to the next zone: step it inside.
    let (x, z) = if kind == SiteKind::Dungeon {
        (edge_inset(x), edge_inset(z))
    } else {
        (x, z)
    };

    let (root_idx, end_idx) = place_name_parts(i, j, seed);
    let rand = |k: i32| {
        hash01(
            i.wrapping_mul(7).wrapping_add(k),
            j.wrapping_mul(13).wrapping_sub(k),
            seed.wrapping_add(510).wrapping_add(k),
        )
    };

    let mut base = Site {
        kind,
        i,
        j,
        x,
        z,
        r: 0.0,
        fade: 0.0,
        h: natural,
        plaza: 0.0,
        clear: 0.0,
        safe: 0.0,
        ground: SiteGround::Cobble,
        waystone: false,
        town: false,
        den: false,
        delve: None,
        door: [x, z],
        biome,
        root_idx,
        end_idx,
        structure_count: 0,
        structures: [StructureSpec::default(); MAX_SITE_STRUCTURES],
        npc_count: 0,
        npcs: [SiteNpc::default(); MAX_SITE_NPCS],
    };

    match kind {
        SiteKind::Town => {
            let (structures, structure_count) = town_layout(x, z, 0.0);
            base.r = 26.0;
            base.fade = 22.0;
            base.h = 3.0;
            base.plaza = 13.5;
            base.clear = 27.0;
            base.safe = 30.0;
            base.waystone = true;
            base.town = true;
            base.structures = structures;
            base.structure_count = structure_count;
            base.npcs = townsfolk(x, z, [0, 1, 2, 3]);
            base.npc_count = 4;
            Some(base)
        }
        SiteKind::Market => {
            if !(natural > 0.9 && natural < 17.0) {
                return None;
            }
            let pick = |k: i32| {
                ((rand(40 + k) * FIRST_NAMES.len() as f32) as usize).min(FIRST_NAMES.len() - 1)
                    as u8
            };
            let (structures, structure_count) = town_layout(x, z, rand(1));
            base.r = 26.0;
            base.fade = 22.0;
            base.h = natural.max(1.6);
            base.plaza = 13.5;
            base.clear = 27.0;
            base.safe = 30.0;
            base.waystone = true;
            base.town = true;
            base.structures = structures;
            base.structure_count = structure_count;
            base.npcs = townsfolk(x, z, [pick(1), pick(2), pick(3), pick(4)]);
            base.npc_count = 4;
            Some(base)
        }
        SiteKind::Shrine => {
            if !dry(natural) {
                return None;
            }
            push_struct(
                &mut base.structures,
                &mut base.structure_count,
                StructureSpec {
                    prop: PropId::Waystone,
                    x,
                    z,
                    rot: rand(1) * 6.28,
                    scale: 1.0,
                    seed: None,
                    pal: 0,
                },
            );
            for k in 0..4_i32 {
                if rand(10 + k) < 0.2 {
                    continue;
                }
                let a = (45 + k * 90) as f32 * (PI / 180.0);
                let (sa, ca) = sin_cos(a);
                let sx = x + ca * 7.2;
                let sz = z + sa * 7.2;
                push_struct(
                    &mut base.structures,
                    &mut base.structure_count,
                    StructureSpec {
                        prop: PropId::Stone,
                        x: sx,
                        z: sz,
                        rot: face_toward(sx, sz, x, z),
                        scale: 1.0,
                        seed: Some(rand(20 + k)),
                        pal: 0,
                    },
                );
            }
            push_struct(
                &mut base.structures,
                &mut base.structure_count,
                StructureSpec {
                    prop: PropId::Signpost,
                    x: x + 6.4,
                    z: z + 1.6,
                    rot: rand(2) * 6.28,
                    scale: 1.0,
                    seed: None,
                    pal: 0,
                },
            );
            base.r = 9.5;
            base.fade = 10.0;
            base.plaza = 4.6;
            base.clear = 10.5;
            base.waystone = true;
            Some(base)
        }
        SiteKind::Camp => {
            if !dry(natural) {
                return None;
            }
            push_struct(
                &mut base.structures,
                &mut base.structure_count,
                StructureSpec {
                    prop: PropId::Campfire,
                    x,
                    z,
                    rot: rand(1) * 6.28,
                    scale: 1.0,
                    seed: None,
                    pal: 0,
                },
            );
            let corners: [[f32; 2]; 4] = [[6.0, 6.0], [-6.0, 6.0], [6.0, -6.0], [-6.0, -6.0]];
            let skip = ((rand(2) * 4.0) as usize).min(3);
            for (k, &[dx, dz]) in corners.iter().enumerate() {
                let ki = k as i32;
                if k == skip {
                    push_struct(
                        &mut base.structures,
                        &mut base.structure_count,
                        StructureSpec {
                            prop: PropId::Stump,
                            x: x + dx * 0.9,
                            z: z + dz * 0.9,
                            rot: rand(30 + ki) * 6.28,
                            scale: 1.0,
                            seed: Some(rand(40 + ki)),
                            pal: 0,
                        },
                    );
                } else {
                    push_struct(
                        &mut base.structures,
                        &mut base.structure_count,
                        StructureSpec {
                            prop: PropId::Tent,
                            x: x + dx,
                            z: z + dz,
                            rot: face_toward(x + dx, z + dz, x, z) + PI * 0.5,
                            scale: 1.0,
                            seed: Some(rand(20 + ki)),
                            pal: 0,
                        },
                    );
                }
            }
            push_struct(
                &mut base.structures,
                &mut base.structure_count,
                StructureSpec {
                    prop: PropId::Signpost,
                    x: x + 1.6,
                    z: z + 6.6,
                    rot: rand(3) * 6.28,
                    scale: 1.0,
                    seed: None,
                    pal: 0,
                },
            );
            let [nx, nz] = corners[skip];
            base.r = 11.0;
            base.fade = 9.0;
            base.plaza = 3.2;
            base.ground = SiteGround::Dirt;
            base.clear = 12.0;
            base.safe = 14.0;
            base.npcs[0] = SiteNpc {
                role: SiteNpcRole::Tinker,
                x: x + nx * 0.45,
                z: z + nz * 0.45,
                name_idx: 0,
            };
            base.npc_count = 1;
            Some(base)
        }
        SiteKind::Ruin => {
            if !dry(natural) {
                return None;
            }
            push_struct(
                &mut base.structures,
                &mut base.structure_count,
                StructureSpec {
                    prop: PropId::Cairn,
                    x,
                    z,
                    rot: rand(1) * 6.28,
                    scale: 1.3,
                    seed: None,
                    pal: 0,
                },
            );
            for k in 0..8_i32 {
                if rand(10 + k) < 0.3 {
                    continue;
                }
                let a = (22.5 + (k as f32) * 45.0) * (PI / 180.0);
                let (sa, ca) = sin_cos(a);
                push_struct(
                    &mut base.structures,
                    &mut base.structure_count,
                    StructureSpec {
                        prop: PropId::Pillar,
                        x: x + ca * 7.0,
                        z: z + sa * 7.0,
                        rot: rand(20 + k) * 6.28,
                        scale: 1.0,
                        seed: Some(rand(30 + k)),
                        pal: 0,
                    },
                );
            }
            base.r = 10.5;
            base.fade = 10.0;
            base.plaza = 8.6;
            base.clear = 12.0;
            base.den = true;
            Some(base)
        }
        SiteKind::Farm => {
            if !dry(natural) || natural > 9.0 {
                return None;
            }
            let flip = if rand(1) < 0.5 { 1.0_f32 } else { -1.0_f32 };
            let at = |dx: f32, dz: f32| (x + dx * flip, z + dz);
            let (hx, hz) = at(-7.0, -7.0);
            let (wx, wz) = at(8.0, -8.0);
            let (scx, scz) = at(-8.0, 7.0);
            let (spx, spz) = at(2.2, 6.4);
            push_struct(
                &mut base.structures,
                &mut base.structure_count,
                StructureSpec {
                    prop: PropId::House,
                    x: hx,
                    z: hz,
                    rot: face_toward(hx, hz, x, z),
                    scale: 1.0,
                    seed: Some(rand(2)),
                    pal: 0,
                },
            );
            push_struct(
                &mut base.structures,
                &mut base.structure_count,
                StructureSpec {
                    prop: PropId::Windmill,
                    x: wx,
                    z: wz,
                    rot: face_toward(wx, wz, x, z),
                    scale: 1.0,
                    seed: Some(rand(3)),
                    pal: 0,
                },
            );
            push_struct(
                &mut base.structures,
                &mut base.structure_count,
                StructureSpec {
                    prop: PropId::Scarecrow,
                    x: scx,
                    z: scz,
                    rot: rand(4) * 6.28,
                    scale: 1.0,
                    seed: Some(rand(5)),
                    pal: 0,
                },
            );
            push_struct(
                &mut base.structures,
                &mut base.structure_count,
                StructureSpec {
                    prop: PropId::Signpost,
                    x: spx,
                    z: spz,
                    rot: rand(6) * 6.28,
                    scale: 1.0,
                    seed: None,
                    pal: 0,
                },
            );
            let hay_offsets: [[f32; 2]; 3] = [[6.5, 6.0], [10.5, 10.0], [6.0, 10.5]];
            for (k, &[dx, dz]) in hay_offsets.iter().enumerate() {
                let ki = k as i32;
                let (px, pz) = at(dx, dz);
                push_struct(
                    &mut base.structures,
                    &mut base.structure_count,
                    StructureSpec {
                        prop: PropId::Haystack,
                        x: px,
                        z: pz,
                        rot: rand(10 + ki) * 6.28,
                        scale: 0.85 + 0.3 * rand(30 + ki),
                        seed: Some(rand(20 + ki)),
                        pal: 0,
                    },
                );
            }
            base.r = 13.0;
            base.fade = 10.0;
            base.plaza = 5.0;
            base.ground = SiteGround::Dirt;
            base.clear = 14.5;
            base.safe = 16.0;
            Some(base)
        }
        SiteKind::Dungeon => {
            if !dry(natural) {
                return None;
            }
            let cave = CAVE_BIOMES.contains(&biome);
            let stone_prop = if cave { PropId::Rock } else { PropId::Stone };
            push_struct(
                &mut base.structures,
                &mut base.structure_count,
                StructureSpec {
                    prop: PropId::Delve,
                    x,
                    z,
                    rot: 0.0,
                    scale: 1.0,
                    seed: Some(rand(1)),
                    pal: u8::from(cave),
                },
            );
            push_struct(
                &mut base.structures,
                &mut base.structure_count,
                StructureSpec {
                    prop: PropId::Signpost,
                    x: x + 5.2,
                    z: z + 4.4,
                    rot: rand(2) * 6.28,
                    scale: 1.0,
                    seed: None,
                    pal: 0,
                },
            );
            push_struct(
                &mut base.structures,
                &mut base.structure_count,
                StructureSpec {
                    prop: stone_prop,
                    x: x - 6.0,
                    z: z - 3.0,
                    rot: rand(3) * 6.28,
                    scale: 0.8,
                    seed: Some(rand(4)),
                    pal: 0,
                },
            );
            push_struct(
                &mut base.structures,
                &mut base.structure_count,
                StructureSpec {
                    prop: stone_prop,
                    x: x + 6.5,
                    z: z - 2.5,
                    rot: rand(5) * 6.28,
                    scale: 0.7,
                    seed: Some(rand(6)),
                    pal: 0,
                },
            );
            base.r = 9.0;
            base.fade = 9.0;
            base.plaza = 4.5;
            base.ground = SiteGround::Dirt;
            base.clear = 10.5;
            base.delve = Some(if cave {
                DelveKind::Cave
            } else {
                DelveKind::Crypt
            });
            base.door = [x, z + 2.1];
            Some(base)
        }
    }
}
