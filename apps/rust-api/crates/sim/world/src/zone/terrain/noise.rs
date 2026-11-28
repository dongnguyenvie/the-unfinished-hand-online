// Ported from Brushwild (MIT) src/core/math.js, src/core/rng.js — see THIRD_PARTY_NOTICES.md

use rb_sim_math::{clampf, sqrt};
use rb_sim_rng::hash_int;

const GX: [f32; 8] = [1.0, -1.0, 1.0, -1.0, 1.4142, -1.4142, 0.0, 0.0];
const GY: [f32; 8] = [1.0, 1.0, -1.0, -1.0, 0.0, 0.0, 1.4142, -1.4142];

#[inline]
pub fn saturate(v: f32) -> f32 {
    clampf(v, 0.0, 1.0)
}

#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Hermite smoothstep matching `src/core/math.js` (supports inverted `a > b` edges as used by
/// `frost`, `capwood` and beach wetness).
#[inline]
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let denom = b - a;
    if denom == 0.0 {
        return 0.0;
    }
    let t = saturate((x - a) / denom);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn hypot2(dx: f32, dz: f32) -> f32 {
    sqrt(dx * dx + dz * dz)
}

/// JavaScript `Math.round(v)` (`floor(v + 0.5)`, so `-0.5` rounds to `0.0`).
#[inline]
pub fn js_round(v: f32) -> f32 {
    let fl = v.floor();
    if v - fl >= 0.5 { fl + 1.0 } else { fl }
}

/// Truncating float-to-byte conversion matching JavaScript `Uint8Array` assignment (`ToUint8`).
#[inline]
pub fn to_u8(v: f32) -> u8 {
    if v <= 0.0 || v.is_nan() {
        0
    } else if v >= 255.0 {
        255
    } else {
        v as u8
    }
}

/// 2D Perlin-style gradient noise (`procedural-rpg` `noise2`).
pub fn noise2(x: f32, y: f32, seed: i32) -> f32 {
    let xi_f = x.floor();
    let yi_f = y.floor();
    let xi = xi_f as i32;
    let yi = yi_f as i32;
    let xf = x - xi_f;
    let yf = y - yi_f;
    let u = xf * xf * xf * (xf * (xf * 6.0 - 15.0) + 10.0);
    let v = yf * yf * yf * (yf * (yf * 6.0 - 15.0) + 10.0);
    let h00 = (hash_int(xi, yi, seed) & 7) as usize;
    let h10 = (hash_int(xi.wrapping_add(1), yi, seed) & 7) as usize;
    let h01 = (hash_int(xi, yi.wrapping_add(1), seed) & 7) as usize;
    let h11 = (hash_int(xi.wrapping_add(1), yi.wrapping_add(1), seed) & 7) as usize;
    let n00 = GX[h00] * xf + GY[h00] * yf;
    let n10 = GX[h10] * (xf - 1.0) + GY[h10] * yf;
    let n01 = GX[h01] * xf + GY[h01] * (yf - 1.0);
    let n11 = GX[h11] * (xf - 1.0) + GY[h11] * (yf - 1.0);
    let a = n00 + (n10 - n00) * u;
    let b = n01 + (n11 - n01) * u;
    a + (b - a) * v
}

/// Fractional Brownian motion (`procedural-rpg` `fbm2`, default `lacunarity = 2.03`, `gain = 0.5`).
pub fn fbm2(x: f32, y: f32, octaves: u32, seed: i32) -> f32 {
    fbm2_with(x, y, octaves, seed, 2.03, 0.5)
}

pub fn fbm2_with(
    mut x: f32,
    mut y: f32,
    octaves: u32,
    seed: i32,
    lacunarity: f32,
    gain: f32,
) -> f32 {
    let mut amp = 1.0_f32;
    let mut sum = 0.0_f32;
    let mut norm = 0.0_f32;
    for i in 0..octaves {
        sum += amp * noise2(x, y, seed.wrapping_add((i as i32).wrapping_mul(131)));
        norm += amp;
        x *= lacunarity;
        y *= lacunarity;
        amp *= gain;
    }
    if norm > 0.0 { sum / norm } else { 0.0 }
}

/// Ridged multifractal noise (`procedural-rpg` `ridged2`).
pub fn ridged2(mut x: f32, mut y: f32, octaves: u32, seed: i32) -> f32 {
    let mut amp = 1.0_f32;
    let mut sum = 0.0_f32;
    let mut norm = 0.0_f32;
    let mut prev = 1.0_f32;
    for i in 0..octaves {
        let mut n = 1.0 - noise2(x, y, seed.wrapping_add((i as i32).wrapping_mul(71))).abs();
        n *= n;
        sum += n * amp * prev;
        norm += amp;
        prev = n;
        x *= 2.1;
        y *= 2.1;
        amp *= 0.5;
    }
    if norm > 0.0 { sum / norm } else { 0.0 }
}
