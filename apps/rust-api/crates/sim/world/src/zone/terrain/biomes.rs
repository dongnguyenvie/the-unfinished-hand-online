// Ported from Brushwild (MIT) src/world/biomes.js — see THIRD_PARTY_NOTICES.md

use rb_sim_math::exp;

use super::noise::smoothstep;
use super::props::PropId;

/// Biome indices in the exact registration order of `src/world/biomes.js` (`0..15`).
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BiomeId {
    Meadow = 0,
    Grove = 1,
    Pinewood = 2,
    Amberwood = 3,
    Shore = 4,
    Highland = 5,
    Wheat = 6,
    Marsh = 7,
    Frost = 8,
    Heath = 9,
    Capwood = 10,
    Birchwood = 11,
    Cinder = 12,
    Crypt = 13,
    Cave = 14,
}

pub const BIOME_COUNT: usize = 15;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Climate {
    pub elev: f32,
    pub temp: f32,
    pub moist: f32,
    pub magic: f32,
    pub wild: f32,
    pub far: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BiomePropRule {
    pub prop: PropId,
    pub lo: f32,
    pub hi: f32,
    pub pal: Option<u8>,
}

impl BiomePropRule {
    const fn new(prop: PropId, lo: f32, hi: f32) -> Self {
        Self {
            prop,
            lo,
            hi,
            pal: None,
        }
    }

    const fn pal(prop: PropId, lo: f32, hi: f32, pal: u8) -> Self {
        Self {
            prop,
            lo,
            hi,
            pal: Some(pal),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BiomeDef {
    pub id: BiomeId,
    pub key: &'static str,
    pub name: &'static str,
    pub hidden: bool,
    pub ground: [f32; 3],
    pub ground2: [f32; 3],
    pub rock: [f32; 3],
    pub grass: f32,
    pub sand: f32,
    pub flowers: f32,
    pub snow: f32,
    pub leaf: &'static [u8],
    pub props: &'static [BiomePropRule],
    pub monsters: &'static [(&'static str, u8)],
    pub particles: &'static str,
}

pub const LEAF_PALETTE: [[f32; 3]; 12] = [
    [0.455, 0.659, 0.353],
    [0.910, 0.643, 0.188],
    [0.910, 0.588, 0.588],
    [0.330, 0.533, 0.463],
    [0.588, 0.698, 0.471],
    [0.878, 0.361, 0.275],
    [0.957, 0.804, 0.376],
    [0.376, 0.620, 0.502],
    [0.700, 0.790, 0.470],
    [0.530, 0.650, 0.510],
    [0.800, 0.520, 0.560],
    [0.600, 0.730, 0.740],
];

const MEADOW_PROPS: [BiomePropRule; 5] = [
    BiomePropRule::new(PropId::Tree, 0.02, 0.5),
    BiomePropRule::new(PropId::Birch, 0.006, 0.08),
    BiomePropRule::pal(PropId::Bush, 0.03, 0.1, 0),
    BiomePropRule::new(PropId::Rock, 0.012, 0.02),
    BiomePropRule::new(PropId::Stump, 0.004, 0.02),
];
const GROVE_PROPS: [BiomePropRule; 4] = [
    BiomePropRule::new(PropId::Tree, 0.1, 0.55),
    BiomePropRule::pal(PropId::Birch, 0.02, 0.06, 8),
    BiomePropRule::pal(PropId::Bush, 0.04, 0.1, 2),
    BiomePropRule::new(PropId::Rock, 0.01, 0.02),
];
const PINEWOOD_PROPS: [BiomePropRule; 6] = [
    BiomePropRule::pal(PropId::Pine, 0.2, 0.75, 3),
    BiomePropRule::new(PropId::Rock, 0.03, 0.03),
    BiomePropRule::pal(PropId::Bush, 0.02, 0.05, 7),
    BiomePropRule::new(PropId::Mushroom, 0.01, 0.03),
    BiomePropRule::new(PropId::Stump, 0.01, 0.03),
    BiomePropRule::new(PropId::Deadtree, 0.005, 0.02),
];
const AMBERWOOD_PROPS: [BiomePropRule; 5] = [
    BiomePropRule::new(PropId::Tree, 0.07, 0.6),
    BiomePropRule::pal(PropId::Bush, 0.03, 0.08, 1),
    BiomePropRule::new(PropId::Rock, 0.02, 0.02),
    BiomePropRule::new(PropId::Stump, 0.01, 0.02),
    BiomePropRule::new(PropId::Deadtree, 0.004, 0.01),
];
const SHORE_PROPS: [BiomePropRule; 4] = [
    BiomePropRule::pal(PropId::Palm, 0.05, 0.1, 7),
    BiomePropRule::new(PropId::Rock, 0.03, 0.03),
    BiomePropRule::pal(PropId::Bush, 0.01, 0.02, 7),
    BiomePropRule::new(PropId::Reeds, 0.01, 0.02),
];
const HIGHLAND_PROPS: [BiomePropRule; 4] = [
    BiomePropRule::new(PropId::Rock, 0.10, 0.12),
    BiomePropRule::pal(PropId::Pine, 0.04, 0.18, 3),
    BiomePropRule::new(PropId::Crystal, 0.012, 0.012),
    BiomePropRule::new(PropId::Cairn, 0.012, 0.012),
];
const WHEAT_PROPS: [BiomePropRule; 5] = [
    BiomePropRule::new(PropId::Haystack, 0.035, 0.05),
    BiomePropRule::new(PropId::Fence, 0.03, 0.03),
    BiomePropRule::new(PropId::Tree, 0.012, 0.1),
    BiomePropRule::new(PropId::Scarecrow, 0.006, 0.006),
    BiomePropRule::pal(PropId::Bush, 0.01, 0.03, 6),
];
const MARSH_PROPS: [BiomePropRule; 6] = [
    BiomePropRule::new(PropId::Reeds, 0.16, 0.2),
    BiomePropRule::new(PropId::Willow, 0.05, 0.3),
    BiomePropRule::new(PropId::Deadtree, 0.02, 0.04),
    BiomePropRule::new(PropId::Mushroom, 0.02, 0.04),
    BiomePropRule::pal(PropId::Bush, 0.02, 0.05, 9),
    BiomePropRule::new(PropId::Stump, 0.01, 0.02),
];
const FROST_PROPS: [BiomePropRule; 5] = [
    BiomePropRule::pal(PropId::Pine, 0.1, 0.5, 11),
    BiomePropRule::new(PropId::Deadtree, 0.02, 0.04),
    BiomePropRule::new(PropId::Rock, 0.03, 0.03),
    BiomePropRule::new(PropId::Crystal, 0.012, 0.02),
    BiomePropRule::new(PropId::Stump, 0.005, 0.02),
];
const HEATH_PROPS: [BiomePropRule; 6] = [
    BiomePropRule::pal(PropId::Bush, 0.12, 0.2, 10),
    BiomePropRule::new(PropId::Stone, 0.01, 0.01),
    BiomePropRule::new(PropId::Cairn, 0.012, 0.012),
    BiomePropRule::new(PropId::Rock, 0.03, 0.03),
    BiomePropRule::pal(PropId::Birch, 0.01, 0.12, 8),
    BiomePropRule::new(PropId::Deadtree, 0.005, 0.01),
];
const CAPWOOD_PROPS: [BiomePropRule; 5] = [
    BiomePropRule::new(PropId::Bigcap, 0.12, 0.6),
    BiomePropRule::new(PropId::Mushroom, 0.06, 0.1),
    BiomePropRule::new(PropId::Stump, 0.02, 0.03),
    BiomePropRule::pal(PropId::Bush, 0.02, 0.04, 7),
    BiomePropRule::new(PropId::Rock, 0.015, 0.02),
];
const BIRCHWOOD_PROPS: [BiomePropRule; 5] = [
    BiomePropRule::new(PropId::Birch, 0.12, 0.7),
    BiomePropRule::pal(PropId::Bush, 0.03, 0.06, 8),
    BiomePropRule::new(PropId::Rock, 0.012, 0.02),
    BiomePropRule::new(PropId::Stump, 0.01, 0.02),
    BiomePropRule::new(PropId::Mushroom, 0.006, 0.02),
];
const CINDER_PROPS: [BiomePropRule; 5] = [
    BiomePropRule::new(PropId::Deadtree, 0.08, 0.2),
    BiomePropRule::new(PropId::Rock, 0.08, 0.1),
    BiomePropRule::new(PropId::Campfire, 0.012, 0.012),
    BiomePropRule::new(PropId::Cairn, 0.02, 0.02),
    BiomePropRule::new(PropId::Crystal, 0.006, 0.01),
];

pub const BIOMES: [BiomeDef; BIOME_COUNT] = [
    BiomeDef {
        id: BiomeId::Meadow,
        key: "meadow",
        name: "Larkmeadow",
        hidden: false,
        ground: [0.455, 0.659, 0.353],
        ground2: [0.588, 0.698, 0.471],
        rock: [0.588, 0.557, 0.518],
        grass: 1.0,
        sand: 0.0,
        flowers: 0.8,
        snow: 0.0,
        leaf: &[0, 4, 6],
        props: &MEADOW_PROPS,
        monsters: &[("sproutling", 6), ("puffcap", 3), ("bristlehog", 2)],
        particles: "pollen",
    },
    BiomeDef {
        id: BiomeId::Grove,
        key: "grove",
        name: "Petalwood",
        hidden: false,
        ground: [0.50, 0.68, 0.42],
        ground2: [0.62, 0.72, 0.50],
        rock: [0.82, 0.64, 0.59],
        grass: 1.0,
        sand: 0.0,
        flowers: 1.0,
        snow: 0.0,
        leaf: &[2, 2, 10, 4],
        props: &GROVE_PROPS,
        monsters: &[("wisp", 4), ("sproutling", 3), ("puffcap", 3)],
        particles: "petals",
    },
    BiomeDef {
        id: BiomeId::Pinewood,
        key: "pinewood",
        name: "Deepfir",
        hidden: false,
        ground: [0.455, 0.612, 0.541],
        ground2: [0.44, 0.58, 0.40],
        rock: [0.50, 0.52, 0.56],
        grass: 0.55,
        sand: 0.0,
        flowers: 0.15,
        snow: 0.0,
        leaf: &[3, 3, 7],
        props: &PINEWOOD_PROPS,
        monsters: &[("bristlehog", 5), ("puffcap", 4), ("wisp", 2)],
        particles: "pollen",
    },
    BiomeDef {
        id: BiomeId::Amberwood,
        key: "amberwood",
        name: "Amberwood",
        hidden: false,
        ground: [0.86, 0.76, 0.46],
        ground2: [0.69, 0.72, 0.45],
        rock: [0.69, 0.50, 0.33],
        grass: 0.85,
        sand: 0.0,
        flowers: 0.3,
        snow: 0.0,
        leaf: &[1, 5, 6],
        props: &AMBERWOOD_PROPS,
        monsters: &[("bristlehog", 5), ("sproutling", 3), ("cragling", 2)],
        particles: "leaves",
    },
    BiomeDef {
        id: BiomeId::Shore,
        key: "shore",
        name: "Saltreach",
        hidden: false,
        ground: [0.886, 0.737, 0.510],
        ground2: [0.92, 0.82, 0.62],
        rock: [0.588, 0.557, 0.518],
        grass: 0.0,
        sand: 1.0,
        flowers: 0.0,
        snow: 0.0,
        leaf: &[7],
        props: &SHORE_PROPS,
        monsters: &[("shellsnap", 6), ("sproutling", 1)],
        particles: "pollen",
    },
    BiomeDef {
        id: BiomeId::Highland,
        key: "highland",
        name: "Skyfell",
        hidden: false,
        ground: [0.59, 0.66, 0.50],
        ground2: [0.588, 0.557, 0.518],
        rock: [0.52, 0.54, 0.60],
        grass: 0.5,
        sand: 0.0,
        flowers: 0.1,
        snow: 0.0,
        leaf: &[3],
        props: &HIGHLAND_PROPS,
        monsters: &[("cragling", 6), ("wisp", 2)],
        particles: "snow",
    },
    BiomeDef {
        id: BiomeId::Wheat,
        key: "wheat",
        name: "Strawmere",
        hidden: false,
        ground: [0.93, 0.80, 0.42],
        ground2: [0.88, 0.70, 0.34],
        rock: [0.69, 0.50, 0.33],
        grass: 0.9,
        sand: 0.0,
        flowers: 0.35,
        snow: 0.0,
        leaf: &[0, 6],
        props: &WHEAT_PROPS,
        monsters: &[("sproutling", 5), ("bristlehog", 4), ("puffcap", 1)],
        particles: "pollen",
    },
    BiomeDef {
        id: BiomeId::Marsh,
        key: "marsh",
        name: "Reedmarsh",
        hidden: false,
        ground: [0.50, 0.63, 0.50],
        ground2: [0.60, 0.66, 0.44],
        rock: [0.50, 0.52, 0.50],
        grass: 0.8,
        sand: 0.0,
        flowers: 0.2,
        snow: 0.0,
        leaf: &[9, 9, 7],
        props: &MARSH_PROPS,
        monsters: &[("shellsnap", 4), ("wisp", 3), ("puffcap", 3)],
        particles: "fireflies",
    },
    BiomeDef {
        id: BiomeId::Frost,
        key: "frost",
        name: "Hoarwood",
        hidden: false,
        ground: [0.72, 0.80, 0.86],
        ground2: [0.62, 0.72, 0.80],
        rock: [0.52, 0.56, 0.66],
        grass: 0.1,
        sand: 0.0,
        flowers: 0.0,
        snow: 0.92,
        leaf: &[11, 3],
        props: &FROST_PROPS,
        monsters: &[("cragling", 4), ("wisp", 3), ("bristlehog", 3)],
        particles: "snow",
    },
    BiomeDef {
        id: BiomeId::Heath,
        key: "heath",
        name: "Roseheath",
        hidden: false,
        ground: [0.78, 0.60, 0.62],
        ground2: [0.62, 0.68, 0.50],
        rock: [0.60, 0.56, 0.58],
        grass: 0.75,
        sand: 0.0,
        flowers: 0.6,
        snow: 0.0,
        leaf: &[10, 8],
        props: &HEATH_PROPS,
        monsters: &[("wisp", 4), ("sproutling", 3), ("bristlehog", 3)],
        particles: "petals",
    },
    BiomeDef {
        id: BiomeId::Capwood,
        key: "capwood",
        name: "Capwood",
        hidden: false,
        ground: [0.42, 0.56, 0.56],
        ground2: [0.50, 0.58, 0.46],
        rock: [0.46, 0.50, 0.58],
        grass: 0.6,
        sand: 0.0,
        flowers: 0.1,
        snow: 0.0,
        leaf: &[7, 3],
        props: &CAPWOOD_PROPS,
        monsters: &[("puffcap", 7), ("sproutling", 2), ("wisp", 2)],
        particles: "fireflies",
    },
    BiomeDef {
        id: BiomeId::Birchwood,
        key: "birchwood",
        name: "Silverbirch",
        hidden: false,
        ground: [0.66, 0.76, 0.50],
        ground2: [0.74, 0.78, 0.52],
        rock: [0.62, 0.60, 0.58],
        grass: 1.0,
        sand: 0.0,
        flowers: 0.7,
        snow: 0.0,
        leaf: &[8, 6, 0],
        props: &BIRCHWOOD_PROPS,
        monsters: &[("sproutling", 5), ("puffcap", 3), ("wisp", 2)],
        particles: "leaves",
    },
    BiomeDef {
        id: BiomeId::Cinder,
        key: "cinder",
        name: "Cinderfell",
        hidden: false,
        ground: [0.50, 0.42, 0.42],
        ground2: [0.62, 0.46, 0.38],
        rock: [0.34, 0.33, 0.38],
        grass: 0.2,
        sand: 0.0,
        flowers: 0.0,
        snow: 0.0,
        leaf: &[5, 1],
        props: &CINDER_PROPS,
        monsters: &[("cragling", 6), ("wisp", 3), ("bristlehog", 2)],
        particles: "leaves",
    },
    BiomeDef {
        id: BiomeId::Crypt,
        key: "crypt",
        name: "Crypt",
        hidden: true,
        ground: [0.70, 0.65, 0.58],
        ground2: [0.62, 0.59, 0.54],
        rock: [0.56, 0.53, 0.50],
        grass: 0.0,
        sand: 0.0,
        flowers: 0.0,
        snow: 0.0,
        leaf: &[0],
        props: &[],
        monsters: &[("sproutling", 1)],
        particles: "dust",
    },
    BiomeDef {
        id: BiomeId::Cave,
        key: "cave",
        name: "Cavern",
        hidden: true,
        ground: [0.62, 0.54, 0.44],
        ground2: [0.55, 0.50, 0.43],
        rock: [0.50, 0.48, 0.46],
        grass: 0.0,
        sand: 0.3,
        flowers: 0.0,
        snow: 0.0,
        leaf: &[0],
        props: &[],
        monsters: &[("sproutling", 1)],
        particles: "dust",
    },
];

impl BiomeId {
    #[inline]
    pub const fn def(self) -> &'static BiomeDef {
        &BIOMES[self as usize]
    }

    pub const fn from_index(idx: u8) -> Option<Self> {
        if (idx as usize) < BIOME_COUNT {
            Some(BIOMES[idx as usize].id)
        } else {
            None
        }
    }
}

#[inline]
fn band(v: f32, lo: f32, hi: f32, soft: f32) -> f32 {
    smoothstep(lo - soft, lo + soft, v) * (1.0 - smoothstep(hi - soft, hi + soft, v))
}

pub fn biome_score(id: BiomeId, c: &Climate) -> f32 {
    match id {
        BiomeId::Meadow => 0.62,
        BiomeId::Grove => 0.5 + (c.magic - 0.66) * 4.5,
        BiomeId::Pinewood => {
            0.5 + (0.4 - c.temp) * 4.0 + (c.moist - 0.5) * 1.5 + smoothstep(8.0, 13.0, c.elev) * 0.5
        }
        BiomeId::Amberwood => 0.5 + (c.temp - 0.66) * 3.2 + (0.5 - c.moist) * 1.0,
        BiomeId::Shore => {
            0.5 + ((1.15 - c.elev) * 1.8).min(0.9) - smoothstep(0.66, 0.8, c.moist) * c.far * 0.9
        }
        BiomeId::Highland => 0.5 + (c.elev - 15.0) * 0.35,
        BiomeId::Wheat => {
            0.5 + band(c.temp, 0.46, 0.66, 0.08)
                * band(c.moist, 0.3, 0.56, 0.08)
                * band(c.wild, 0.0, 0.42, 0.08)
                * c.far
                * 0.6
                - smoothstep(6.0, 10.0, c.elev)
        }
        BiomeId::Marsh => {
            0.5 + smoothstep(0.66, 0.8, c.moist)
                * (1.0 - smoothstep(3.5, 7.0, c.elev))
                * c.far
                * 1.1
        }
        BiomeId::Frost => 0.5 + smoothstep(0.3, 0.16, c.temp) * c.far * 0.9,
        BiomeId::Heath => {
            0.5 + band(c.wild, 0.58, 0.8, 0.08) * band(c.temp, 0.3, 0.7, 0.1) * c.far * 0.6
                - smoothstep(0.62, 0.75, c.moist) * 0.3
        }
        BiomeId::Capwood => {
            0.5 + smoothstep(0.34, 0.2, c.magic) * smoothstep(0.42, 0.6, c.moist) * c.far * 0.9
        }
        BiomeId::Birchwood => {
            0.5 + band(c.temp, 0.28, 0.46, 0.08)
                * band(c.moist, 0.34, 0.6, 0.08)
                * band(c.magic, 0.36, 0.6, 0.08)
                * c.far
                * 0.5
        }
        BiomeId::Cinder => {
            0.5 + smoothstep(0.76, 0.9, c.wild) * smoothstep(0.4, 0.6, c.temp) * c.far * 1.2
        }
        BiomeId::Crypt | BiomeId::Cave => -10.0,
    }
}

/// Softmax over biome scores (`temperature = 1/9`), returning the dominant biome id and writing
/// normalized weights into `weights`.
pub fn biome_weights(c: &Climate, weights: &mut [f32; BIOME_COUNT]) -> BiomeId {
    let mut best = 0_usize;
    let mut best_score = -1.0e9_f32;
    for i in 0..BIOME_COUNT {
        let s = biome_score(BIOMES[i].id, c);
        weights[i] = s;
        if s > best_score {
            best_score = s;
            best = i;
        }
    }
    let mut sum = 0.0_f32;
    for w in weights.iter_mut() {
        let e = exp((9.0 * (*w - best_score)).max(-30.0));
        *w = e;
        sum += e;
    }
    if sum > 0.0 {
        let inv = 1.0 / sum;
        for w in weights.iter_mut() {
            *w *= inv;
        }
    }
    BIOMES[best].id
}
