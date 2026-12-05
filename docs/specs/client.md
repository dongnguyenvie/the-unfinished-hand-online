# Client design spec: M1, M2, M2b, M3

Implementation-ready design for the client side of `docs/web-game-boilerplate.md` (v4): the shared sim
crates, `bins/wasm`, `@repo/contract`, `@repo/engine`, both renderers, the HUD and `pnpm gen renderer`.
Read `docs/worker-rules.md` first. Deviations from v4 are listed in §0.3 and logged in `docs/decisions.md`.

> **The arena shooter is gone** (`docs/decisions.md`, "Arena shooter removed"). The arena world (`ArenaMap`, pillars,
> projectiles, bots, decorations), `Sim`/`NetSim`, the arena HUD and camera, `apps/web/e2e` and the single-player
> boot described below no longer exist; the game is the MMO at `/play` (`docs/specs/mmo.md`). What still holds: the
> sim rules and lints (§0.2, allocation), the render contract and its codegen, the engine's tiers A, B and D, the
> frame transport, the clock and `RendererAdapter`. Read the rest as the history of those pieces.

- **Scope rows.** M1 = sim contract, codegen, world (arena + 50k decorations), lints. M2 = `bins/wasm`,
  engine tier A + 4-slot ring, renderer-three, web wiring. **M2b** = renderer-pixi and
  `pnpm gen renderer --keep` (worker rules: both renderers ship; v4 puts pixi in M9, this run pulls it
  forward). M3 = tier B, tier D, interpolation by `sim_time`, hidden tab, HUD.
- **Out of scope:** netcode (`rb_sim_netcode`), server crates, WebGPU storage-buffer path (M8), GPU-side prev
  (M8), checkpoint/save codec (M7/M10), tier C, gamepad (M9; the action map is ready for it). Touch was added later (§9.5).
- **Chunks** are in §13 (numbered, one PR-sized task each, with a suggested model and effort). Test and bench
  tickets are in §14. Implementation chunks write no tests and run no benches (worker rules).

---

## 0. Global rules for every chunk

### 0.1 Done

`pnpm check` green + builds: `cargo build` of touched crates, the wasm build once `bins/wasm` exists
(`pnpm --filter rust-api build:wasm`), `pnpm --filter web build`. Small compile-only checks are fine. No
`cargo test`, no Playwright, no benches.

### 0.2 Allocation and perf rules (apply everywhere below)

| Rule | Rust (sim, bins/wasm) | TS (engine, renderers, web) |
|---|---|---|
| Allocate | only in constructors (`World::new`, `Sim::new`, `init()`); every `Vec` gets its final capacity there | only in `init`/`create*`/`resize`; typed arrays, views, subarrays, scratch objects are made once |
| Hot path (tick, snapshot write, frame) | no `Vec::push` past capacity, no `Box`, no `String`, no `format!`, no iterator that collects | no `new`, no closures created per frame, no array/object literals, no `subarray()`, no `toString`/template strings, no `Array.prototype.map/filter`, no `for…of` over arrays (iterator objects), no destructuring of arrays |
| Iteration | index loops or `iter().zip()` over slices; `u32` stored, `usize` only as a local index | plain `for (let i = 0; i < n; i++)` |
| Errors in hot path | counters (`u32` saturating), never `Result` with heap payload | counters on a preallocated object |
| Accepted exceptions | none | tier B `postMessage` (message objects are unavoidable, §8.4); HUD string writes only when a value changes and via prebuilt string tables (§11); killfeed text on kill events |

Desktop budget (§14.1 of v4) split per component; each section below repeats its own line.

| Where | Budget (desktop, 50k deco) | Mobile mid (30 Hz tick) |
|---|---|---|
| `World::tick` native release | ≤ 1.5 ms | n/a |
| `World::tick` in wasm (worker) | ≤ 3 ms | ≤ 8 ms |
| `Sim::write_snapshot` (cull + pack) in wasm | ≤ 1 ms | ≤ 2.5 ms |
| Worker JS per tick (drain input, memcpy slot, events, publish) | ≤ 0.6 ms | ≤ 1.5 ms |
| **Worker total per tick** | **≤ 5 ms** (v4: ≤ 10) | **≤ 12 ms** (v4: ≤ 16) |
| Main: acquire pair | ≤ 0.05 ms | ≤ 0.1 ms |
| Main: renderer upload | ≤ 1 ms | ≤ 2 ms |
| Main: render submit | ≤ 4 ms | ≤ 8 ms |
| Main: input + camera + HUD (amortized) | ≤ 0.3 ms (HUD frame ≤ 1 ms) | ≤ 0.5 ms |
| **Main total** | **≤ 6 ms** | **≤ 11 ms** |
| Draw calls | three ≤ 12, pixi ≤ 8 | same |
| GC in steady state (tier A/D) | 0 allocations per frame | 0 |
| wasm (brotli) | < 300 KB expected, hard cap 1 MB | same |

### 0.3 Deviations from v4 (each one is in `docs/decisions.md`)

1. **Instances channel is two parallel blocks**, `pose[N]` (f32×4) and `meta[N]` (u32×4), indexed by the same
   stable slot, instead of one interleaved 8-word record. Same 32 bytes per instance. Reason: each block is a
   contiguous typed-array range, so the renderer uploads with one native `set`/`bufferSubData` per block
   instead of a 50k-iteration JS de-interleave loop (main budget ≤ 1 ms).
2. **Layer order comes from fixed slot ranges**, not a per-tick sort: ranges are ordered
   `players | projectiles | deco by kind`, and renderers draw one mesh per range in layer order. A sort would
   break stable slot indices (§5.2 of v4).
3. **`seq_end` is the last word of the slot**, not in the header, so it is written after the body.
4. **Slot ring has a `writing` claim word** besides `latest` and `held` (Dekker handshake, §8.2). Without it,
   a reader can start holding a slot the writer already picked.
5. **Events use an SPSC event ring** in the SAB (tier A/D) instead of a per-slot block: the reader skips slots
   when frames drop, and one-shot events must not be lost. Tier B carries each tick's events in its frame.
6. **Static channel is its own SAB region**, written once per `static_version`, not part of every slot.
7. **Renderers are workspace packages** `packages/renderer-three` (`@repo/renderer-three`) and
   `packages/renderer-pixi` (`@repo/renderer-pixi`), not `templates/` + a generated `packages/renderer`
   (worker rules: both ship and both are type-checked; `pnpm gen renderer --keep` removes one).
8. **`ts-rs` is not used in M1–M3.** `Command` is a byte layout in the input ring, so it uses the same derive as
   the render contract. ts-rs comes back with postcard control messages (M5).
9. **New bin `rb_bin_contract_gen`** (`crates/bins/contract_gen`) writes the TS and the fingerprint file.
   A proc-macro must not write files, and `rb_bin_cli` may not depend on sim (check-structure).
10. **No `vite-plugin-wasm`**: wasm-bindgen `--target web` loads the `.wasm` by URL, which Vite handles.
11. **wasm rustflags in `apps/rust-api/.cargo/config.toml`** (`+simd128`, `--max-memory`) instead of a
    `RUSTFLAGS` env var, so clippy wasm32 and the build share artifacts. Autovectorized f32 code is lane-wise
    IEEE and Rust never contracts to FMA, so `+simd128` does not break determinism; glam is not used.
12. **`World::tick()` takes no `dt`**: dt is fixed from `WorldConfig::tick_hz` (§8 of v4 "fixed dt").
13. **TS interpolates on `tick` (u32) × `1/tick_hz` in f64.** `header.sim_time` (f32) is kept for debug only:
    f32 seconds lose tick precision after ~24 h.
14. **HUD is vanilla DOM** (v4 open question 3) in `apps/web/src/features/hud`.

---

## 1. Shared numbers

| Constant | Value | Where |
|---|---|---|
| `MAX_PLAYERS` | 8 | `rb_sim_contract` |
| `PROJECTILE_CAP` | 256 (8 players × 8 shots/s × 1 s life = 64, ×4 headroom) | `WorldConfig` default |
| `DECO_CAP_MAX` | 65 536; default `deco_count` 50 000 | `WorldConfig` |
| `instance_cap` | `MAX_PLAYERS + projectile_cap + deco_count` (50 264 by default) | header |
| Slot ranges | players `[0, 8)`, projectiles `[8, 8+pcap)`, deco `[8+pcap, cap)` split per deco kind | static channel |
| tick_hz | 60 (desktop), 30 allowed | `WorldConfig` |
| Arena | square, `half = 50.0` world units (1 unit = 1 m); +4 pillars | static channel |
| Input ring | 256 commands × 16 B | SAB |
| Event ring | 1024 events × 24 B | SAB |
| Slot count | 4 | SAB |
| Tier B pool | 6 buffers | worker |
| Slot size (default) | 64 + 50 264 × 32 + 288 + 4 → rounded up to 64 B ≈ 1.61 MB | header `slot_bytes` |

---

## 2. `rb_sim_math` (kernel math wrapper) and determinism lints

### 2.1 Files

```
crates/sim/math/Cargo.toml        dep: libm (workspace, exact pin)
crates/sim/math/src/lib.rs        pub use of the modules below, #![no_std] not required
crates/sim/math/src/trig.rs       sin, cos, sin_cos, tan, atan2, asin, acos, atan
crates/sim/math/src/exp.rs        exp, ln, powf, exp2, log2
crates/sim/math/src/angle.rs      wrap_angle, angle_diff, quantize/dequantize angle
crates/sim/math/src/vec2.rs       len2, normalize_or_zero, dist2, clamp
crates/sim/clippy.toml            extended ban list (2.3)
```

Add `libm = "=0.2.x"` (exact current) to `[workspace.dependencies]`.

### 2.2 Public API

```rust
pub const PI: f32 = core::f32::consts::PI;
pub const TAU: f32 = core::f32::consts::TAU;

#[inline] pub fn sin(x: f32) -> f32            // libm::sinf
#[inline] pub fn cos(x: f32) -> f32            // libm::cosf
#[inline] pub fn sin_cos(x: f32) -> (f32, f32) // libm::sincosf
#[inline] pub fn tan(x: f32) -> f32
#[inline] pub fn atan2(y: f32, x: f32) -> f32
#[inline] pub fn asin(x: f32) -> f32; pub fn acos(x: f32) -> f32; pub fn atan(x: f32) -> f32
#[inline] pub fn exp(x: f32) -> f32; pub fn ln(x: f32) -> f32; pub fn powf(x: f32, y: f32) -> f32
#[inline] pub fn exp2(x: f32) -> f32; pub fn log2(x: f32) -> f32
#[inline] pub fn sqrt(x: f32) -> f32           // core f32::sqrt (IEEE exact), re-exported for one import path

/// Wrap into (-PI, PI]. Uses `rem_euclid` (fmod is exact in IEEE, so it is deterministic).
pub fn wrap_angle(a: f32) -> f32
/// Shortest signed difference b - a, in (-PI, PI].
pub fn angle_diff(a: f32, b: f32) -> f32
/// u16 turn fraction <-> radians: q * (TAU / 65536.0).
pub fn angle_from_u16(q: u16) -> f32
pub fn angle_to_u16(a: f32) -> u16            // wrap to [0, TAU) then (a * 65536/TAU) as u32 & 0xFFFF
pub fn len2(x: f32, y: f32) -> f32            // x*x + y*y, never mul_add
pub fn normalize_or_zero(x: f32, y: f32) -> (f32, f32)
pub fn dist2(ax: f32, ay: f32, bx: f32, by: f32) -> f32
pub fn clampf(v: f32, lo: f32, hi: f32) -> f32 // explicit compares (f32::clamp panics on NaN bounds)
/// NaN -> 0x7fc0_0000, everything else to_bits(). Used by every state hash.
pub fn canonical_bits(v: f32) -> u32
```

Allocation: none, all `#[inline]` pure functions. Perf: libm `sinf` ≈ 15–25 ns native; the world calls it
≤ 1 per decoration per tick (§4.6).

### 2.3 Determinism lints

- `crates/sim/clippy.toml` `disallowed-methods`, add to the existing list: the `f64` twin of every banned `f32`
  method, and for both: `asin`, `acos`, `atan`, `sinh`, `cosh`, `tanh`, `exp2`, `exp_m1`, `ln_1p`, `log`,
  `log2`, `log10`, `cbrt`, `hypot`, `powi` (LLVM may lower `powi` differently per target). Reason text:
  `"use rb_sim_math::<name> (ADR-0003)"`. `rb_sim_math` itself calls `libm::*`, so it needs no `allow`.
- check-structure (`tools/check_structure/check-structure.mjs`) new source rule for `sim` crates other than
  `math`: inside `struct … { … }` blocks of `crates/sim/{world,contract}/src/**`, a field whose type contains
  `usize` or `isize` fails with `"no usize/isize in sim state (wasm32 vs 64-bit, §8)"`. Track blocks with a
  brace counter that starts at a line matching `^\s*(pub(\(crate\))?\s+)?struct\s`.
- check-structure: `rb_sim_world` must not name `f32::mul_add`/`f64::mul_add` (cheap text check backing clippy).
- Overflow: all counters in sim state use `wrapping_add`/`saturating_sub` explicitly, so dev
  (`overflow-checks = true`) and release (`false`) behave the same.
- Add `SIM_EXTERNAL_ALLOWED` unchanged (libm is already there). Add the new bin to `GAME_BINS` (§5.1).

---

## 3. `rb_sim_rng`

### 3.1 Files

```
crates/sim/rng/src/lib.rs     Pcg32 + helpers, no deps
```

### 3.2 API

```rust
/// PCG-XSH-RR 32 (64-bit state, 64-bit odd increment). State is plain data: checkpoints copy it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pcg32 { state: u64, inc: u64 }

impl Pcg32 {
    pub const fn new(seed: u64, stream: u64) -> Self;   // standard PCG seeding: inc = (stream << 1) | 1
    pub fn next_u32(&mut self) -> u32;                   // wrapping_mul / wrapping_add only
    pub fn next_f32(&mut self) -> f32;                   // (next_u32() >> 8) as f32 * (1.0 / 16_777_216.0): exact, in [0, 1)
    pub fn range_f32(&mut self, lo: f32, hi: f32) -> f32;// lo + (hi - lo) * next_f32()
    pub fn below(&mut self, n: u32) -> u32;              // ((next_u32() as u64 * n as u64) >> 32) as u32; n > 0
    pub fn state(&self) -> [u32; 4];                     // for hash and checkpoint
    pub fn from_state(s: [u32; 4]) -> Self;
}

/// Stream ids used by the world (each rule draws from its own stream, so changing bots does not move deco).
pub mod stream { pub const WORLD_INIT: u64 = 1; pub const RESPAWN: u64 = 2; pub const BOTS: u64 = 3; }
```

Allocation: none. Perf: < 2 ns per draw.

---

## 4. `rb_sim_contract` and `rb_sim_contract_derive`

### 4.1 Files

```
crates/sim/contract_derive/Cargo.toml   proc-macro = true; deps: proc-macro2, quote, syn (workspace pins)
crates/sim/contract_derive/src/lib.rs   #[proc_macro_derive(Layout)], #[proc_macro_derive(ContractEnum)]
crates/sim/contract_derive/src/layout.rs
crates/sim/contract_derive/src/enums.rs
crates/sim/contract/Cargo.toml          deps: rb_sim_contract_derive
crates/sim/contract/contract.fingerprint  COMMITTED (format 4.6)
crates/sim/contract/src/lib.rs          `extern crate self as rb_sim_contract;` + re-exports
crates/sim/contract/src/layout.rs       Layout/ContractEnum traits, FieldDesc, FieldTy, const fnv helpers
crates/sim/contract/src/frame.rs        FrameHeader, Pose, Meta, StatsHead, PlayerStats, Trailer
crates/sim/contract/src/events.rs       Event, EventKind
crates/sim/contract/src/command.rs      Command, CommandKind, buttons, pack/unpack
crates/sim/contract/src/statics.rs      StaticHeader, Wall, SpawnPoint, RangeDesc
crates/sim/contract/src/kinds.rs        Kind (entity kinds), flags consts
crates/sim/contract/src/registry.rs     REGISTRY, CONTRACT_FINGERPRINT, RENDER_CONTRACT_VERSION
```

### 4.2 Traits and descriptors (`layout.rs`)

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldTy { U32, I32, F32 }

#[derive(Clone, Copy, Debug)]
pub struct FieldDesc { pub name: &'static str, pub ty: FieldTy, pub offset: u32 }

pub trait Layout: Copy + Default + 'static {
    const NAME: &'static str;
    const SIZE: u32;                       // bytes, multiple of 4
    const WORDS: u32;                      // SIZE / 4
    const FIELDS: &'static [FieldDesc];
    const FINGERPRINT: u64;
}

#[derive(Clone, Copy, Debug)]
pub struct VariantDesc { pub name: &'static str, pub value: u32 }

pub trait ContractEnum: Copy + 'static {
    const NAME: &'static str;
    const VARIANTS: &'static [VariantDesc];
    const FINGERPRINT: u64;
    fn from_u32(v: u32) -> Option<Self>;
    fn to_u32(self) -> u32;
}

#[derive(Clone, Copy, Debug)]
pub struct ConstDesc { pub name: &'static str, pub value: u32 }

// const FNV-1a 64 helpers, used by derive output and the registry.
pub const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
pub const fn fnv_bytes(h: u64, b: &[u8]) -> u64;       // while loop, wrapping_mul by 0x100_0000_01b3
pub const fn fnv_u32(h: u64, v: u32) -> u64;           // the 4 LE bytes
pub const fn struct_fingerprint(name: &str, size: u32, fields: &[FieldDesc]) -> u64;
//   h = fnv_bytes(OFFSET, "struct"); h = fnv_bytes(h, name); h = fnv_u32(h, size);
//   per field: fnv_bytes(name) ; fnv_u32(ty as u32) ; fnv_u32(offset)
pub const fn enum_fingerprint(name: &str, v: &[VariantDesc]) -> u64;
pub const fn consts_fingerprint(c: &[ConstDesc]) -> u64;
pub const fn combine(parts: &[u64]) -> u64;            // fnv_u32 of lo/hi of each part, in order
```

### 4.3 Derive output (exact shape)

Input:

```rust
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, Layout)]
pub struct Pose { pub x: f32, pub y: f32, pub z: f32, pub rot: f32 }
```

`#[derive(Layout)]` expands to:

```rust
impl ::rb_sim_contract::layout::Layout for Pose {
    const NAME: &'static str = "Pose";
    const SIZE: u32 = ::core::mem::size_of::<Pose>() as u32;
    const WORDS: u32 = Self::SIZE / 4;
    const FIELDS: &'static [::rb_sim_contract::layout::FieldDesc] = &[
        ::rb_sim_contract::layout::FieldDesc { name: "x", ty: ::rb_sim_contract::layout::FieldTy::F32,
            offset: ::core::mem::offset_of!(Pose, x) as u32 },
        // … one per field, in declaration order
    ];
    const FINGERPRINT: u64 =
        ::rb_sim_contract::layout::struct_fingerprint(Self::NAME, Self::SIZE, Self::FIELDS);
}
const _: () = {
    assert!(::core::mem::size_of::<Pose>() == 4 * 4, "Pose: every field is 4 bytes, no padding");
    assert!(::core::mem::align_of::<Pose>() == 4);
};
```

Macro-time validation (each a `compile_error!` with the field span):
- the struct has `#[repr(C)]` and named fields, no generics, no lifetimes;
- every field type is exactly `u32`, `i32` or `f32` (a path of one ident);
- the `size_of == 4 × field count` assert above catches padding.

`#[derive(ContractEnum)]` on a fieldless `#[repr(u32)]` enum where every variant has an explicit
discriminant literal: emits `NAME`, `VARIANTS`, `FINGERPRINT` (`enum_fingerprint`), `from_u32` (a `match`),
`to_u32` (`self as u32`). Missing `repr(u32)` or a non-literal discriminant → `compile_error!`.

The derive paths use `::rb_sim_contract::…`; inside `rb_sim_contract` that resolves through
`extern crate self as rb_sim_contract;` in `lib.rs`.

### 4.4 Contract types

All `#[repr(C)] #[derive(Clone, Copy, Default, Debug, Layout)]`, all fields `pub`.

```rust
pub const RENDER_CONTRACT_VERSION: u32 = 1;   // defined in registry.rs, re-exported from lib.rs
pub const PROJECTILE_CAP: u32 = 256;          // default world capacity
pub const PROJECTILE_CAP_MAX: u32 = 4096;
pub const DECO_CAP_MAX: u32 = 65_536;
pub const EVENT_CAP: u32 = 256;               // events per tick
pub const MAX_PLAYERS: u32 = 8;
pub const SLOT_ALIGN: u32 = 64;

// ---- frame.rs: one snapshot slot = [FrameHeader][Pose; cap][Meta; cap][StatsHead][PlayerStats; 8][pad][Trailer]
pub struct FrameHeader {      // 16 words = 64 B, at byte 0 of a slot
    pub seq_begin: u32,       // written by the JS writer with Atomics (Rust leaves 0)
    pub contract_version: u32,
    pub fingerprint_lo: u32,
    pub fingerprint_hi: u32,
    pub tick: u32,
    pub sim_time: f32,        // debug only (deviation 13)
    pub tick_hz: u32,
    pub instance_cap: u32,
    pub visible_count: u32,
    pub pose_offset: u32,     // bytes from slot start
    pub meta_offset: u32,
    pub stats_offset: u32,
    pub static_version: u32,
    pub flags: u32,           // header_flags::*
    pub slot_bytes: u32,      // whole slot incl. trailer, multiple of SLOT_ALIGN
    pub zone_offset: u32,     // contract v2: bytes to the ZoneMeta array (zone frames), else 0 (mmo.md §9.4)
}
pub struct Pose { pub x: f32, pub y: f32, pub z: f32, pub rot: f32 }      // sim x/y = ground plane, z = height
pub struct Meta { pub kind: u32, pub anim: u32, pub tint: u32, pub flags: u32 } // tint = 0xRRGGBBAA
pub struct StatsHead { pub entity_total: u32, pub projectile_count: u32, pub cmds_rejected: u32, pub events_dropped: u32 }
pub struct PlayerStats { pub hp: u32, pub kills: u32, pub deaths: u32, pub respawn_ticks: u32,
                         pub flags: u32 /* player_flags::* */, pub reserved0: u32, pub reserved1: u32, pub reserved2: u32 }
pub struct Trailer { pub seq_end: u32 }   // last 4 bytes of the slot (slot_bytes - 4)

pub mod meta_flags {               // Meta.flags
    pub const VISIBLE: u32 = 1 << 0;
    pub const TELEPORT: u32 = 1 << 1;   // set on the tick a slot jumps (spawn, respawn, reuse)
    pub const GEN_SHIFT: u32 = 16;      // bits 16..31: generation, wrapping u16, ++ on every TELEPORT
    pub const GEN_MASK: u32 = 0xFFFF_0000;
}
pub mod header_flags { pub const RESYNC: u32 = 1 << 0; pub const PAUSED: u32 = 1 << 1; }
pub mod player_flags { pub const CONNECTED: u32 = 1; pub const BOT: u32 = 2; pub const ALIVE: u32 = 4; pub const INVULN: u32 = 8; }

// ---- kinds.rs
#[repr(u32)] #[derive(ContractEnum)]
pub enum Kind { Player = 0, Projectile = 1, DecoRock = 2, DecoTree = 3, DecoCrate = 4, DecoCrystal = 5,
                // contract v2, zone frames only (mmo.md §9.4)
                ZoneAvatar = 6, ZoneMonster = 7, ZoneNpc = 8, ZoneDrop = 9, ZoneMissile = 10, ZoneArea = 11 }

// ---- events.rs (ring element, 6 words = 24 B)
pub struct Event { pub kind: u32, pub tick: u32, pub x: f32, pub y: f32, pub a: u32, pub b: u32 }
#[repr(u32)] #[derive(ContractEnum)]
pub enum EventKind { Fire = 1, Hit = 2, Kill = 3, Respawn = 4 }   // a = actor player, b = target player / hp

// ---- command.rs (input ring element, 4 words = 16 B)
pub struct Command {
    pub head: u32,     // bits 0..7 kind (CommandKind), bits 8..15 player, bits 16..31 reserved (0)
    pub buttons: u32,  // buttons::*
    pub move_xy: u32,  // bits 0..15 move_x as i16, bits 16..31 move_y as i16; ±32767 = ±1.0
    pub aim: u32,      // bits 0..15 angle as u16 turn fraction, bits 16..31 reserved
}
#[repr(u32)] #[derive(ContractEnum)]
pub enum CommandKind { Input = 1, Join = 2, Leave = 3 }
pub mod buttons { pub const FIRE: u32 = 1 << 0; }
impl Command {
    pub const fn input(player: u8, buttons: u32, mx: i16, my: i16, aim: u16) -> Self;
    pub const fn join(player: u8, bot: bool) -> Self;      // buttons bit 0 = bot
    pub const fn leave(player: u8) -> Self;
    pub fn kind(&self) -> Option<CommandKind>;
    pub fn player(&self) -> u8;
    pub fn move_q(&self) -> (i16, i16);
    pub fn aim_q(&self) -> u16;
}

// ---- statics.rs (static region)
pub struct StaticHeader { pub version: u32, pub arena_half: f32, pub wall_count: u32, pub spawn_count: u32,
                          pub range_count: u32, pub wall_offset: u32, pub spawn_offset: u32, pub range_offset: u32 }
pub struct Wall { pub min_x: f32, pub min_y: f32, pub max_x: f32, pub max_y: f32 }   // AABB, height is renderer's
pub struct SpawnPoint { pub x: f32, pub y: f32, pub rot: f32, pub reserved: u32 }
pub struct RangeDesc { pub kind: u32, pub start: u32, pub count: u32, pub reserved: u32 }
pub const STATIC_WALL_CAP: u32 = 16; pub const STATIC_SPAWN_CAP: u32 = 16; pub const STATIC_RANGE_CAP: u32 = 8;
```

### 4.5 Registry and fingerprint (`registry.rs`)

```rust
pub struct StructDesc { pub name: &'static str, pub size: u32, pub fields: &'static [FieldDesc], pub fingerprint: u64 }
pub struct EnumDesc   { pub name: &'static str, pub variants: &'static [VariantDesc], pub fingerprint: u64 }
pub struct Registry   { pub version: u32, pub structs: &'static [StructDesc], pub enums: &'static [EnumDesc],
                        pub consts: &'static [ConstDesc], pub fingerprint: u64 }

pub const fn struct_desc<T: Layout>() -> StructDesc;   // copies the associated consts
pub const fn enum_desc<T: ContractEnum>() -> EnumDesc;

/// An Event's `tick` is the tick count of the snapshot that first shows it. `a` is the actor (the shooter for
/// Hit and Kill, the player for Fire and Respawn); `b` is the target of Hit and Kill, else 0.
/// Every constant TS needs: meta_flags, header_flags, player_flags, buttons, caps, MAX_PLAYERS, SLOT_ALIGN.
pub const CONSTS: &[ConstDesc] = &[ ConstDesc { name: "META_VISIBLE", value: meta_flags::VISIBLE }, /* … */ ];

pub const REGISTRY: Registry = Registry {
    version: RENDER_CONTRACT_VERSION,
    structs: &[struct_desc::<FrameHeader>(), struct_desc::<Pose>(), struct_desc::<Meta>(), struct_desc::<StatsHead>(),
               struct_desc::<PlayerStats>(), struct_desc::<Trailer>(), struct_desc::<Event>(), struct_desc::<Command>(),
               struct_desc::<StaticHeader>(), struct_desc::<Wall>(), struct_desc::<SpawnPoint>(), struct_desc::<RangeDesc>()],
    enums: &[enum_desc::<Kind>(), enum_desc::<EventKind>(), enum_desc::<CommandKind>()],
    consts: CONSTS,
    fingerprint: CONTRACT_FINGERPRINT,
};
/// combine(version, every struct fp, every enum fp, consts fp), all at compile time.
pub const CONTRACT_FINGERPRINT: u64 = /* combine(&[...]) */;
pub const fn fingerprint_lo() -> u32; pub const fn fingerprint_hi() -> u32;

/// Slot layout for a given capacity: the only place offsets are computed. Used by bins/wasm (Rust) and
/// mirrored in TS only by reading the header (TS never recomputes it).
pub struct SlotLayout { pub instance_cap: u32, pub pose_offset: u32, pub meta_offset: u32, pub stats_offset: u32,
                        pub trailer_offset: u32, pub slot_bytes: u32 }
pub const fn slot_layout(instance_cap: u32) -> SlotLayout;
// pose = 64; meta = pose + cap*16; stats = meta + cap*16; stats bytes = 16 + 8*32 = 272;
// trailer = round_up(stats + 272 + 4, 64) - 4; slot_bytes = trailer + 4.
```

Order of `structs`/`enums`/`consts` is part of the fingerprint: append new items at the end.

### 4.6 `contract.fingerprint` file and rules

```
# generated by rb_bin_contract_gen; commit it. Bump RENDER_CONTRACT_VERSION when the layout changes.
version 1
fingerprint 0x0123456789abcdef
```

`check-contract` (in `gates:game` and `pnpm check`, as `pnpm generate:contract --check`):

| computed vs file | result |
|---|---|
| same fingerprint, same version | ok |
| fingerprint differs, same version | **fail**: `render contract layout changed: bump RENDER_CONTRACT_VERSION in crates/sim/contract/src/registry.rs, then pnpm generate:contract` |
| version higher than file | **fail**: `run pnpm generate:contract to record version N` |
| version lower than file | **fail**: `RENDER_CONTRACT_VERSION went backwards` |

### 4.7 Perf and allocation

Everything is `const`; zero runtime cost. `Command::*` accessors are shifts and masks.

---

## 5. `rb_bin_contract_gen` and `@repo/contract`

### 5.1 Rust bin

```
crates/bins/contract_gen/Cargo.toml   name = "rb_bin_contract_gen"; deps: rb_sim_contract
crates/bins/contract_gen/src/main.rs  arg parsing by hand (no clap): --out-ts <dir> --fingerprint <file> (--write | --check)
crates/bins/contract_gen/src/ts.rs    fn emit_layout_ts(r: &Registry) -> String
crates/bins/contract_gen/src/fp.rs    read/parse/write contract.fingerprint, the 4.6 rules
```

- check-structure: add `contract_gen: { to: ['sim'], deny: [...ASYNC, ...JSON_CRATES, ...WEB] }` to
  `GAME_BINS`.
- `--write` (default): writes `<out-ts>/layout.ts` and the fingerprint file, but refuses a changed layout under the same version or a lower version. `--check`: applies 4.6 and also writes
  `layout.ts` (it is gitignored, so writing it is always safe), exit 1 on a rule failure.
- Root `package.json`: `"generate:contract": "cargo run -q --manifest-path apps/rust-api/Cargo.toml -p rb_bin_contract_gen -- --out-ts packages/contract/src/gen --fingerprint apps/rust-api/crates/sim/contract/contract.fingerprint"`
  (write mode is the default, so the 4.6 messages' `pnpm generate:contract` records a new version;
  `pnpm generate:contract --check` is check mode, and the last of `--write`/`--check` wins);
  `"generate": "pnpm generate:contract"` (M2 appends `&& pnpm --filter rust-api build:wasm`).
- `scripts/check.mjs`: new first step `contract-gen` (scope web, runs before every `tsc` step; the `tsc`
  steps await it) that runs `generate:contract` with `--check`. It is a cargo run of a tiny crate (seconds,
  incremental after the first run). Its failure lines use the 4.6 messages.

### 5.2 Generated `packages/contract/src/gen/layout.ts` (gitignored)

Word indices, not byte offsets: every field is 4 bytes, so TS indexes `Uint32Array`/`Float32Array` directly.

```ts
// GENERATED by rb_bin_contract_gen. Do not edit. Source: apps/rust-api/crates/sim/contract.
export const RENDER_CONTRACT_VERSION = 1;
export const FINGERPRINT_LO = 0x89abcdef;  // u32 halves: no BigInt in hot code
export const FINGERPRINT_HI = 0x01234567;

export const FrameHeader = {
  WORDS: 16, SEQ_BEGIN: 0, CONTRACT_VERSION: 1, FINGERPRINT_LO: 2, FINGERPRINT_HI: 3, TICK: 4, SIM_TIME: 5,
  TICK_HZ: 6, INSTANCE_CAP: 7, VISIBLE_COUNT: 8, POSE_OFFSET: 9, META_OFFSET: 10, STATS_OFFSET: 11,
  STATIC_VERSION: 12, FLAGS: 13, SLOT_BYTES: 14, RESERVED: 15,
} as const;
export const Pose = { WORDS: 4, X: 0, Y: 1, Z: 2, ROT: 3 } as const;
export const Meta = { WORDS: 4, KIND: 0, ANIM: 1, TINT: 2, FLAGS: 3 } as const;
// … one object per struct in REGISTRY order, same pattern (StatsHead, PlayerStats, Trailer, Event, Command,
//   StaticHeader, Wall, SpawnPoint, RangeDesc)
export const Kind = { Player: 0, Projectile: 1, DecoRock: 2, DecoTree: 3, DecoCrate: 4, DecoCrystal: 5,
  ZoneAvatar: 6, ZoneMonster: 7, ZoneNpc: 8, ZoneDrop: 9, ZoneMissile: 10, ZoneArea: 11 } as const;
export type Kind = (typeof Kind)[keyof typeof Kind];
// … EventKind, CommandKind the same way
export const C = { META_VISIBLE: 1, META_TELEPORT: 2, META_GEN_SHIFT: 16, /* every ConstDesc */ } as const;
/** Field type per struct, for debug tooling only. */
export const FIELD_TYPES = { FrameHeader: 'uuuuufuuuuuuuuuu', Pose: 'ffff', /* … */ } as const;
```

The emitter sorts nothing: REGISTRY order. Output is deterministic (same bytes for the same registry), uses
two-space indent and single quotes so prettier leaves it alone (`packages/contract/src/gen` is also in
`.prettierignore` and ESLint ignores).

### 5.3 Hand-written `@repo/contract`

```
packages/contract/package.json      name @repo/contract, type module, exports { ".": "./src/index.ts" }, no deps
packages/contract/tsconfig.json     strict, noUncheckedIndexedAccess, lib es2022 + dom
packages/contract/src/index.ts      export * from './gen/layout'; export * from './frame-view'; …
packages/contract/src/frame-view.ts
packages/contract/src/static-view.ts
packages/contract/src/event-view.ts
packages/contract/src/command.ts    packCommand*, the TS twin of Command::input/join/leave
.gitignore                          packages/contract/src/gen/
```

```ts
/** Read-only view of one snapshot slot. Made once per slot (or per tier-B buffer) at init; never per frame. */
export class FrameView {
  readonly u32: Uint32Array;          // whole slot
  readonly f32: Float32Array;         // whole slot, same bytes
  readonly pose: Float32Array;        // cap*4 floats, subarray made in the constructor
  readonly meta: Uint32Array;         // cap*4 words
  readonly instanceCap: number;
  readonly byteOffset: number;        // of the slot in its buffer
  /** The slot header must already be filled: capacity and block offsets are read from it. */
  constructor(buffer: ArrayBufferLike, byteOffset: number, slotBytes: number);
  get tick(): number;                 // u32[TICK]
  get flags(): number;
  get staticVersion(): number;
  get visibleCount(): number;
  statsHeadWord(i: number): number;   // StatsHead word i
  player(p: number, word: number): number; // PlayerStats[p] word
  /** Throws ContractMismatch with both versions and fingerprints. Called once per slot at init and on the first frame. */
  assertContract(): void;
}
export class ContractMismatch extends Error { readonly wasm: { version: number; lo: number; hi: number }; }

export class StaticView {
  constructor(buffer: ArrayBufferLike, byteOffset: number, byteLength: number);
  readonly version: number; readonly arenaHalf: number;
  readonly wallCount: number; wall(i: number, out: Float32Array /* len 4 */): void;
  readonly spawnCount: number;
  readonly rangeCount: number; range(i: number, out: Uint32Array /* kind,start,count */): void;
}

/** Cursor over the SAB event ring (tier A/D) or one tier-B frame's events. */
export interface EventCursor {
  /** Copies the next event into `out` (Event.WORDS u32; floats read through `outF32`). false when empty. */
  next(out: Uint32Array, outF32: Float32Array): boolean;
}

export function packInput(out: Uint32Array, at: number, player: number, buttons: number,
                          moveX: number /* -1..1 */, moveY: number, aimRad: number): void;
export function packJoin(out: Uint32Array, at: number, player: number, bot: boolean): void;
export function packLeave(out: Uint32Array, at: number, player: number): void;
// move: Math.round(clamp(v,-1,1) * 32767) & 0xFFFF; aim: Math.round(wrap01(aimRad / TAU) * 65536) & 0xFFFF
```

Allocation: constructors only. Perf: getters are one typed-array read.

---

## 6. `rb_sim_world`

### 6.1 Files

```
crates/sim/world/Cargo.toml          deps: rb_sim_math, rb_sim_rng, rb_sim_contract
crates/sim/world/src/lib.rs          pub use World, WorldConfig, ReadView types
crates/sim/world/src/config.rs       WorldConfig, Tuning (rule constants in seconds -> ticks)
crates/sim/world/src/arena.rs        ArenaMap: walls, spawns (built from config, also feeds the static channel)
crates/sim/world/src/state/players.rs    Players SoA
crates/sim/world/src/state/projectiles.rs Projectiles SoA + free stack
crates/sim/world/src/state/decos.rs      Decos SoA + kind ranges
crates/sim/world/src/state/events.rs     EventBuf (fixed capacity, cleared each tick)
crates/sim/world/src/systems/input.rs    apply(): validate + latch commands
crates/sim/world/src/systems/bots.rs
crates/sim/world/src/systems/movement.rs players move + wall collide
crates/sim/world/src/systems/fire.rs
crates/sim/world/src/systems/projectiles.rs
crates/sim/world/src/systems/hits.rs
crates/sim/world/src/systems/respawn.rs
crates/sim/world/src/systems/decos.rs
crates/sim/world/src/hash.rs         StateHasher (word-wise FNV-1a 64) + World::state_hash
crates/sim/world/src/world.rs        World: new, apply, tick, state walk, copy_from, read accessors
crates/sim/world/src/checkpoint.rs   state_size_max, save_into, load (server.md §2, chunk C0)
```

`pnpm gen system <name>` (M10) will add files under `systems/`; keep one system per file with the signature
`pub(crate) fn run(w: &mut WorldParts, …)` so it is mechanical.

### 6.2 Config

```rust
pub struct WorldConfig {
    pub seed: u64,
    pub tick_hz: u32,          // 30 or 60; anything else -> WorldError::TickHz
    pub deco_count: u32,       // <= DECO_CAP_MAX
    pub projectile_cap: u32,   // default 256, 1..=4096
    pub bot_mask: u8,          // bit i: player i is a bot. Local demo: 0b1111_1110. Online: the match's bots (server.md D11)
    pub connected_mask: u8,    // players present at tick 0. Local demo: 0xFF
}
impl Default for WorldConfig { /* seed 1, 60 Hz, 50_000, 256, 0xFE, 0xFF */ }
pub enum WorldError { TickHz(u32), DecoCount(u32), ProjectileCap(u32) }

/// Rule constants. Seconds are converted to ticks once in World::new (round half up, min 1).
pub struct Tuning {
    pub player_radius: f32,     // 0.5
    pub player_speed: f32,      // 6.0 u/s
    pub hp_max: u32,            // 100
    pub fire_interval_s: f32,   // 0.125
    pub projectile_speed: f32,  // 20.0 u/s
    pub projectile_radius: f32, // 0.15
    pub projectile_life_s: f32, // 1.0
    pub damage: u32,            // 25
    pub respawn_s: f32,         // 2.0
    pub invuln_s: f32,          // 1.0
    pub bot_retarget_s: f32,    // 0.5
    pub bot_wander_s: (f32, f32), // (1.0, 2.0)
    pub bot_fire_range: f32,    // 15.0
    pub bot_aim_error: f32,     // 0.15 rad
}
pub const TUNING: Tuning = Tuning { /* the values above */ };
```

`dt = 1.0f32 / tick_hz as f32` computed once and stored; every system uses `self.dt`.

### 6.3 SoA layout

All arrays sized in `World::new` and never resized. Field types are `u32`/`i32`/`f32`/`u16`/`u8`, never `usize`.

```rust
pub struct Players {                    // fixed MAX_PLAYERS = 8, plain arrays
    pub x: [f32; 8], pub y: [f32; 8], pub vx: [f32; 8], pub vy: [f32; 8],
    pub aim: [f32; 8],                  // radians, from the latched command
    pub hp: [u32; 8],
    pub flags: [u32; 8],                // player_flags::*
    pub cooldown: [u32; 8],             // ticks until next shot
    pub respawn: [u32; 8],              // ticks until respawn (dead only)
    pub invuln: [u32; 8],               // ticks of invulnerability left
    pub kills: [u32; 8], pub deaths: [u32; 8],
    pub generation: [u16; 8],           // ++ on every spawn (TELEPORT); `gen` is reserved in Rust 2024
    pub teleport: u8,                   // bitmask: TELEPORT this tick
    pub(crate) joined: u8,              // spawned by apply(); the prologue moves it into teleport
    pub input: [Command; 8],            // latched; persists until a newer Input command
    pub bot_timer: [u32; 8], pub bot_target: [u8; 8], pub bot_wx: [f32; 8], pub bot_wy: [f32; 8],
}

pub struct Projectiles {
    pub cap: u32,
    pub x: Vec<f32>, pub y: Vec<f32>, pub vx: Vec<f32>, pub vy: Vec<f32>,
    pub life: Vec<u32>,                 // 0 = free slot
    pub owner: Vec<u8>,
    pub generation: Vec<u16>,
    pub teleport: Vec<u8>,              // 1 on the spawn tick
    pub free: Vec<u32>,                 // LIFO free stack, capacity = cap, filled cap-1..=0 so slot 0 is used first
    pub live: u32,
}

pub struct Decos {
    pub count: u32,
    pub x: Vec<f32>, pub y: Vec<f32>, pub vx: Vec<f32>, pub vy: Vec<f32>,
    pub rot: Vec<f32>, pub spin: Vec<f32>,      // rad/s
    pub phase: Vec<f32>, pub bob_w: Vec<f32>,   // crystal bob
    pub z: Vec<f32>,
    pub kind: Vec<u8>,                          // Kind as u8, sorted: all rocks, then trees, crates, crystals
    pub tint: Vec<u32>,
    pub ranges: [(u32 /*kind*/, u32 /*start*/, u32 /*count*/); 4],
}

pub struct EventBuf { pub items: Vec<Event>, pub cap: u32, pub dropped: u32 } // cap 256, clear() each tick

pub struct World {
    cfg: WorldConfig, dt: f32, tick: u32,
    ticks: TickTuning,                  // Tuning converted to ticks
    arena: ArenaMap,
    players: Players, projectiles: Projectiles, decos: Decos, events: EventBuf,
    rng_respawn: Pcg32, rng_bots: Pcg32,
    cmds_rejected: u32, shots_dropped: u32,
}
```

Deco init (`World::new`, uses `Pcg32::new(seed, stream::WORLD_INIT)`): kind mix 40 % rock, 30 % tree, 20 % crate,
10 % crystal (counts by integer division, remainder to rocks); position uniform in the arena minus a 1 u border
and outside pillars (re-draw at most 8 times, then accept); rocks/trees `v = 0`, `spin = 0`; crates
`|v| ∈ [0.2, 1.0]` random direction, spin ±0.5; crystals same drift plus `bob_w ∈ [1, 3]` rad/s,
spin ±2. Tint from a 4-entry palette per kind, picked by rng.

Arena (`ArenaMap::new(half = 50.0)`): 4 outer walls 1 u thick just outside `±half`, 4 pillars 4×4 u centered at
`(±20, ±20)`, 8 spawn points on a circle of radius 35 facing the center.

### 6.4 Public API

```rust
impl World {
    pub fn new(cfg: WorldConfig) -> Result<World, WorldError>;    // the only allocating call
    /// Validates and latches commands for the next tick. Unknown kind, player >= 8, or a command for a
    /// player that is not connected (Input, Leave), or Join for one that is -> cmds_rejected += 1, skipped.
    /// Last Input per player wins.
    pub fn apply(&mut self, cmds: &[Command]);
    /// One fixed step. No allocation (EventBuf and every Vec are pre-sized).
    pub fn tick(&mut self);
    pub fn tick_count(&self) -> u32;
    pub fn dt(&self) -> f32;
    pub fn tick_hz(&self) -> u32;
    pub fn state_hash(&self) -> u64;

    // Read side for the snapshot writer (bins/wasm) and later rb_game_room. Borrowed slices, no copies.
    pub fn players(&self) -> &Players;
    pub fn projectiles(&self) -> &Projectiles;
    pub fn decos(&self) -> &Decos;
    pub fn events(&self) -> &[Event];          // this tick's events
    pub fn events_dropped(&self) -> u32;
    pub fn cmds_rejected(&self) -> u32;
    pub fn arena(&self) -> &ArenaMap;          // walls, spawns, half; for the static channel
}
```

`Join`: sets CONNECTED, BOT from `buttons & 1`, spawns at a free spawn point via `rng_respawn` (hp max,
invuln, generation++, TELEPORT). `Leave`: clears CONNECTED and ALIVE, keeps kills/deaths. Neither allocates or
emits events. `apply` runs before `tick`, whose prologue clears `teleport`, so `Join` marks the pending `joined`
mask and the prologue does `teleport = take(joined)`. The players of `connected_mask` start at spawn point `i`,
with the TELEPORT bit already visible at tick 0.

### 6.5 Tick pipeline (`World::tick`, fixed order)

| # | System | Work | Notes |
|---|---|---|---|
| 0 | prologue | `events.clear()`, `players.teleport = take(joined)`, `projectiles.teleport[..]` for slots set last tick (track a small list of ≤ 64 indices, else full clear) | |
| 1 | `bots::run` | for each connected bot: every `bot_retarget` ticks pick the nearest alive other player (ties → lower index); every wander interval pick a wander point (`rng_bots`); write a `Command::input` into `input[p]`: move toward wander point, aim = `atan2(target - pos) + range_f32(-err, err)`, FIRE if alive target within `bot_fire_range` | same command path as humans |
| 2 | `movement::run` | alive players: `(mx,my) = move_q / 32767`, if `len2 > 1` normalize; `v = m * speed`; `pos += v * dt`; resolve circle vs every wall AABB (closest point, push out along the normal; if center is inside, push out on the min-penetration axis); clamp to `±(half - r)`; `aim = angle_from_u16(aim_q)` | walls ≤ 16, 8 players |
| 3 | `fire::run` | `cooldown = cooldown.saturating_sub(1)`; alive + FIRE + cooldown 0 + free slot: pop `free`, `pos = player + dir * (r + 0.2)`, `v = dir * proj_speed`, `life = life_ticks`, `owner`, `generation = generation.wrapping_add(1)`, `teleport = 1`, `live += 1`, cooldown = fire ticks, event `Fire{a: p}` | no free slot → no shot, `shots_dropped += 1` (world counter, hashed, not in the M1–M3 stats block) |
| 4 | `projectiles::run` | for slot in `0..cap` with `life > 0`: `pos += v*dt`, `life -= 1`; outside arena or inside a pillar or `life == 0` → free (push slot on `free`, `life = 0`, `live -= 1`) | index order |
| 5 | `hits::run` | for each live projectile (ascending), for each player (ascending) that is alive, `!= owner`, `invuln == 0`: if `dist2 < (pr + rr)²`: `hp = hp.saturating_sub(damage)`, event `Hit{a: owner, b: victim}`, free the projectile, break; if `hp == 0`: clear ALIVE, `deaths += 1`, `kills[owner] += 1`, `respawn = respawn_ticks`, event `Kill{a: owner, b: victim}` | 256 × 8 tests max |
| 6 | `respawn::run` | dead + connected: `respawn -= 1`; at 0: spawn index `rng_respawn.below(spawn_count)`, set pos, `hp = max`, ALIVE, `invuln = invuln_ticks`, `generation += 1`, teleport bit, event `Respawn{a: p}`; alive: `invuln.saturating_sub(1)` | |
| 7 | `decos::run` | for i in 0..count (slices zipped): `x += vx*dt; y += vy*dt`; bounce: if `|x| > half - 0.5` → `vx = -vx`, `x = clampf(x, …)` (same for y); `rot = wrap_angle(rot + spin*dt)`; crystals only (contiguous range): `phase = wrap_angle(phase + bob_w*dt)`, `z = 0.5 + 0.25 * sin(phase)` | rocks/trees range skipped entirely (v = 0); ≈ 15k sin calls/tick |
| 8 | epilogue | `tick = tick.wrapping_add(1)` | |

Event capacity overflow: `events.dropped += 1`, event not stored.

### 6.6 `state_hash`

```rust
pub struct StateHasher(u64);   // word-wise FNV-1a 64: h = (h ^ word) * prime, one step per u32 word; fixed forever
impl StateHasher { pub fn u32(&mut self, v: u32); pub fn f32(&mut self, v: f32 /* canonical_bits */); pub fn u64(&mut self, v: u64); pub fn finish(&self) -> u64; }
```

Order: tick, cfg (seed lo/hi, tick_hz, deco_count, projectile_cap; the masks only matter in `new`), rng states, players (each array in field order, `joined` after `teleport`, a command as its 4 words), projectiles (every
slot, free or not, plus `free` stack contents up to its len and `live`), decos (each array), `cmds_rejected`, `shots_dropped`.
There is no `usize` method; lengths are hashed as `u32`. Cost ≈ 50k × 10 words → ≤ 1 ms native; call it every K
ticks (K chosen by the caller: tests every tick, worker debug every 60).

### 6.7 Perf and allocation

- `World::tick` 8 + 256 + 50k: ≤ 1.5 ms native release, ≤ 3 ms wasm. The deco loop dominates; write it as
  separate passes over contiguous ranges so LLVM autovectorizes the integrate/bounce pass.
- Zero allocation after `new` (test ticket T4 asserts with a counting allocator).
- Memory: decos ≈ 50k × 41 B ≈ 2 MB; projectiles ≈ 256 × 28 B.

---

## 7. `bins/wasm` (`rb_bin_wasm`) and `@repo/sim-wasm`

### 7.1 Files

```
crates/bins/wasm/Cargo.toml        crate-type = ["cdylib", "rlib"]; deps: rb_sim_world, rb_sim_contract,
                                   wasm-bindgen (exact pin), console_error_panic_hook (exact pin)
crates/bins/wasm/src/lib.rs        #[wasm_bindgen] Sim + free fns
crates/bins/wasm/src/merge.rs      InputMerger
crates/bins/wasm/src/snapshot.rs   SnapshotWriter (cull + pack into the slot image)
crates/bins/wasm/src/statics.rs    write_static(&World, &mut [u32])
apps/rust-api/.cargo/config.toml   [target.wasm32-unknown-unknown] rustflags = ["-C","target-feature=+simd128",
                                   "-C","link-arg=--max-memory=67108864"]
apps/rust-api/package.json         "build:wasm": "node ../../scripts/build-wasm.mjs", "build:wasm:dev": "… --dev"
scripts/build-wasm.mjs             cargo build → wasm-bindgen → wasm-opt
packages/sim-wasm/package.json     @repo/sim-wasm; exports { ".": "./src/index.ts" }; COMMITTED
packages/sim-wasm/src/index.ts     loadSimWasm(): typed wrapper, COMMITTED
packages/sim-wasm/src/api.ts       SimWasmModule / SimHandle interfaces, COMMITTED
packages/sim-wasm/src/parity.ts    compile-time check raw pkg ⊇ api (only in tsconfig.parity.json)
packages/sim-wasm/pkg/             wasm-bindgen output, GITIGNORED
turbo.json                         task "build:wasm" (inputs/outputs as v4 §3.4)
```

`scripts/build-wasm.mjs`: `cargo build -p rb_bin_wasm --target wasm32-unknown-unknown --profile wasm-release`
(`--dev`: profile `dev`), then `wasm-bindgen --target web --out-dir packages/sim-wasm/pkg --out-name sim
target/wasm32-unknown-unknown/<profile>/rb_bin_wasm.wasm`, then `wasm-opt -O3 --enable-simd` (from the pinned
`binaryen` npm devDependency; skipped with `--dev`). It checks `wasm-bindgen --version` equals the crate pin and
prints the exact `cargo install wasm-bindgen-cli --version =X --locked` line otherwise. It prints the raw and
brotli size.

### 7.2 Rust API

```rust
#[wasm_bindgen]
pub struct Sim {
    world: World,
    merger: InputMerger,
    cmds: Vec<Command>,          // cap MAX_PLAYERS + 64: merged commands for this tick
    input_words: Vec<u32>,       // JS writes raw Command words here; cap INPUT_STAGE = 256 * 4
    snap: Vec<u32>,              // the whole slot image (slot_bytes / 4), pointer never changes
    layout: SlotLayout,
    statics: Vec<u32>,           // static region image
    static_version: u32,
    events: Vec<u32>,            // this tick's events as words, cap 256 * Event::WORDS
    event_count: u32,
    writer: SnapshotWriter,
}

#[wasm_bindgen]
impl Sim {
    #[wasm_bindgen(constructor)]
    pub fn new(seed_lo: u32, seed_hi: u32, tick_hz: u32, deco_count: u32, bot_mask: u32) -> Result<Sim, JsError>;
    pub fn input_ptr(&self) -> u32;          // byte address of input_words in wasm memory
    pub fn input_cap(&self) -> u32;          // commands
    /// Reads `n` commands JS wrote at input_ptr into the merger. n > cap is clamped.
    pub fn push_inputs(&mut self, n: u32);
    /// merger.drain(&mut cmds) → world.apply(&cmds) → world.tick() → copy events to `events`.
    pub fn step(&mut self);
    /// Cull with the camera rect (world units, margin added by caller), pack header/pose/meta/stats.
    pub fn write_snapshot(&mut self, cam_x: f32, cam_y: f32, half_w: f32, half_h: f32, flags: u32);
    pub fn snapshot_ptr(&self) -> u32;  pub fn snapshot_len(&self) -> u32;   // bytes = slot_bytes
    pub fn static_ptr(&self) -> u32;    pub fn static_len(&self) -> u32;
    pub fn static_version(&self) -> u32;
    pub fn events_ptr(&self) -> u32;    pub fn event_count(&self) -> u32;
    pub fn tick(&self) -> u32;
    pub fn state_hash_lo(&self) -> u32; pub fn state_hash_hi(&self) -> u32;   // no BigInt
}
#[wasm_bindgen] pub fn contract_version() -> u32;
#[wasm_bindgen] pub fn contract_fingerprint_lo() -> u32;
#[wasm_bindgen] pub fn contract_fingerprint_hi() -> u32;
#[wasm_bindgen] pub fn wasm_memory() -> JsValue;          // wasm_bindgen::memory()
#[wasm_bindgen(start)] pub fn start() { console_error_panic_hook::set_once(); }
```

Pointers: `self.snap.as_ptr() as usize as u32` is safe code (pointer-to-int cast). No `unsafe` anywhere.
JS writes only into `input_words` and only between calls; Rust reads it as a fresh slice at the start of
`push_inputs` and never keeps a reference across calls.

### 7.3 `InputMerger`

```rust
pub struct InputMerger { latest: [Option<Command>; 8], buttons_or: [u32; 8], system: [Command; 64], system_len: u32 }
impl InputMerger {
    pub fn push(&mut self, c: Command);   // Input: latest[p] = c, buttons_or[p] |= c.buttons. Join/Leave: system queue (drop if full)
    pub fn drain(&mut self, out: &mut Vec<Command>); // system commands first (in arrival order), then one Input per
                                                     // player with buttons = buttons_or[p]; clears state. out cap pre-sized
}
```

Buttons are OR-ed across all inputs that arrived since the last tick, so a click shorter than one tick is
not lost. The world latches the last Input per player, so main sends Input only when it changes (§9.4).

### 7.4 `SnapshotWriter` (culling + pack)

Data flow per tick: `World` SoA → `snap: Vec<u32>` slot image (header, pose block, meta block, stats, trailer).

- Header: `contract_version`, fingerprint halves, `tick`, `sim_time = tick as f32 * dt`, `tick_hz`, caps,
  offsets from `SlotLayout`, `static_version`, `flags` (passed in: RESYNC/PAUSED from the worker),
  `slot_bytes`. `seq_begin` and the trailer stay 0 (JS owns them).
- Players `[0, 8)`: pose `(x, y, z = 0, aim)`; meta `(Kind::Player, anim = 0, tint = player palette[p],
  flags = VISIBLE if connected && alive && in view | TELEPORT if teleport bit | generation << 16)`.
- Projectiles `[8, 8 + cap)`: pose `(x, y, 0.5, rot)`, where `rot = atan2(vy, vx)` is computed only on the spawn
  tick (`teleport == 1`) and kept in a writer-side array `proj_rot: Vec<f32>` (velocity never changes in
  flight); meta `VISIBLE` only when `life > 0` and in view, `TELEPORT` on the spawn tick, `generation << 16`.
- Decos: rocks/trees are static: their pose words are written **once** at construction (and after a world
  reset); per tick only `meta.flags` (visibility) is rewritten. Crates/crystals: full pose + flags each tick.
- Culling: `in view = |x - cam_x| <= half_w && |y - cam_y| <= half_h` (rect already includes margin and the
  entity radius slack of 2 u). Invisible slots keep their last pose (no compaction; v4 §5.2).
  `visible_count` counts VISIBLE bits.
- Stats: `StatsHead { entity_total = 8 + live + count, projectile_count = live, cmds_rejected, events_dropped }`,
  then `PlayerStats` × 8 from `Players`.

Culling never touches `World`, so it cannot change `state_hash` (v4 §5.5).

Perf: ≤ 1 ms wasm for 50k (crates+crystals ≈ 15k full writes, 35k flag-only writes). Allocation: none.

### 7.5 Static image

`write_static` fills `statics` once in `Sim::new` (StaticHeader + walls + spawns + ranges: players,
projectiles, one per deco kind with `count > 0`). `static_version = 1`; it only changes if a future
`reset`/map change rewrites it.

### 7.6 `@repo/sim-wasm` (TS)

```ts
// api.ts: the subset of wasm-bindgen's output the engine uses (hand-written, checked by parity.ts in gates:web)
export interface SimHandle {
  input_ptr(): number; input_cap(): number; push_inputs(n: number): void; step(): void;
  write_snapshot(camX: number, camY: number, halfW: number, halfH: number, flags: number): void;
  snapshot_ptr(): number; snapshot_len(): number; static_ptr(): number; static_len(): number;
  static_version(): number; events_ptr(): number; event_count(): number; tick(): number;
  state_hash_lo(): number; state_hash_hi(): number; free(): void;
}
export interface SimWasmModule {
  createSim(seed: number, tickHz: number, decoCount: number, botMask: number): SimHandle;
  memory(): WebAssembly.Memory;
  contractVersion(): number; fingerprintLo(): number; fingerprintHi(): number;
}
// index.ts
export async function loadSimWasm(): Promise<SimWasmModule>;   // dynamic import of ../pkg/sim.js, await init()
```

`index.ts` imports `../pkg/sim.js` through one `// @ts-ignore -- generated by pnpm generate (pkg/ is gitignored)`
line with a file-scoped ESLint override for `@typescript-eslint/ban-ts-comment`, so `pnpm check` passes on a
fresh clone without a wasm build. `tsconfig.parity.json` includes `parity.ts`
(`const _: SimWasmRaw = raw satisfies …`) and runs in `gates:web` after `build:wasm`, so a drift between the
Rust exports and `api.ts` fails a gate.

---

## 8. `@repo/engine`

### 8.1 Files

```
packages/engine/package.json        @repo/engine; deps @repo/contract, @repo/sim-wasm; exports "./src/index.ts"
packages/engine/tsconfig.json       + "lib": ["es2022","dom","webworker"] where needed (worker file uses /// <reference lib="webworker" />)
packages/engine/src/index.ts        createEngine, types
packages/engine/src/engine.ts       Engine: rAF loop, frame pipeline
packages/engine/src/tier/detect.ts  detectTier()
packages/engine/src/shared/sab-layout.ts   computeSabLayout(), control word indices
packages/engine/src/shared/slot-ring.ts    SlotRingWriter, SlotRingReader (any ArrayBufferLike)
packages/engine/src/shared/input-ring.ts   InputRingWriter (main), InputRingReader (worker)
packages/engine/src/shared/event-ring.ts   EventRingWriter (worker), EventRingReader (main) implements EventCursor
packages/engine/src/shared/protocol.ts     worker messages (discriminated union on `t`)
packages/engine/src/shared/sim-runner.ts   SimRunner: one tick of the worker pipeline, used by worker (A/B) and inline host (D)
packages/engine/src/shared/fixed-step.ts   FixedStep scheduler math (epoch, due ticks, catch-up cap)
packages/engine/src/worker/sim-worker.ts   worker entry
packages/engine/src/host/worker-host.ts    main side of tier A and B
packages/engine/src/host/inline-host.ts    tier D
packages/engine/src/frame/frame-source.ts  FrameSource interface + FramePair
packages/engine/src/frame/ring-source.ts   SAB ring reader source (A, D)
packages/engine/src/frame/pool-source.ts   tier B source
packages/engine/src/clock/sim-clock.ts     SimClock (M3)
packages/engine/src/input/actions.ts       Action enum, ActionState
packages/engine/src/input/bindings.ts      Bindings type + DEFAULT_BINDINGS
packages/engine/src/input/keyboard-mouse.ts KeyboardMouseDevice
packages/engine/src/input/input-sampler.ts InputSampler → Command
packages/engine/src/render/adapter.ts      RendererAdapter and friends
packages/engine/src/perf/frame-stats.ts    FrameStats ring (p50/p95)
```

### 8.2 SAB layout and the slot ring

`computeSabLayout(slotBytes: number, staticBytes: number): SabLayout` (pure, used by worker to allocate and by
main to read; the worker sends the numbers in `ready`):

| Region | Offset | Size |
|---|---|---|
| control (Int32 words) | 0 | 256 B |
| static | 256 | `staticBytes` rounded to 64 |
| input ring | next | 256 × 16 B |
| event ring | next | 1024 × 24 B |
| slot 0..3 | next, each 64-aligned | `slotBytes` each |

Control words (`CTRL.*` in `sab-layout.ts`):

| Word | Name | Writer | Meaning |
|---|---|---|---|
| 0 | `LATEST` | worker | `slot | (seq << 2)`; seq is 30-bit wrapping, -1 = none yet |
| 1 | `HELD` | main | bitmask of slots main is reading |
| 2 | `WRITING` | worker | slot being written, -1 = none |
| 3 | `STATIC_VERSION` | worker | |
| 4 | `WORKER_FLAGS` | worker | 1 running, 2 paused, 4 fatal |
| 5 | `EPOCH_SEQ` | worker | seqlock for words 8–10 (odd = writing) |
| 8–9 | `EPOCH_MS` (Float64 at byte 32) | worker | worker-clock ms of `EPOCH_TICK` |
| 10 | `EPOCH_TICK` | worker | |
| 11 | `TICK_HZ` | worker | |
| 12–15 | `TICK_US_AVG`, `TICK_US_MAX`, `TICKS_DROPPED`, `SNAPS_SKIPPED` | worker | telemetry |
| 16–20 | `CAM_X`, `CAM_Y`, `HALF_W`, `HALF_H` (Float32), `CAM_SEQ` | main | cull rect; a torn read only mis-culls one tick (the margin covers it), so no atomics on the floats |
| 24–26 | `IN_HEAD` (main), `IN_TAIL` (worker), `IN_CAP` | | input ring |
| 28–29 | `EV_WRITE` (worker), `EV_CAP` | | event ring, `EV_WRITE` = total events ever written (wrapping u32) |

```ts
export class SlotRingWriter {          // worker (tier A) or inline host (tier D)
  constructor(sab: ArrayBufferLike, layout: SabLayout);
  /** Picks slot ∉ {latest, held}, claims it in WRITING, re-checks HELD; returns the slot. Never fails with 4 slots. */
  begin(): number;
  /** Atomics.store seq_begin, U8 set of body (bytes 4 .. slotBytes-4) from `src`, Atomics.store seq_end,
   *  Atomics.store LATEST, WRITING = -1. `src` is the precomputed Uint8Array over the wasm slot image. */
  commit(slot: number, src: Uint8Array): void;
}
export class SlotRingReader {          // main
  constructor(sab: ArrayBufferLike, layout: SabLayout);
  readonly views: readonly FrameView[];            // 4, made once
  latest(): number;                                // slot or -1
  tickOf(slot: number): number;                    // header TICK via Atomics.load
  /** Atomics.store HELD = mask; then Atomics.load WRITING; returns mask minus a slot being written. */
  hold(mask: number): number;
  /** seq_begin == seq_end == expected seq (Atomics.load). */
  intact(slot: number): boolean;
  seqOf(slot: number): number;                     // seq_begin
}
```

**Writer protocol (`begin` + `commit`)**

```
cand = first s in 0..3 with s != latestSlot && !(HELD & 1<<s)   // HELD read with Atomics.load
loop (max 4):
  Atomics.store(WRITING, cand)
  h = Atomics.load(HELD)
  if !(h & 1<<cand): break                    // reader will see WRITING before using cand
  cand = next s != latestSlot && !(h & 1<<s)
seq = (seq + 1) & 0x3FFFFFFF
Atomics.store(u32[slot.SEQ_BEGIN], seq)
u8.set(src_body, slot+4)                        // memcpy, precomputed views only
Atomics.store(u32[slot.TRAILER], seq)
Atomics.store(LATEST, slot | seq << 2)
Atomics.store(WRITING, -1)
```

**Reader protocol (per frame, `RingSource.acquire`)**

```
L = latest(); if L < 0 → no frame
pick curr/prev by tick (8.5) from the 4 headers (Atomics.load of TICK; only slots with intact() true)
got = hold(mask(prev)|mask(curr))   // store HELD, then load WRITING; a slot in WRITING is dropped from use
re-check intact(prev), intact(curr) and their ticks; if curr dropped → keep last frame's pair (count `stale`)
```

Why it is safe: `HELD` store → `WRITING` load (reader) and `WRITING` store → `HELD` load (writer) are
seq-cst Atomics, so at least one side sees the other (Dekker). Either the writer avoids the slot, or the
reader sees the claim and does not use it. `seq_begin/seq_end` stays as a second check (counter `torn`,
expected 0). The held mask is kept until the next frame's `hold`, so the renderer may read the views
during `draw`.

### 8.3 Input ring and event ring

```ts
export class InputRingWriter {   // main
  constructor(sab: ArrayBufferLike, layout: SabLayout);
  /** Copies Command.WORDS words from `src[at..]`. false (and dropped++) when full. */
  push(src: Uint32Array, at: number): boolean;
  readonly dropped: number;
}
export class InputRingReader {   // worker
  /** Copies up to `max` commands into `dst` (the wasm input view), word loop, then Atomics.store(IN_TAIL). Returns n. */
  drainInto(dst: Uint32Array, max: number): number;
}
export class EventRingWriter {   // worker: copies sim events (wasm view) into the ring, then Atomics.store(EV_WRITE)
  write(src: Uint32Array, count: number): void;
}
export class EventRingReader implements EventCursor {   // main
  /** Starts at the current EV_WRITE at construction. If write - read > cap: read = write - cap, lost += gap. */
  next(out: Uint32Array, outF32: Float32Array): boolean;
  readonly lost: number;
}
```

Index math is `u32` wrapping: `(head - tail) >>> 0`. Element index = `index & (cap - 1)` (caps are powers of 2).

### 8.4 Worker (`sim-worker.ts`) and `SimRunner`

Messages (`protocol.ts`, discriminated on `t`):

```ts
type ToWorker =
  | { t: 'init'; tier: 'A' | 'B'; seed: number; tickHz: 30 | 60; decoCount: number; botMask: number }
  | { t: 'visibility'; hidden: boolean }
  | { t: 'input'; words: Uint32Array; count: number; cam: Float32Array }     // tier B only, transfer `words.buffer`
  | { t: 'return'; buf: ArrayBuffer }                                        // tier B only, transfer
  | { t: 'stop' };
type FromWorker =
  | { t: 'ready'; timeOrigin: number; sab: SharedArrayBuffer | null; layout: SabLayout; staticBuf: ArrayBuffer | null;
      contract: { version: number; lo: number; hi: number }; slotBytes: number }
  | { t: 'frame'; buf: ArrayBuffer; tick: number; eventCount: number }      // tier B, transfer
  | { t: 'epoch'; epochMs: number; epochTick: number }                      // tier B only (A uses the seqlock)
  | { t: 'fatal'; message: string; stack: string };
```

`SimRunner` (shared by worker and inline host):

```ts
export class SimRunner {
  static async create(cfg: SimConfig): Promise<SimRunner>;     // loadSimWasm, createSim, build wasm views
  readonly slotBytes: number; readonly staticBytes: number;
  /** Rebuilds the 4 wasm views if memory.buffer changed identity (cheap identity compare per call). */
  private refreshViews(): void;
  inputView(): Uint32Array;           // over input_words
  snapshotBytes(): Uint8Array;        // over snap
  eventsView(): Uint32Array;
  staticBytesView(): Uint8Array;
  /** push_inputs(n); step(); write_snapshot(cam, flags). Returns tick. */
  tick(nInputs: number, cam: Float32Array, flags: number): number;
}
```

Tick loop (`FixedStep`), worker side:

- `epochMs = performance.now()`, `epochTick = 0` at start; tick `n` is due at `epochMs + (n - epochTick) * 1000 / hz`.
- `schedule()`: `setTimeout(step, max(0, due - now - 1))`. Browsers clamp nested timeouts to ≥ 4 ms; at 60 Hz
  (16.7 ms) that is fine, the interpolation absorbs ±4 ms jitter.
- `step()`: run all due ticks, **max 3 per wakeup**; beyond that drop the backlog: `TICKS_DROPPED += k`, reset
  epoch to now with `epochTick = current tick`, set RESYNC on the next snapshot, publish the epoch (seqlock in
  A, `epoch` message in B).
- Online (`runNet`), a wakeup that ran several due ticks sets the epoch to the time the **last of them was due**, not to
  the time it woke up: a late timer does not move the picture's clock.
- Per tick, tier A: `n = inputReader.drainInto(runner.inputView(), cap)`; read cam floats from control;
  `runner.tick(n, cam, flags)`; `writer.commit(writer.begin(), runner.snapshotBytes())`; events →
  `EventRingWriter.write`; telemetry (EMA of `performance.now()` deltas, µs, `Atomics.store`).
  Only the **last** due tick of a wakeup writes a snapshot (earlier ones skip `write_snapshot` and the copy);
  events are copied for every tick.
- Tier B: inputs come from the `input` messages received since the last tick, copied into the wasm input view
  (the message arrays are small copies, not transferred, and are dropped after the copy). Snapshot: take a buffer
  from the pool (6 × `slotBytes + eventsBytes`, allocated once); if empty → `SNAPS_SKIPPED++` (sim still
  ticks); copy the slot image + this tick's events (all ticks since the last frame, appended, cap 1024) into
  it; `postMessage({t:'frame', …}, [buf])`.
- `visibility hidden` → stop scheduling, set PAUSED. `visible` → reset epoch to now (no catch-up), set RESYNC on
  the next snapshot.
- Any exception (including a wasm trap from a Rust panic with `panic = "abort"`) → `fatal` message, stop.
  The panic hook already printed the Rust message to the console.

Perf: worker JS overhead per tick ≤ 0.6 ms (one 1.6 MB `Uint8Array.set` ≈ 0.2–0.4 ms; ring/event loops are a
few hundred words). Allocation: none in tier A after `ready`; tier B allocates only `postMessage` wrappers.

### 8.5 Frame sources, pair selection and the clock

```ts
export interface FramePair { prev: FrameView; curr: FrameView; alpha: number; resync: boolean }
export interface FrameSource {
  /** Fills `out` for this frame. false = nothing to draw yet. Never allocates (tier B: see pool-source). */
  acquire(nowMs: number, out: FramePair): boolean;
  readonly events: EventCursor;
  readonly counters: SourceCounters;   // { torn, stale, lost, dropped } plain numbers
  dispose(): void;
}
```

Pair selection (same rule in all tiers, implemented once in `frame-source.ts` as
`selectPair(ticks: ArrayLike<number>, valid: number /*mask*/, renderTick: number, out: {prev, curr}): void`):

- `renderTick` = `clock.drawTick(nowMs, oldest, newest)` (below) or, in M2, `+Infinity` (always newest, `alpha = 1`).
- `curr` = slot with the smallest tick `> renderTick`; `prev` = slot with the largest tick `≤ renderTick`.
- No `curr` (the newest tick is late) → `curr` = the newest and `prev` = the one before it, `alpha > 1`: the picture goes
  on along the newest step, so a run does not stop for a late worker. The clock keeps it within 1.5 ticks of the newest.
  Two frames more than 4 ticks apart are not a step: `prev = curr = newest`, `alpha = 1`. The app multiplies by `alpha` as
  it is and sets 1 for an entity that teleported or is new.
- No `prev` (just resynced or first frame) → `prev = curr`, `alpha = 1`.
- `alpha = (renderTick - prev.tick) / (curr.tick - prev.tick)`, at least 0.
- A frame with RESYNC in `curr.flags` → snap: `prev = curr`, `alpha = 1`, `resync = true`, and the clock
  re-reads the epoch.

`SimClock` (M3):

```ts
export class SimClock {
  /** offsetMs = mainTimeOrigin - workerTimeOrigin (0 in tier D): now_main + offset = worker time. */
  constructor(offsetMs: number, tickHz: number);
  setEpoch(epochMs: number, epochTick: number): void;   // tier B message / tier A seqlock read
  readEpochFrom(ctrl: Int32Array, ctrlF64: Float64Array): void; // seqlock: retry while EPOCH_SEQ odd or changed (max 4)
  /** Fractional sim tick to render: (now - 10 ms + offset - epochMs) * hz / 1000 + epochTick - 1. One tick late, and
   *  PUBLISH_MARGIN_MS more: the worker publishes a tick a few ms after it was due. `now` is the rAF timestamp. */
  renderTick(nowMs: number): number;
  /** `renderTick` for a frame that is drawn, once a frame: never back, seldom a leap (below). `oldest` and `newest`:
   *  the ticks there are (`oldestTick`, `newestTick`). */
  drawTick(nowMs: number, oldest: number, newest: number): number;
}
```

`drawTick` keeps the picture's time even when the epoch moves (a late wakeup, a dropped backlog, a corrected input clock).
It goes on from the tick it drew last by the time gone by, and takes a difference to `renderTick` out slowly: 15 % slower
while the picture is ahead, 25 % faster while it is behind, and faster still past 1.75 ticks behind (a third of the ticks
past the first, per tick). It leaps only to the oldest frame left. More than 2 ticks ahead or 10 behind, or a frame over
250 ms, is taken at once. [performance.md](../performance.md#a-long-run-on-a-phone-2026-12-03).

`performance.timeOrigin` differs between worker and main (v4 §4.2), hence the offset. The worker's
`timeOrigin` arrives in `ready`. All math in f64 (deviation 13).

Tier B pool source (`pool-source.ts`): keeps up to 6 received frames in a fixed array sorted by tick; each
arrival makes one `FrameView` over the new `ArrayBuffer` (transfer gives a new object, so a view per frame is
unavoidable in tier B) and drains that frame's events into a fixed main-side event queue (cap 1024) that
backs `events`. After selection, every buffer older than `prev` is posted back with `{t:'return'}`. Never
holds more than 4 (2 in use + newest + 1 spare); extras are returned at once.

Tier D (`inline-host.ts`): `SimRunner` on main, a `SlotRingWriter`/`Reader` over a plain `ArrayBuffer`
(Atomics work on non-shared Int32Array), `FixedStep` driven from the rAF callback before `acquire`
(max 3 ticks per frame). Debug hook `stepTicks(n)` for tests (runs `n` ticks synchronously, writes a snapshot).

### 8.6 Engine and the frame pipeline

```ts
export type Tier = 'A' | 'B' | 'D';
export interface SimConfig { seed: number; tickHz: 30 | 60; decoCount: number; botMask: number }
export interface EngineOptions {
  canvas: HTMLCanvasElement;
  renderer: RendererAdapter | Promise<RendererAdapter>; // a promise: the host starts while its chunk loads
  rendererOptions: RendererOptions;
  sim: SimConfig;
  tier?: Tier;                                // default detectTier(); `?tier=A|B|D` overrides (debug/tests)
  frameRate?: number;                         // frames a second to draw (a cap); 0 or absent: every rAF tick
  onFrame(ctx: FrameContext): void;           // app: camera, input, HUD. Called after acquire, before draw
  onFatal(err: EngineFatal): void;
}
export interface FrameContext {
  readonly pair: FramePair; readonly nowMs: number; readonly frameMs: number;
  readonly events: EventCursor; readonly static: StaticView | null;
  readonly perf: EnginePerf; readonly tier: Tier;
}
export interface EnginePerf {           // one object, mutated in place
  fps: number; frameP50: number; frameP95: number; acquireMs: number; drawMs: number;
  tickUsAvg: number; tickUsMax: number; ticksDropped: number; snapsSkipped: number;
  torn: number; stale: number; eventsLost: number; inputDropped: number;
}
export interface Engine {
  readonly tier: Tier;
  readonly input: InputSampler;
  /** World-space cull rect including margin. Written to control words (A/D) or the next input message (B). */
  setCullRect(cx: number, cy: number, halfW: number, halfH: number): void;
  /** The frame cap (`FramePacer`, `clock/frame-pacer.ts`); 0: every rAF tick. */
  setFrameRate(fps: number): void;
  start(): void; stop(): void; dispose(): void;
  stepTicks?(n: number): void;            // tier D only
}
export async function createEngine(opts: EngineOptions): Promise<Engine>;
export function detectTier(): Tier;       // crossOriginIsolated && typeof SharedArrayBuffer === 'function' ? 'A' : 'B'
```

`createEngine`: detect tier → side by side, (start host (worker A/B or inline D) → wait `ready` → build views)
and (await the renderer → `renderer.init(canvas, opts)`) → assert contract (`FrameView.assertContract` +
`loadSimWasm` versions; mismatch → `onFatal({kind:'contract', …})`) → return. `start()` begins rAF; the first
frame calls `renderer.applyStatic(staticView)`. A failure on either side disposes the other.

Per rAF frame (`engine.ts`), in this order:

0. The next `requestAnimationFrame` is asked for first. Nothing more is done while `document.hidden` (a browser that
   still runs rAF for a hidden page, or a page told it is hidden), nor on a tick the frame cap skips:
   `FramePacer.due(now)`: a cap that is a whole number of display ticks (within 0.1 of one: 60 at 60 or 61 Hz, 60 at
   120 Hz, 30 at 59.94 Hz) draws once that many refreshes have gone by since the last drawn one, so the frame time never
   alternates (16.7 and 33 ms) when the display's rate is a hair off the cap. The refreshes are told by the time since
   then, not by counting the rAF calls: one that rAF missed counts, or a 30 cap would draw a 50 ms frame after it. The
   display's period is a mean over the rAF intervals in which a late call and the early one after it make two refreshes,
   and falls only when many pairs of intervals are short: WebKit gives the call's own time, which jitters by 10 ms. Any
   other cap draws the rAF ticks nearest a steady `1000 / fps` cadence, with half a display period of slack (a 60 cap at
   144 Hz draws every 2nd or 3rd tick), and no burst after a hitch. The app sets the cap from the Frame rate setting (30,
   60 (the default), unlimited) and lowers it to 30 on quiet screens (the title and hero list, the Esc menu, Settings,
   Account and the zone map over the world, a window without focus); `docs/performance.md` "Heat" has the measured cost.
1. `now = performance.now()`; tier D: `inline.advance(now)`.
2. `source.acquire(now, pair)`; if false → `requestAnimationFrame` and return.
3. If `curr.staticVersion !== lastStatic` → `renderer.applyStatic(staticView)`.
4. `opts.onFrame(ctx)` (app: camera follow, `renderer.setCamera`, `engine.setCullRect`, `input.sample()`,
   HUD tick at 12 Hz).
5. `renderer.draw(pair.prev, pair.curr, pair.alpha)`.
6. perf counters (`performance.now()` deltas into `FrameStats`), `performance.mark` only when the debug flag
   is set.

`document.visibilitychange` → `{t:'visibility'}` (A/B) or pause FixedStep (D). rAF stops by itself; shown again,
the frame clock and the pacer start afresh.

Fatal (`worker.onerror`, `fatal` message, contract mismatch, renderer device lost without recovery) →
`stop()` and `onFatal`. The app shows an overlay with a reload button (minimal M3 recovery).

Budget: steps 1–3 ≤ 0.05 ms; the engine itself adds ≤ 0.1 ms per frame. Allocation: none in tier A/D.

### 8.7 Renderer adapter interface (`render/adapter.ts`)

v4 §6 interface plus the camera and picking methods the arena needs.

```ts
export interface RendererOptions {
  dpr: number;
  backend?: 'auto' | 'webgl2' | 'webgpu';   // three: auto picks WebGPU when available; pixi ignores webgpu (flag only)
  antialias: boolean;
  debug: boolean;
}
export interface CameraState {               // world units; renderers map sim (x, y, z) to their axes
  targetX: number; targetY: number;
  zoom: number;                              // world units visible vertically
  tilt: number;                              // radians from straight down (three only; pixi ignores)
}
export interface ViewRect { cx: number; cy: number; halfW: number; halfH: number }   // world AABB of the view
export interface RenderStats { drawCalls: number; triangles: number; uploadMs: number; backend: string }

export interface RendererAdapter {
  init(canvas: HTMLCanvasElement, opts: RendererOptions): Promise<void>;
  applyStatic(view: StaticView): void;                        // builds ground, walls, per-range meshes
  draw(prev: FrameView, curr: FrameView, alpha: number): void;
  resize(w: number, h: number, dpr: number): void;            // CSS px
  setCamera(cam: Readonly<CameraState>): void;
  /** World AABB visible on screen, written into `out` (no allocation). */
  viewRect(out: ViewRect): void;
  /** Screen CSS px -> world point on the ground plane, into `out` (length 2). false if it misses. */
  screenToWorld(sx: number, sy: number, out: Float32Array): boolean;
  stats(out: RenderStats): void;
  onDeviceLost?(cb: () => void): void;
  dispose(): void;
}
```

Renderer `draw` contract (both renderers):

- Upload policy per instance range (players, projectiles, each deco kind): keep `uploadedPrevSeq`,
  `uploadedCurrSeq`. Same pair as last frame → upload nothing, only set `alpha`. `prev.seq === uploadedCurrSeq`
  (the usual one-tick advance) → swap the prev/curr GPU buffers (ping-pong) and upload only `curr`. Otherwise
  upload both.
- Upload = one `set`/`bufferSubData` per block per range: pose range `pose.subarray(start*4, (start+count)*4)`
  and meta range, **subarrays made once in `applyStatic`** for each of the 4 slot views (and per tier-B frame
  view: a tiny per-view cache keyed by the view object, reset when the view changes).
- Shader per instance: `g = (metaPrev.flags >>> 16) == (metaCurr.flags >>> 16) && !(metaCurr.flags & TELEPORT)`;
  `a = g ? alpha : 1`; `pos = mix(prevPos, currPos, a)`; `rot = prevRot + angleDiff(prevRot, currRot) * a`
  (`angleDiff` = `mod(d + PI, TAU) - PI`); invisible (`!(metaCurr.flags & VISIBLE)`) → collapse the vertex
  (`gl_Position = vec4(2.0, 2.0, 2.0, 1.0)`, outside clip); tint unpacked from `0xRRGGBBAA`.
- If a browser rejects SAB-backed views in `bufferSubData`/`writeBuffer` (WebGL2 and WebGPU allow shared views
  per spec; verify per engine), copy into a per-range staging array made in `applyStatic` first. Detect once at
  init with a 16-byte probe upload.

---

## 9. Input → Command

### 9.1 Files

`packages/engine/src/input/{actions,input-sampler}.ts`. The keyboard, mouse and touch input of the MMO is the app's
(v4 §13: the input map is the app's): `apps/web/src/features/mmo/mmo-zone.ts` and, for touch, §9.5.

### 9.2 Types

```ts
export const Action = { MoveUp: 0, MoveDown: 1, MoveLeft: 2, MoveRight: 3, Fire: 4, ToggleDebug: 5 } as const;
export type Action = (typeof Action)[keyof typeof Action];
export const ACTION_COUNT = 6;

export interface Bindings {                     // plain data; saved to localStorage by the app (rebind = later)
  keys: Readonly<Record<string, Action>>;       // KeyboardEvent.code -> action, e.g. KeyW -> MoveUp
  mouseButtons: Readonly<Record<number, Action>>; // 0 -> Fire
}
export const DEFAULT_BINDINGS: Bindings;        // WASD + arrows, Space and mouse 0 = Fire, F3 = ToggleDebug

export class ActionState {
  readonly down: Uint8Array;                    // ACTION_COUNT
  readonly pressed: Uint8Array;                 // edge since last sample, cleared by sampler
  pointerX: number; pointerY: number;           // CSS px relative to canvas
  moveX: number; moveY: number;                 // analog move, length <= 1, sim axes (y up)
  aimSource: AimSource;                         // Pointer (mouse) | Direction (touch stick)
  aimX: number; aimY: number;                   // Direction: unit vector, sim axes; (0, 0) = keep facing
}
export interface InputDevice { attach(target: HTMLElement, state: ActionState): void; detach(): void }
export class KeyboardMouseDevice implements InputDevice { constructor(bindings: Bindings) }
// listeners added once in attach; handlers write into ActionState only (lookups in a Map built at construction,
// event.code string comes from the browser, nothing allocated by us). Window blur → clear all `down`.
// contextmenu prevented on the canvas. Pointer events with pointerType 'touch' are ignored (touch is the MMO's, §9.5).
// Gamepad devices implement the same interface later (M9).

export class InputSampler {
  constructor(state: ActionState, sink: CommandSink, player: number);
  /** aimWorldX/Y: pointer projected to world; selfX/Y: own interpolated position. Packs a Command into a
   *  preallocated Uint32Array(4) and sends it only if any word differs from the last sent (or 500 ms passed). */
  sample(aimWorldX: number, aimWorldY: number, selfX: number, selfY: number): void;
  readonly state: ActionState;
}
export interface CommandSink { push(words: Uint32Array, at: number): boolean }   // InputRingWriter, or tier-B batcher
```

### 9.3 Mapping

- `moveX = right - left`, `moveY = up - down` (sim y up; renderers map it), normalized when both set
  (`* Math.SQRT1_2`), then `packInput` quantizes to i16. With no Move* action held, the analog
  `state.moveX/moveY` is used as is (the sim clamps the length, it does not normalise, so a half-pushed
  stick walks at half speed).
- With `AimSource.Direction` the app does not call `screenToWorld`: the aim point is own position +
  direction × 8 u, or the current facing while the direction is (0, 0). Same for 2D and 3D; under the 3D
  tilt a diagonal drag is read on the ground plane, not along its foreshortened screen angle.
- `aim = Math.atan2(aimWorldY - selfY, aimWorldX - selfX)` (TS math is fine: the value is quantized before it
  enters the sim, and the sim only sees the u16).
- `buttons = FIRE` while Fire is down **or** was pressed since the last sample.
- Tier B sink batches the commands of a frame into a preallocated `Uint32Array(64*4)`, posted with the camera in
  one `input` message per frame **only when non-empty or the camera moved** (copy, not transfer, of a small
  array: one allocation per message, accepted exception).

### 9.4 Perf and allocation

`sample` ≤ 0.02 ms, zero allocation (comparisons over 4 words). Inputs are sent on change, so the input ring
sees a few commands per second when idle and ≤ 1 per frame when active.

### 9.5 Touch (mobile web)

Phones and tablets play the MMO with their fingers (issue 122), held upright or sideways, as the phone is held
(Orientation and Upright, below). Files: `features/mmo/touch-mode.ts` (the mode), `touch-ui.tsx` (stick, Attack,
Talk / Use, next target, evade), `app/legacy-rotated.ts` (clears what the removed rotated mode left), `target-pick.ts` (the shared picker), the finger handlers in `mmo-zone.ts`, and the
`body.touch` rules of the vendored `features/world/styles` and of `mmo.css`. The desktop layout and input do not
change.

- **Mode.** On when `(pointer: coarse)` matches at start or a finger touches the page; off on a mouse press or a key
  outside a text field (a phone's own keyboard sends keys while writing). `?touch=1` and `?touch=0` hold it either
  way. No user-agent sniffing. It sets `body.touch`, which every touch rule keys off, and the `touchMode` signal.
- **Moving.** A floating stick in the left part of the screen (the base comes up under the finger, dead zone 20 %)
  walks the hero relative to the camera, as WASD does. What the finger holds is the page's, not the zone's (`stick` in
  `touch-mode.ts`): a finger that keeps still through a gate runs on in the new zone, for it sends no event there. A quick
  tap on the stick's area (≤ 300 ms, ≤ 10 px) still taps
  the ground there. A tap on the ground walks there, a tap on a person walks up and talks (the click-talk path), a tap
  on a monster targets it, a tap on a drop picks it up.
- **Quest objects.** A click or a tap on a board, a book, a plate or the ring of such a spot (any `interact` or puzzle
  use of the active quests) walks up and uses it, as E does when standing there (`Quests.useAt`, `goalUse` in the zone
  loop). The same holds with a mouse.
- **Fighting.** A big Attack button on the right: it swings at the targeted player while the hero may hurt them
  (below), else takes the monster of the target rule (**Keeping a target**, below: the current one or a nearer one, a
  new pick within 9 u and on the screen), targets it with pursue and lets auto-attack run. A foe is a live monster, and in PK a hostile player as well (the
  pickers below). In a duel the opponent comes first, before any monster, the targeted one too (within 40 u). **It
  never talks or uses**, near a person or a quest object too, and it does nothing while a dialogue is open (the dialogue
  covers it). Around it: 3, 4 or 5 small skill buttons (default 5, slots 1–5; slot 0 is never drawn on touch since Attack
  always casts it; each count is laid out around the big button nearest the thumb first, sideways and upright; hidden
  slots keep their skills in the save and on desktop, and are marked in the skill panel while slot 0 says it is the
  Attack button), potions R and F, evade (dashes along the stick, or the facing) and next target (Tab). Any visible slot
  1–5 may be placed on the big button (`touch-big-skill`, acting on press via `quick-tap.ts`); Attack then moves to that
  slot's small button, falling back to Attack on the big button when the slot is empty or hidden by the count.
- **Talk / Use.** A button of its own, shown only while the interact prompt shows: a speech bubble for a person, a
  gem for a thing, `data-testid="touch-use"`, labelled "Talk or use". It has its own place, above skill 4 (above skill 3 and
  beside next target when upright), so it comes up without moving or covering a control and nothing else sits
  there while it is hidden; at least 44 px, whatever the screen. It does what E does (`interact`). In a fight (a live
  monster target within 16 u, or a hit given or taken in the last 4 s: `hud.fight`) it is dimmed but live. Tapping
  the person, or the prompt line, still works. **Who the prompt names** (`npc-pick.ts`, the same pick for E): of
  the people within 3.75 u (a companion never), one with a quest for this player (`npcMarks`) before one with none,
  the nearest among equals; unless the hero stands within 1.5 u of one with none and the quest person is 1.5 u or
  more farther (so a shop beside a quest giver still works). The one named holds a little longer (a 0.5 u bonus, 0.15 u of
  reach, 0.4 u on the exception's limits), so it does not flicker while the hero stands still.
- **Players.** A tap on a player targets them as a left click does (the frame and its "⋯" button show); a long press
  (500 ms, ≤ 10 px) or the "⋯" opens the player menu. Targeting a player tells the server "no target" (`0xffff`): it
  takes monsters only, and a cast with no target named falls back to its last one, so a stale monster target would
  take a cast meant for the player.
- **Player menu.** On touch the player menu is a full sheet like the others (`PlayerSheet`, see Sheets): the name and
  level as its title, the ✕ on the right, the buttons (duel, vendetta, party, guild, whisper, follow, mute) in a grid
  of equal 44 px cells from the top, four or five to a row held sideways, so all show at 667 × 290 with no scrolling.
  A button that acts closes it (its confirm, the chat or the walk takes over; whisper unfolds the chat); mute keeps
  it open; the target stays. With a mouse it stays the card in the centre column.
- **Dropping the target.** The target frame has a ✕ on touch (a finger has no Esc): it drops the target, on the
  server too. A tap on open ground does not: it is tap-to-move, and a fight moves often (kiting, stepping out of a
  telegraph), so a ground tap that also dropped the target would lose it every time. With a mouse the frame has no ✕
  and Esc and a click are unchanged. The ✕ is a 44 px square at the frame's right edge; on a player the "⋯" is the
  same square beside it, left of it. The name and life bar end before them (a long name is cut with an ellipsis).
- **Camera.** A one-finger drag that starts on open ground turns the view; two fingers turn it (each adds half its
  move) and a pinch zooms. Finger state is preallocated; the handlers allocate nothing. Under the camera view setting
  (§9.7) a phone starts in 'Tự do', unlocked: a drag turns and tilts the view as above.
- **HUD.** Sized by the landscape unit `--u` of the vendored sheet, inside the safe areas (`--sl/--sr/--st/--sb`).
  A player frame with the menu row under it, the minimap with the zone's name folded into its foot (no clock), and a
  quest tracker that is a compact summary (the current quest and its next objective, never clipped); the chat is a
  button, with the last 3 lines as bare text above it (the chat preview), until opened as a sheet on the left; the interact prompt is one big button. Social, House, PK
  mode, Ladders and the mail count are rows of the menu sheet (`TouchMenuRows`), whose button shows the alert dot for
  mail and invites, so only the minimap (and the PK timer under it) sits over the skills. Below 330 px tall (Safari's
  bars on an iPhone held sideways) the left column moves up and its buttons shrink to 38 px. Nothing overlaps the
  controls or another plate, and nothing leaves the screen (`pnpm e2e mobile` measures it at 667 × 290, 690 × 300,
  874 × 286, 844 × 300, 667 × 375, 844 × 390, 932 × 430 and 1180 × 820).
- **Compact HUD** ('Giao diện gọn', on by default). The frame is a slim strip (about 40 px tall, at most
  `min(28vw, 184px)` wide): a level badge, thin HP and MP bars with their numbers inside, an XP line and a gold chip;
  a tap on it opens the character sheet. The menu row keeps two 36 px icon buttons, bag and menu; the character
  sheet, skills, journal, map and fullscreen become rows of the menu sheet (`TouchHudRows`), and the menu button
  carries their red dots (stat or skill points). The minimap is smaller and also opens the map. The tracker is a
  chip. The HUD (frame, menu, tracker, minimap, chat, party, pets, PK timer) covers at most 13 % of a 667 × 290 screen
  (`pnpm e2e mobile` measures the union: 12.8 % there, 7.5 % at 844 × 390; the full HUD 31 % and 21.5 %).
- **Party frame** (§11.1). Folded by default: one pill under the frame (in the compact HUD under the tracker chip),
  "Tổ đội 2/5" with the leader's ★ and one mark per member (a short HP bar while in sight, a dot otherwise), 34 px
  tall (32 px below 330 px). A tap on the header unfolds it, a second folds it again. Unfolded it keeps the width of
  the player frame and the tracker above it and fits that box: one header line (★, "Tổ đội 1/5", the ✉ badge, one
  small "⋯"), one line per member (the name, "Cấp n" at its end, or the zone or "Ngoại tuyến" when not here, and a thin
  HP bar under it; the whole row is the button), and alone "Chỉ có bạn" with a small Mời. Nothing wraps, nothing
  leaves its sides, no scroll bar shows. It ends above the stick's resting base (`--stick-top - --party-top`) and
  many rows scroll. In the full HUD
  the tracker moves under the pill, and hides while the frame is unfolded (below 330 px tall it hides whenever there
  is a party). A member's second tap opens their Details card (§11.2) as a sheet like the player menu; the "⋯" opens
  the player's own actions as a sheet (`#party-member-sheet`: Mở Tổ đội & Bang, Mời, Rời đội). `pnpm e2e mobile`
  checks it at 844 × 390, 667 × 290 and 932 × 430, alone and with three, in the compact and the full HUD.
- **Pet strip** (a tamer's companions, `pets-ui.tsx`). One strip the party frame's width under the pill (or where the
  pill would be). The companions stand side by side, each its name with a thin life bar under it: a lone one also shows
  "Gắn bó n" (or "Trở lại sau ns"); in company only a fallen or sold one keeps that countdown, in the name's place.
  Under them the four orders fill a row of their own as joined icon buttons (30 px tall), Tấn công | Phòng thủ | Gọi về
  and "Về phố" apart, each with its word for screen readers and its hint as the title; the order in force is filled (a
  tapped button keeps no hover fill). A free slot shows its hint only while no companion is out. The strip is about
  66 px tall with one companion or three; at 300 px tall or less (Safari's bars) it draws tighter (about 46 px, 24 px
  buttons), so all of it stays above the stick under a party pill. It never reaches the stick (past that it would
  scroll). It hides while the party frame is unfolded. Held upright the banner column starts under it. The mouse HUD
  keeps its frame with worded buttons. `pnpm e2e mobile` checks it at 844 × 390, 667 × 375, 568 × 320, 667 × 290,
  390 × 844 and 375 × 667, alone and under a party of three (at most 80 px, no order cut, clear of the stick, the
  skills, Attack, the chat button and the party frame, the orders by taps) and the mouse frame at 1280 × 720.
- **Touch settings.** A section of the settings panel shown only in touch mode (`TouchSection`, rows in `TOUCH_ROWS`;
  a new switch is one more row): 'Giao diện gọn' (`compactHud`, on) and 'Ẩn khung nhân vật' (`hideFrame`, off), `'Số nút kỹ năng'` (`skillButtons`: 3, 4 or 5, default 5), `'Nút lớn'` (`bigButton`: `'attack'` or a bar slot 1–5; a stored 0 falls back to `'attack'`) with a live preview of the cluster and `'Về mặc định'`, then
  the camera view rows of §9.7 ('Góc nhìn' Tự do, 'Khóa xoay' off). They belong to the device: localStorage `mmo.touch.v1` (`mmo-settings.ts`, in try/catch),
  never sent to the account or the server, so a phone and a desktop on the same account keep their own. They show as
  `body.hud-compact`, `body.no-frame` and `body.skill-count-{3,4,5}`, set only while touch mode is on. With the frame hidden, the hero's own HP
  bar shows over its head (`avatar-plates.ts` `ownBar`), as other players' do.
- **Sheets.** Every panel and dialog opens as a full-screen sheet inside the safe area: a compact header with a 40 px
  close button, a body that scrolls inside the sheet, buttons and rows at least 36 px tall, and two columns where the
  width allows (character, bag, settings, journal, shop, market, house). That covers the character sheet, bag,
  skills, journal, menu, settings, Social, House, PK, ladders, mail, shop, market, crafting, tiers, rifts, an NPC's
  talk, the quest board, the player menu, and the confirm and death cards (cards, sized to their content and centred, scroll when
  taller than the screen). While a sheet is open the HUD (`#ui`) is hidden. The bag sheet keeps a tapped item's compare (Equip, the
  ▲/▼ changes, then the two cards) in a sheet held to the bottom of its body, so a tap needs no scroll; sideways the
  paper doll sits left of the bag and that sheet stays under half the height. Touch never needs a double tap. `pnpm e2e mobile` opens each at
  667 × 290 and 844 × 390 (some at 932 × 430 and 1180 × 820) and checks it fits the viewport, scrolls, has no HUD
  over it and no button under 36 px.
- **Chat preview.** With the sheet closed, bare text over the game above the chat button always
  shows the last 3 lines of the 'Tất cả' view (`ChatPreview`, `chat-preview.tsx`; owner's request 2026-11-30,
  replacing the fading feed of PR #155, whose lines vanished before a player read them), as on a MOBA phone: newest at
  the bottom, each "[Thế giới] Name: text" in its channel's colour (the table below), at most two rows, then an
  ellipsis. It has no plate and no border (the owner's phone report, issue #258): a paper halo behind the glyphs
  keeps it readable over the map (with 'high contrast', a paper highlight as wide as each line's words), and a row is
  16 px. "The plate" below is its box, which is not painted. With no line yet it shows one dim hint ('Chưa ai nói gì — chạm để chat'). It shows player lines
  only (say, yell, World and zone, party and raid, guild, whispers, ours included) and the client-made lines with a link
  (the welcome whisper about the community group, and the reminder): those show whole, unclamped, for 10 s after they arrived, then
  two rows like the others. A newest line taller than the box on its own scrolls inside it. Other system lines are toasts already or
  answers to a line typed in the sheet, offline replies answer the sheet's whisper, and login lines ("X vừa vào game")
  would crowd it on a busy World, so those stay in the sheet. It reads the chat log, so a muted player ('Chặn chat')
  never shows and muting one removes theirs. A tap anywhere on it opens the sheet on 'Tất cả' (whatever tab was picked
  before); the "Trò chuyện" button stays beside the stick, as the button the player knows and the one that closes the
  sheet. A chevron strip down its right edge folds it to the newest line and back, kept per device
  (`localStorage` `mmo.chat.fold`, never synced). A small "+N" on its top edge counts the player lines since the sheet
  last closed that it does not show (none on entry: the history is not counted). A line that arrives lights up once
  (a 1.4 s CSS background fade, none with reduced motion). It renders on a chat line, on the sheet opening or closing
  and on a fold, never per frame. It hides while the sheet is open and with any other sheet or dialogue (the HUD
  hides). Only the plate takes taps: the game around it does. It sits over the quest arrow (§9.6), which circles the
  hero and crosses it at some angles, so a tap on it always opens the chat. Its box is CSS variables on `body.touch`
  (`--chat-feed-left`, `--chat-feed-bottom`, `--chat-feed-w`, `--chat-feed-h`): from the chat button's left edge (right
  of the stick's resting place), above the button, `min(36vw, 300px)` wide (never reaching the tonics, 72 u from the right) and at most `min(30vh, 136px)` tall, an
  older line that does not fit hidden (`fitLines`, run after a render and on a resize; below 330 px tall the height is
  `min(26vh, 136px)`, so it stays under the top slot's banners); while the interact prompt shows, the plate starts above
  it (`--chat-feed-lift`, 52 px) and keeps its 3 lines (the height grows by the lift), but below 330 px tall it keeps
  the same top edge, which leaves one line on a 290 px screen. Below 330 px tall with
  the full HUD (compact off) the quest tracker reaches down to that prompt, so the plate starts right of the left
  column (246 px) and is `min(26vw, 180px)` wide, clear of the potions. While the party or pet
  frame is in the left column (folded to its pill or open down to the stick), the plate starts right of it (`--frame-w`
  + 18 px) and is `min(30vw, 260px)` wide, ending 4 px or more before the tonics. Held upright (the upright HUD) the bottom is the controls' and the
  banner column (target, toasts, first steps, the talk prompt) stacks up from them, so the plate hangs from the top of
  that column instead, on the left under the left column (`--plate-top`: `--banner-top`, under the tracker chip, the
  party pill and the pet strip), `min(70vw, 300px)` wide (273 px at 390, 262 px at 375), never squeezed beside the
  column; under an open party frame (46 px and 37 px a row: the other members) it moves below the frame, at most so low that
  116 px stay for the banners over the controls, and the frame's rows scroll above it. The banner column starts under
  the plate (`--chat-preview-h`: its cap, `min(18vh, 136px)` + 4 px, whatever the lines), so a tall stack is cut there rather than laid over it. `pnpm e2e
  mobile` checks the hint on an empty log and three lines of three channels in order (over bright stone at noon and a
  dark night, 844 × 390, 667 × 290, 667 × 375 and 568 × 320, upright at 390 × 844 and 375 × 667), clear of the stick, skills, frame, menu,
  tracker, party, target, prompt and minimap (`hudOverlaps` counts the plate as a plate at every size it checks), still
  there 11 s after a line, the fold, a tap opening the sheet on 'Tất cả' from Gần with the plate gone, and "+3" after
  six new lines; `pnpm e2e party-chat` that it stays clear of a party of two's frame (folded and open) and of a tamer's
  party of three with its companion card out, sideways and upright; the mobile flow's pet step that upright, with
  a pet out alone, under a party pill of three and under the open party frame, the plate is at least 240 px wide, below
  the left column and clear of it, the controls and the banners.
- **Chat channels.** The chat opens on the 'Tất cả' (All) tab on a desktop and a phone: every channel in time order,
  each line with its channel tag ("[Gần]", "[Tổ đội]", "[Bang]", "[Mật]", "[Thế giới]", "[Hệ thống]") in its
  channel's colour. The other tabs are filters and keep their unread dots; All never shows one. In All a picker
  before the field ('Gửi vào kênh') sends on Gần, Tổ đội, Bang or Thế giới: Gần at first, then the last one picked on
  this device (localStorage `mmo.chat.send`, in try/catch); `/w Name text` and a tap on a speaker's name still open
  the whisper. The colours (`--chat-*` in mmo.css), shared by the log and the preview, with their contrast on the paper
  the log is printed on (`--paper` #f1ebdc), which is also the preview's halo:

  | Channel                    | Colour                | Contrast |
  | -------------------------- | --------------------- | -------- |
  | Gần (say)                  | `--ink` #4a2e18       | 10.4:1   |
  | Gần (yell)                 | `--red-ink` #b3341f   | 5.2:1    |
  | Tổ đội (party, raid)       | `--blue-ink` #48608f  | 5.3:1    |
  | Bang (guild)               | `--green-ink` #3d7332 | 4.8:1    |
  | Mật (whisper)              | #7a3b8f               | 6.2:1    |
  | Thế giới (World, zone)     | #8a5a2b               | 4.9:1    |
  | Hệ thống (system, offline) | `--dim` #7a5f48       | 5.0:1    |

  On the desktop the six tabs and the online list's button share one row as wide as the log (`pnpm e2e
  online-panel` at 1280 × 720 and 1150 × 500). The desktop log is a box as tall as eight single lines of its paper
  style: it holds the whole kept history of the tab (50 lines), newest at the bottom, and scrolls with the wheel or the
  trackpad. It follows new lines while the player is at its end and stays put when they scrolled up (the sheet's
  rule, `atEnd`). Only that box takes the pointer: over it the wheel scrolls the log and never zooms the camera (the
  camera's wheel listener is on the canvas, which the event does not reach), and a click on a speaker's name or on a
  link in a line works as in the sheet. `pnpm e2e map-chat` checks this with 25 lines.
- **Shared location (issue 305, mmo.md §11.1).** The pin button (📍) beside the chat field, on a desktop and in the
  phone's sheet, lights up and sends the next line with the hero's position (the line may then have no words); `/pos
  words` or `/loc words` does the same in one go; the map's 'Chia sẻ vị trí' closes the map and opens the chat with
  the pin lit. It goes on the channel the line goes to (World first: Thế giới sends on the zone channel). Not in the jail
  or the arena; one per 10 s (a toast says how long to wait). In a dungeon, rift or lair it shares the door the hero
  came in by (`Social.leftZone`). A line with a token (`chat-share.ts` `splitShare`, once per line as it arrives, and
  for kept lines) shows a chip before its words: 📍, the zone's name from the content text and the point, or "(trong
  hầm ngục)", in the reader's language; its title is 'Xem trên bản đồ'. One click on the chip shows the place on the
  map (there is no menu: its buttons broke the line's layout). In this zone the map opens centred on the point with
  the walk pin there; in another zone (the map draws only this one) the way there is shown (auto-walk `guide`, gate
  by gate, §9.6) and the map opens on the route. The say bubble shows the words, or 📍 alone; the preview a 📍
  before the words. `pnpm e2e map-chat` shares in World from the map and opens the other player's map on the pin.
- **Chat sheet.** Folded, the chat is a button (and the preview above it). Opened, it is a sheet on the left (at most 440 px
  wide, the full height of the safe area) with the other sheets' title row ('Trò chuyện' in 20 px and a 44 px close
  button). The log fills the height between that row and the tabs and scrolls: it opens on the newest line, which
  sits at the bottom next to the tabs and the input, and follows new lines unless the player scrolled up. It holds the
  whole kept history of the tab (50 lines, as the desktop log does). The lines are plain and left-aligned, time,
  name, then text, as on the desktop, system lines too. The channel tabs and the online list's button are 44 px tall
  and stay on one row, which scrolls sideways if it does not fit. The input asks the keyboard for a Send key
  (`enterkeyhint="send"`), and a Send button ('Gửi', 44 px tall) beside it sends the line as Enter does, empties the
  field and keeps the focus there, so the keyboard stays up; it is pale while the field is empty, never `disabled`
  (a disabled default button stops the form's implicit submit). The field, the picker, the pin and the Send button are 44 px
  tall, the field's text 16 px (a smaller one makes iOS zoom the page). `pnpm e2e mobile` checks this at 844 × 390 and
  667 × 290 with login lines and player lines, `pnpm e2e online-panel` the Send button.
- **Chat and the keyboard** (`features/mmo/chat-send.ts`, `chat-keyboard.ts`, `shared/keyboard-viewport.ts`; the
  reasons are in decisions.md, 2026-12-02).
  - *Enter sends on the first press.* `keydown` is handled explicitly and reads the field's own `value` (never the
    draft signal), and a touch send reads it one task later so a commit that follows the key lands first. A desktop
    IME's Enter that only confirms a composition (`isComposing`, keyCode 229, or between `compositionstart` and
    `compositionend`) does not send; on a touch page the Return key is the Send key and always sends. One guard (a send
    on its way, 250 ms since the last) keeps a press that comes by `keydown`, `beforeinput` and `submit` from sending
    twice, and a late `compositionend` or `input` repeating the line just sent (within 400 ms) is dropped. Enter on
    an empty field (pin not armed), Escape, the ✕ and a tap outside the sheet close the keyboard. The pure decision is
    unit tested (`pnpm --filter web test:chat`).
  - *Keyboard up.* On iOS and Chrome for Android the keyboard shrinks the visual viewport and leaves the layout
    viewport alone, so while the chat field has the focus `chat-keyboard.ts` reads `visualViewport` (only if it
    exists; `resize` and `scroll` events, no frame work) and sets `--vv-top`, `--vv-h`, `--kb-b` on `<body>` with
    `body.kb-up` (a keyboard of at least 100 px) and `body.kb-compact` (less than 340 px visible, landscape). The sheet
    then sits right on the keyboard: the composer is its last row, the log above it uses the height that is left and
    stays on its newest line. Compact: the title row and the tabs fold, the composer is one row (channel, field, pin,
    Send, hide-keyboard ▾; a channel chip stands in for the picker off the 'all' tab) under two or three log lines, the
    sheet as wide as the safe area. Upright-size screens keep the sheet from a quarter of the visible height down. The
    keyboard covers the home-indicator strip, so the sheet has no safe-area padding under it. When the field loses the
    focus the layout lets go after 150 ms (a pick in the channel select gives the focus back) and the page's scroll is
    put back to 0 after 350 ms (iOS can leave it panned). With no keyboard, a mouse page or no `visualViewport` nothing is
    set and the desktop layout is untouched.
- **Quest sheet.** A tap on the tracker in touch mode opens a full-screen sheet (`QuestSheet`, `questSheetOpen`)
  instead of unfolding it: the tracked quests with their objectives and progress, and a 'Đi tới' button per objective
  that starts the auto-walk (§9.6) and closes the sheet. With a mouse the tracker unfolds as before.
- **Banners.** The auto-walk banner, the target frame, invites, toasts, the duel line and the guide note sit in one
  top-centre column between the frame's slot and the minimap's, one compact line each (an invite: its line and a
  36 px row of answers). The column stops above the action buttons (`33.2 --u` over the bottom safe area) and cuts
  what would go past rather than cover a control; the guide note waits while an invite asks for an answer. No banner
  covers the tracker, the menu row, the stick or the action buttons (`pnpm e2e mobile` checks it at 667 × 290 to
  932 × 430 with a target, an invite and a walk at once).
- **Map.** The map sheet fills the safe area, its height set by the sheet's inset and never by `100vh` (taller than
  the visible page on iOS). The map takes the left column, which holds no title row. The title (20 px), the close
  button (40 px) and the list sit on the right, at least 220 px wide and at most 32 % of the sheet, and the list
  scrolls on its own. Zoom and recenter are 38 px buttons in the map's bottom-right corner. The hint below the map is
  the touch line, which names no key or wheel. The canvas is drawn at its real width and height (the desktop's
  square is the case w = h). One finger drags the map, two fingers pinch to zoom around their midpoint and drag with
  it, and a tap on the ground (under 12 px of finger travel) opens the pin choice in the top corner away from the
  tap (§9.6). In touch mode, or when the map
  is under 480 px on its short side, labels that would overlap an icon or another label are left out, by rank: towns,
  places, warfronts, hunting areas, folk, regions. Label widths are measured once, and the pinch state and the label
  boxes are preallocated, so drawing allocates nothing. `pnpm e2e mobile` checks the sheet fits, the canvas clears the
  hint and the list, the buttons cover under 15 % of the map, no two drawn labels overlap, and a pinch, a drag, a pin
  and "Walk there" work.
- **The home-screen app's bottom strip.** Installed on an iPhone and held sideways, WebKit can lay the page out about
  21 pt short of the screen's bottom (the home indicator's safe area) while still reporting that area in
  `env(safe-area-inset-bottom)`: the canvas (`100dvh`) and the HUD (`position: fixed; inset: 0`) stopped above it and
  the page's paper colour showed as a strip under the game. In the iOS home-screen app only (`navigator.standalone`),
  `app/standalone-gap.ts` measures the shortfall (the screen's height in the current orientation less the root's
  `clientHeight`, when the window is as wide as the screen and the gap is at most 48 px) on start, a resize and a turn,
  and sets `--gap-b`; the canvas and `#ui` reach that far below the layout viewport. Elsewhere `--gap-b` is unset (0).
- **Title cards.** On a short screen held sideways (landscape, at most 500 px tall: 844x390, 667x375) the sign-in
  card is two columns inside the safe areas and 8 px clear of the window, the title, the Sign in / Create account tabs
  and Settings on the left, the form on the right with each label beside its field. Inputs are 40 px tall and print
  16 px (iOS does not zoom on focus); every tap target is 40 px or more. Sign in, Create account (username or email),
  the code steps and Forgot password fit without scrolling. The hero cards (Chọn nhân vật, Tạo nhân vật; also the
  realm and journey cards) are compact on a phone, upright (up to 760 px wide) or sideways (up to 500 px tall): the title is one line at 23 px, the header actions a row of small buttons beside it or under
  it (never a stack); a hero row is one line, name and class beside Vào game and Xóa; a class card is two short
  lines (the name with a locked class's level badge, then the tagline clamped to one line and the skill icons). The
  hero list and the create card's choices (`.create-looks`: classes, description, look rows) scroll inside the card,
  so "Nhân vật mới" and the name row with the create button (one line, under a dashed rule) are always in view.
  The hero card also holds a Facebook group banner under "Nhân vật mới" (one link, a new tab, 46 px or more, never a
  popup; the create card has none), the picked hero's row is inked, and Xóa is a quiet text button set off from
  Vào game by a dashed rule; header actions stay on one row and tap targets are 44 px.
  Upright the hero preview keeps the top of the screen (at least 160 px or a third of it) and the card sits under
  it, 8 px off the edges; sideways the card stays beside the preview. In touch mode the title cards' header links,
  look chips and colour swatches are 40 px. `pnpm e2e auth-phone` measures each card at these sizes, upright and on
  a desktop; `pnpm e2e mobile` checks Vào game and the create button in view at 390x844, 375x667, 360x740, 844x390
  and 667x290, opened upright with no tap, and the desktop create card unchanged.
- **Orientation (2026-12-02).** A touch phone plays as it is held. Held upright it opens straight into the upright layout
  (below): no "turn your phone" screen, no choice and no tap before the title; held sideways, the landscape HUD. There is
  no rotate hint and no rotated mode (the game turned inside an upright page): both were removed (`docs/decisions.md`,
  2026-12-02), and nothing asks the system for an orientation: the app manifest has no `orientation` member and the
  code never calls `screen.orientation.lock` (not behind the fullscreen button either).
  - *Turning in the game.* The phone turning is a viewport change, and everything follows it with no reload and no lost
    state. The HUD's two layouts are CSS media queries on `(orientation: portrait)`; the canvas's `ResizeObserver` and
    the window's `resize` re-size the view, its aspect and the map ring (`mmo-zone.ts` `layout()`), and the camera and
    the view distance follow the aspect alone, as at any window size; open sheets, an open chat and the world go on
    (a sheet fits both orientations, §9.5 "Sheets"). A finger held on the stick lets it go when the layout changes
    under it (`TouchStick`: the `(orientation: portrait)` change releases it, so the hero stops and never walks on
    from a stick that moved). In the iPhone home-screen app `app/standalone-gap.ts` re-measures the bottom strip on the
    turn (it listens to `resize` and `orientationchange`).
  - *Upright on touch.* `touch-mode.ts` sets `body.upright` together with `body.touch`, so the class is always on in
    touch mode and every upright rule is a plain `@media (orientation: portrait) { body.touch.upright … }` block. The
    ~190 selectors were kept rather than rewritten: dropping the class would change their specificity and order
    against the landscape rules for no gain, and the class never does anything on its own (a landscape phone matches
    none of the media blocks).
  - *What the removed mode left behind.* A device that had chosen rotated mode holds `mmo.rotated` in `localStorage`
    and the tab's `window.name` (`mmo-rotated-wanted` on the page, `mmo-rotated` on its frame). `app/legacy-rotated.ts`
    clears both at start (`main.ts`, before anything boots; storage in try/catch), so the player lands in the normal
    game with nothing to turn off, and the key is never read or written again. An old host page still open in a tab
    (loaded before the release) holds a same-origin frame of this page named `mmo-rotated`: the frame sees that name,
    replaces the top page with its own address (`top.location.replace`) and does not boot, so the tab comes back as the
    plain game, once: the key is gone by then, so nothing reloads twice. No service worker exists, the HTML is
    revalidated and the assets are content-hashed, so no cached page can bring the mode back.
  - *Open in a browser, copy link.* The rotate screen also held "open in Safari / Chrome" and "copy link" for an app's
    in-app browser. They are gone with it: the install guide (§9.5 "The install guide") already says "Mở bằng Safari /
    Chrome" first inside an app's browser, offered once on the title and again from Settings and the menu, and signing
    in works there.
  - `pnpm e2e mobile` checks the phone opens upright with no tap (`body.upright`, no hint, the sign-in card inside
    390x844 and 375x667), turns in the game 390x844 → 844x390 → 390x844 by a viewport change (no reload, the view
    filling the page each time, the tick still moving, nothing overlapping, a sheet and the chat staying open, the held
    stick released) and clears a saved `mmo.rotated` and an old host page.
- **Upright.** Every upright rule is `@media (orientation: portrait) { body.touch.upright … }` at the end of `mmo.css`
  (`body.upright` is set with `body.touch`, Orientation above): turned sideways the landscape HUD comes back
  unchanged, upright again the upright one, with no listener. The canvas fills the screen
  (`--view-h` is the page's height; the vendored split view with the HUD under it is not used) and the HUD floats
  over it at the top and the bottom, the middle left to the game:
  - **Top.** The slim hero strip top-left (badge, HP and MP bars with their numbers, gold, a thin XP line; it is the
    compact strip whatever 'Giao diện gọn' says, and 'Ẩn khung nhân vật' hides it), the minimap top-right (76 px, the
    zone's name in its foot, no clock) with the PK timer under it, and between them the bag and ☰ with their badge
    dots (with 'Giao diện gọn' off every menu button, in one row under the strip). Under the strip on the left the
    tracker chip (what to do next, two lines at most; a tap opens the quest sheet) and the party pill.
  - **Bottom.** The stick's area in the bottom-left corner (its base resting 6 u from the edges), **Trò chuyện** (the
    chat's button alone, its last line is in the sheet) just over it, and on the right the attack button in the corner
    with skills 1–4 round it as held sideways, skills 5–6 above them beside Talk / Use, the tonics and evade in a column left of them and next target over
    skill 4: 57.5 u wide by 56.5 u tall (u = 1.026vw, about 4 px on a 390 px phone).
  - **Target plate.** Out of the banner column (that is the middle of the play area): a slim plate at the top right
    under the minimap, name and level on one line, a thin life bar under it, a 36 px ✕ at its end (`position: fixed`,
    so the column's clip does not cut it). Beside a pet strip or a party pill it keeps to the band right of them; alone
    it may grow to 240 px (in the narrow band the name takes the first row and the level and the life bar share the second, so the level is never cut), never past 60vw (a boss's long name is cut with an ellipsis). The player menu's "⋯" is a 36 px square
    beside the ✕, as this narrow plate's two buttons both are. Held sideways the plate stays in the top column, clear of the middle.
  - **Banners.** Toast, invites, auto-walk and the first-steps card stack up from just above the controls in
    one column (cut at the party pill rather than laid over it); the talk prompt ("Nói chuyện với …") sits centred
    under them, the column moving up while it shows. Nothing lies under a button.
  - **Sheets.** Every panel and window attaches to the bottom edge with a strip of the view above (min(8vh, 64 px) under
    the safe top), the home bar's inset as padding inside; the dialogue is as tall as its content, the chat sheet starts
    at 30 % of the height, the map sheet shows the map on top and its lists scrolling below. `pnpm e2e mobile` checks
    390x844, 375x667 and 430x932: no plate over a control or another plate, no round button over another, no banner
    under the controls, the view full height, the bag, map, chat and dialogue sheets inside the screen and at its
    bottom, then 844x390 again with the landscape HUD.
  - **The talk prompt.** Its label wraps inside the button and never runs out toward the skills; held sideways and
    at most 700 px wide it is 15 px print, so two lines fit the button's 44 px.
  - **A slot held.** A finger resting on one of the six skill slots (450 ms) opens its card instead of casting:
    what the skill does, costs and waits, and every learned skill as a button that puts it in the slot (the server
    swaps the two slots when the skill is on the bar already).
  - **Skill tree upright.** Its header is two compact rows: the title (whole, never cut) and ✕, then the two tabs as
    one segmented row with the unspent points as a small badge (and the sage's refund button). A class with branches
    has three tabs, so its badge sits beside the title on the first row instead, whole on a 375 px phone. The tree fills the
    width on top in a tighter grid (56 px skills, 44 px upgrades, passives and keys); the chosen node's card sits under
    it, at most 46 % of the sheet and scrolling on its own: the name with its kind and rank on one line, the two
    buttons on one line, and the six bar slots as two rows of three small buttons showing the slot's skill icon and name.
    Held sideways the card stays beside the tree. Every other sheet already fits upright as it is. `pnpm e2e mobile`
    opens every panel (and craft, mail, friends, online) at 390x844 and 375x667: inside the screen, no sideways
    overflow, the header on one row; the skill tree as above, nothing in its header or card wrapped.
  - **The Sage's panel** (`sage-ui.tsx`, panel id `sage`). A click on a sage opens it (it used to open the character
    sheet). A Sage line, then one row each for attributes, skills and mastery: the points that come back ("N points
    spent"; skills count beyond the class's two starting skills, which a reset keeps) and a Reset button, off with
    "No points to take back yet" at 0 and with "Not enough gold" below the price. A press opens an in-panel confirm
    (`sage-confirm`, never `window.confirm`) that names the points and the gold; a free reset confirms too, in
    shorter words. Under Skills, "Open the skill tree" opens the tree with the sage still at hand (per-node refunds
    work) and the tree's header has "← Sage" back. The last line is the price: "Free below level 20" or "Level 31:
    96 gold per reset". The price is `respecCost` (`sage-rules.ts`), the sim's `respec_cost` over `content.RESPEC_RULES`
    (`content/progression.json` `respec`); `test/sage-rules.test.ts` pins it. The character sheet and the skill tree
    keep their own reset buttons while a sage is at hand. Away from a sage, the skill tree (both tabs) and the
    character sheet show "Want points back? Find the Sage." with **Show the way** (`SageWay`): it closes the panel
    and opens the zone map on the nearest sage (`sage-way.ts`, the story's NPC table). In this zone that is the walk
    pin; with no sage in the zone, the nearest overworld zone's sage is shown as a shared location is (a guide walk,
    gate by gate, the map on the route) with a toast naming the zone. The map labels a sage "Sage — reset points".
    One System chat line, once per hero (`localStorage` `respec-hint:<id>`), at the level before respecs start to cost.
- **No page zoom.** `/play/` never zooms: its viewport has `maximum-scale=1, user-scalable=no`, `html`, `body` and
  the HUD's buttons have `touch-action: manipulation`, and `app/no-page-zoom.ts` cancels WebKit's `gesturestart`,
  `gesturechange`, `gestureend` and `dblclick` (iOS Safari ignores the viewport limits, so a quick second tap on
  Attack zoomed the page). The camera's pinch runs on pointer events and is not affected. The site pages keep a
  plain viewport and stay zoomable.
- **Hints.** Each first-steps cue has a touch line and, where it points at the HUD, a touch target
  (`quest-hints.ts`): no key or mouse button is named on a phone.
- **Installing.** `public/manifest.webmanifest` makes `/play/` an app: start and scope `/play/`, `fullscreen` with a
  `standalone` fallback, landscape, the paper colours, icons 192, 512 and maskable 512 (`apps/web/tools/make-icons.mjs`
  draws them, and the 180 px `apple-touch-icon.png`, from `tools/icon/glyph.svg`). `/play/` and the site pages link
  it; `/play/` has the Apple home-screen tags. There is no service worker: Chrome installs without one, and nothing
  may cache the API or the socket. The installed app keeps the COOP/COEP headers, so it is cross-origin isolated with
  `SharedArrayBuffer` (checked in Chrome and in the iOS Simulator's home-screen app).
- **The install guide.** `install-guide.tsx` is a sheet like the other touch sheets (over everything, so it reads held
  either way): a line on why (full screen like an app), an iPhone / iPad tab and an Android
  tab, and four numbered steps in 19 px print with one picture each (`shared/install-art.ts`: a generic phone in pen,
  the button to press ringed in red ink and shown large in a round callout; no maker's screenshot or logo). iOS:
  Share (inside ••• on iOS 26) → "Thêm vào MH chính" / "Add to Home Screen" (the iOS menu's own label) → Add → open
  the new icon, with a note that only Safari can do it. Android: ⋮ → "Thêm vào màn hình chính" or "Cài đặt ứng dụng"
  → Install → open; where Chrome fired `beforeinstallprompt` a big Cài đặt button above the steps calls it. The iOS
  tab is first where `navigator.standalone` exists (WebKit only), the Android one elsewhere. In the browser inside
  another app (any that `shared/in-app-browser.ts` names, or an unnamed Android or iOS web view, told by the user
  agent only), a note with its own picture first says to open the page in Safari or Chrome.
  It opens by itself once, on the title screen after the loading screen, on a touch page in a browser tab: never on a
  desktop or in the installed app (`display-mode` standalone or fullscreen, `navigator.standalone`). Closing it
  (✕, "Đã hiểu", the scrim) or installing sets localStorage `mmo.install_hint` on this device, never synced; it opens
  again any time from the touch settings ("Thêm vào Màn hình chính" → "Xem hướng dẫn") and from the menu sheet, both
  hidden in the installed app. The site's landing page shows the same steps and pictures in "Chơi trên điện thoại"
  (`site/render/phone.ts`, `#phone`, linked from the hero's play note), its step lines read from the game's locale.
- **Graphics.** Low by default on every device (desktop and touch); a setting saved while Auto was the default loads
  as Low once, and a later choice is kept (`mmo-settings.ts`, docs/decisions.md "Graphics default Low"). A page that
  starts in touch mode builds its view `compact`: Graphics "Auto" starts at the lite render scale and climbs no higher
  than the desktop start. An explicit Graphics setting is kept as is.
- **Graphics Auto** (`renderer.js` `adapt`, issue 170) settles, then holds. After it is chosen and at each zone load it
  moves the world's internal scale for up to 8 s (or until 4 decisions in a row leave it) to keep the GPU near
  65 % of a 60 Hz frame (50 % on battery, where the browser has `navigator.getBattery`), with hysteresis: down over
  120 % of that, up under 80 % only twice in a row and never back to a scale it stepped down from; a step down that
  takes less than 1.5 % off the frame (the figures fill it, not the world) is undone and ends the settle. Then it holds the
  scale through play and does what play asked only at a settle point: a zone load, or a menu, the map, Settings or the
  window put aside. The canvas' pixel ratio (a resize) changes only at those points. Frames dropped for about 3 s (the GPU
  over 105 % of a frame) still take the world scale a step of 0.1 down, until a step takes under 1.5 % off. Without a GPU timer (ANGLE Metal) it times one whole frame in 20
  between two fences while it settles. It starts at 0.8 and climbs to 1.2 at most, 0.7 and 1.0 on an integrated GPU
  (the renderer string: Intel, an AMD APU, Apple, a phone's), 0.8 at most on battery.

The same picker serves the keyboard (`target-pick.ts`, no allocation, read at input rate from the `Foes` list the
zone loop fills each frame):

- **Skill keys.** Keys 1 to 4 with no target, or one the rule below gives up, pick the nearest foe within the skill's
  range (`SKILL_RANGE` from the content, at least 8 u, 11 u for a skill with none), then cast. In PK a hostile player comes before a monster;
  in a duel the opponent comes before all, even a targeted monster (within 40 u). A targeted player keeps the aim while the
  hero may hurt them or is in their party; another one (in Peace, or below level 20) only while no foe is in reach. A
  player is never hostile while one of the two is below level 20, nor a calm Scraper (`hostile`, `pvpLevels`).
- **Keeping a target** (`keepOrPick`, the skill keys and the touch Attack; read when the button or key is pressed,
  never per frame). A target the player tapped or clicked and one the picker chose follow the same rule:
  - It stays while it is within the reach of the skill used (Attack: the basic attack), taken as at least 3 u
    (`MELEE_REACH`) and never past the pick range or the leash.
  - Beyond that it stays while it is within the leash and no other monster is within that reach. The leash is the pick
    range plus 3 u (`LEASH_SLACK`), never more than 14 u (11 u + 3 u).
  - Otherwise the nearest monster within the pick range is taken. With none, the old target is kept while it is a
    live monster in view.
  - On touch (touch mode) the pick range is at most 9 u (`PICK_RANGE_TOUCH`, so the leash is at most 12 u), and only
    a monster drawn on the screen is picked or held. Desktop does not look at the screen here.
- **Tab.** The nearest live foe drawn on the screen (within 40 u); again, the next one by distance, wrapping;
  Shift+Tab goes back. Clicks and Space (evade) are unchanged.
- **Hostile players.** With no PK a player is never picked. In PK (`mmo-zone.ts` `hostile`, from the zone flags of
  the frame, the PK mode and the social events; the server's `pvp::can_damage` decides every hit, mmo.md §15): in a
  duel only the opponent; never one in a safe area, nor the hero standing in one; a player the hero declared a
  vendetta on (for its 30 min); in Free-kill anyone outside the party; in another combat mode an orange name (an
  aggressor, or in Free-kill). The client cannot see another player's PK mode, so a Party, Guild or Faction foe who
  is not orange is left out of auto-target; a tap on them and Attack still swing when the hero may hurt them.

### 9.6 Auto-walk

The MMO client can walk the hero to a quest goal or a map pin, or only show the way there. Files:
`features/mmo/auto-walk.ts` (`AutoWalk`), `walk-ui.tsx` (badge, pin choice), the route in
`renderer-three/src/pencil/pencil-guide.ts` and the A* in `rb_sim_world::zone::terrain::path`.

- **Starting a walk.** Each of these walks the hero to a quest goal:
  - a click on a quest mark on the zone map (the map closes);
  - the map's side-list button by a mark;
  - a tracker row (`#tracker`, next step and live quests);
  - the quest arrow `#guide-arrow` (a button: click, Enter or Space).
- **Marks and the zone.** A quest mark counts as here only in its own story zone: an overworld cell, or the jail
  from inside it. In a dungeon, rift or lair no overworld mark is drawn on the map or the minimap, listed in the map's
  side list or followed by the arrow (their x, z mean nothing on that ground), and a walk to one says there is no way.
- **The map pin.** A left click on the zone map that does not pan and misses a mark drops the one pin there. A press
  is a click under 5 px of travel with a mouse and under 12 px with a finger or a pen (a real tap jitters by a few
  pixels; the slop is chosen at pointer down from `pointerType`).
  - A route is asked for it first. A pin whose route reached a goal more than 2.5 m from the click is water or a
    wall: it is refused with a toast.
  - The pin shows on the map (a teardrop), on the minimap (a sun blip) and in the world (a pencil pin over a ring).
  - A small choice offers "walk there", "just show the way" and "remove", with a ✕ that only closes it (the pin
    stays). With a mouse it sits over the pin, or under it when the map has no room above (a pin near the top
    edge), and is kept inside the map sideways. In touch mode it sits inside the map away from the pin, never off it
    or over the zoom buttons: held sideways in the top corner on the side
    away from the pin; upright (§9.5) as a bar across the map along the edge away from the pin, its title and ✕ on
    one line and the answers under them, stopping short of the zoom buttons at the top. Its buttons are 38 px tall.
  - While the pin stays with its choice closed (the ✕, or the map closed and opened again), a click on the pin opens
    the choice again, and the map's side list shows a "Map pin" row on top that centres the map on it and opens it.
  - "Remove" removes the pin, and so does arriving at it.
  - `pnpm e2e mobile` drops the pin with a jittered finger tap (7 px of travel) upright at 390x844 and 375x667,
    sideways at 844x390, checks the choice is inside the map and the screen and clear of the
    buttons and the pin, and walks or guides from it; `pnpm e2e auto-walk` checks a click on the pin asks again.
- **Two modes.**
  - `walk` steers the hero.
  - `guide` only draws the trail and leaves the keys to the player. It asks for a new route when the hero strays
    more than 6 m off it (checked every 1.5 s), and it ends on arrival.
  - Both show the badge ("Đang tự đi tới X" / "Đang chỉ đường tới X") with a cancel button. It sits in the HUD's
    centre column, under the target and the toast, so it never covers them.
- **Pathing.**
  - `ZoneAction {kind:'path'}` runs one A* in the sim worker (`zone_path`, wasm) over the zone's 1-unit collision grid.
  - The search is 8-way, with the route straightened by a 0.42 m clearance test. At most 180 000 cells are closed
    and a route holds at most 256 waypoints.
  - A blocked goal snaps to walkable ground within 12 cells.
  - The reply is posted back once (`onPath`) and copied into a preallocated route. One request is made per leg,
    never per frame.
  - A route that ran out of points short of the goal is asked again from its end (12 legs at most).
- **Walking.**
  - Each frame `AutoWalk.frame` writes a unit `moveX/moveY` into the same stick the movement keys write, after the
    keys are sampled.
  - The command, its speed and the server's movement check are exactly those of held keys. There is no speed boost
    and no position the server is asked to trust. Mounts and pets follow as they do for keys.
  - Waypoints count as passed at 0.6 m (2.5 m when only guided).
  - Being stuck (under 0.3 m of gain in 1.2 s, for example in a crowd) asks for a new route, three times, then gives up
    with a toast.
  - Arrival is within the target's reach: 2.5 m for a quest NPC (talking range), half an area's radius (1 to 4 m),
    1.5 m for a thing, 0.8 m for the pin. The end of a route that reached a moved goal also counts.
- **Other zones.**
  - Gates are used only when the goal's story zone is not this one (`Mark.zone`, from `story.ZONE_CELLS`).
  - The zone graph (`features/mmo/zone-route.ts`, `ZoneRoute`) is the content's overworld cells (`story.ZONE_CELLS`),
    each joined to the four beside it, with each zone's level gate (`story.ZONE_MIN_LEVELS`, mmo.md §13.9). A
    breadth-first pass from the goal's zone counts the gates from every zone, through zones the hero's level may
    enter only. It runs when the walk starts and once in each zone it enters, never per frame.
  - A way blocked only by level gates ends the walk at once with "{zone} needs level {level}"
    ("Ngừng tự đi: {zone} cần cấp {level}"), naming the first closed zone on a shortest way. No way at all is "no way".
  - **Lands.** Water cuts the ground of 17 of the 49 zones in two or three pieces that each have gates: an islet, or
    two halves. So a node of the route is one land of one zone, and a gate joins the land it stands on to the land it leads
    to (`zone-land.ts`, generated). A goal is on its fixed area's land, anything else on the zone's largest.
  - `{kind:'gates', id, fx, fz, tx, tz}` returns the zone's gates, each with a reach flag, and whether the ground leads to
    `(tx, tz)`: one flood of the collision grid from the hero (`PathFinder::flood`, the cells the A* can reach; about the
    cost of one long A* search, in the worker). The reached gates name the hero's land. The walk takes the nearest of that
    land's gates one step nearer the goal. A land with no gate is "no way".
  - A target in this zone is walked to directly. In a zone cut in pieces the gates are asked first: with the target
    across the water the walk goes out through one gate and comes back in through another.
  - `rb_sim_world`'s `world_walk` test walks the world from Hearthmere's town over lands and gates, fails on a fixed
    overworld area a player cannot reach on foot, and fails when `zone-land.ts` is stale
    (`UPDATE_ZONE_LAND=1 cargo test -p rb_sim_world --release --test world_walk` writes it).
  - The badge names the goal's zone and the zone behind the gate; with two or more gates left it also says how many
    ("Ở {zone}, còn {hops} cổng: qua cổng sang {next}", `data-hops`).
  - The server's gate check (level, edge) decides the transfer as for a walking player. Inside three quarters of the
    gate's radius the walk stops steering (the server holds the hero for the transfer) and waits up to 10 s; a gate
    that has not taken the hero by then refused them, and the walk ends.
  - The walk is carried through the transfer on the page: `unbind` keeps it when the transfer comes on a gate leg,
    and `bind` of the zone behind that gate starts it again (within 30 s) once the hero has stood 0.8 s inside that
    zone's cell (not where the old zone last drew them), from where they stand,
    with a fresh route, in the same mode (`walk` or `guide`). Any other zone drops it. A goal two or more zones away
    is walked to gate by gate.
  - A goal in a zone no gate leads to (a dungeon) fails with "no way".
- **What stops a walk.**
  - A movement key, click-to-move (any click into the world), a skill cast, an evade, an open dialogue and a
    cutscene. These take over a `walk`; a `guide` stays drawn, since the player is the one walking.
  - Death, a zone transfer (except through the gate of a walk to another zone, above), and the badge's cancel. These
    stop both modes. A tonic does not stop either. Between two zones of a carried walk, the same rules end it.
  - Being hit does not stop it (the player can take over with any key). Starting a walk closes an open dialogue.
- **Rendering.**
  - On the ground: orange dashes every 1.1 m along the route (48 at most), marching forward at 0.9 m/s and fading with
    distance.
  - On the minimap: dots every 4 m (12 at most).
  - On the zone map: a dashed vermilion line over paper.
  - The trail is drawn from the next waypoint on. All of it is written into the held effect quads and minimap blips
    with no allocation per frame.
- **Following a hero** (mmo.md §11.6). `AutoWalk.goTo(name, x, z, zoneKey)` starts a `walk` whose goal is another
  hero: the online list's Go to, the player menu's Follow and the Details card's Follow (§11.2).
  - Each frame the zone feeds the hero's drawn position (`see`, matched by name, no allocation); the online list's
    position (`seeFar`) is used only when the hero was not in view that frame.
  - Arrival is 2.5 m. A new leg starts when the hero is 4 m away. A route is re-asked when the hero moved more than
    2 m, at most every 0.4 s, and the old route is walked until the new one arrives.
  - The badge says "Đang đi tới X" while going and "Đang theo sau X" while beside them (`data-follow`).
  - A hero in another zone gets a gate leg as above, toward the zone cell named by the list. After the transfer the
    follow resumes for 30 s once the list shows the hero in our zone.
  - It stops like any walk, and also on Esc, and when the hero leaves the zone or goes offline (a toast says which).
    A follow does not end on arrival.
- **Debug kit.** `__debug.probe().walk` is `{mode, label, via, points, next, toGate, pin, ended, follow, followDist,
  resume, hops, nextZone, goalZone, carried}` (`hops`: gates left; `nextZone`: the zone key behind the gate walked to; `goalZone`: the target's zone key, '' for this zone;
  `carried`: waiting to go on after a gate). `ended` is
  `'arrived'` or `'failed'` after the last walk ended. In a debug build the map's top canvas has `toPx(x, z)`.
  `pnpm e2e auto-walk` drives all of this in Vietnamese; `pnpm e2e follow-online` drives the follow and the
  online list.

### 9.7 Camera view

A setting for how the zone's camera sits and turns. Files: `features/mmo/camera-view.ts` (`PRESETS`,
`CameraControl`, the `cameraView` signal), `mmo-settings.ts` (`CameraView`, storage), `CameraRows` in
`mmo-settings-panel.tsx`. The vendored `camera.js` is unchanged: the zone turns and zooms through `CameraControl`
instead of `Camera.rotate` and `Camera.zoom`, and the camera still damps to its goal, so a change glides there.

- **Presets** ('Góc nhìn'). 'Mặc định' (`default`): the vendored view, pitch 0.8 rad at 15.5 m, zoom 7 to 42 m; a
  vertical drag tilts it (0.2 to 1.35 rad), a horizontal one turns it, as before. 'Trên cao' (`top`): near top-down,
  pitch 1.15 rad at 20 m, zoom 12 to 32 m; a drag only turns it (the tilt is the preset). `LOOK_AHEAD` is 0 above
  0.62 rad, so both views centre the hero alike. 'Tự do' (`free`): as 'Mặc định', and the tilt dragged to is kept too.
- **Khóa xoay** (`lockYaw`). The camera's yaw goal is held at 0: the view looks north (−z), so the minimap is
  north-up like the zone map whatever 'Bản đồ nhỏ: bắc ở trên' says. A drag no longer turns it (with a mouse or one or two
  fingers); the tilt (where the preset has one) and the zoom still work. W A S D and the stick stay camera-relative,
  which is then north-relative. The camera hint (`hint_camera`) says the view is locked instead
  (`quest.hint.cameraLocked`, `quest.hint.touch.cameraLocked`).
- **Bản đồ nhỏ: bắc ở trên** (`mapNorth`, on by default). The minimap keeps north (−z) at the top and east on the
  right, as the zone map (M); only the hero's arrow turns. Off, it turns with the camera as the vendored minimap did:
  the way the view looks is at the top. Both ways show the N mark on the rim. `PencilView.setMapNorthUp` sets the
  disc's `uMapNorth` (`passes/minimap.js`); a change redraws the minimap cache at once. A stored view without the
  field reads it as on.
- **Zoom.** The distance last zoomed to is kept per preset (`zoom.default|top|free`, metres, 0: the preset's own),
  within the preset's range, and Free's tilt (`tilt`); stored 0.8 s after the last wheel, pinch or tilt and on leaving
  the zone, not per event.
- **Per device and per input.** Touch mode reads `mmo.touch.v1` (`camera`), the mouse and keys `mmo.camera.v1`; both
  default to 'Tự do' with 'Khóa xoay' off (pitch 0.8 rad at 15.5 m, a drag turns it). A device that stored a view keeps
  it: a change of default migrates nothing. A phone never changes the desktop's and the reverse; neither reaches the
  account or the server. Both in localStorage inside try/catch.
- **When.** Applied at once (no glide) when the zone starts, glided to on every change while playing, and the title's
  own view (0.8 rad, 15.5 m, its slow turn) given back when the zone ends.
- **Debug kit.** `__debug.probe()` has `yaw`, `pitch` and `distance` (the camera's current ones). `pnpm e2e mobile`
  switches the presets and the lock and checks them, and that they survive a reload.

---

### 9.8 Release detection

During a deploy the game node and the web switch a few minutes apart, so for a while the client and the node
disagree (`CONTENT_HASH`, the zone wire fingerprint) and entering the world fails. The client tells this from a
dropped network by itself; no admin action. Files: `features/mmo/version-watch.ts` (the decision `decide`, the wait
`VersionWatch`, the two reads), `version-ui.tsx` (the notice), `version-debug.ts`, `app/version-json/vite-plugin.ts`.

- **Versions, never cached.** The web writes `/version.json` (`{contentHash, build}`; `build` is also compiled in as
  `__BUILD_ID__`) with `Cache-Control: no-store` (`public/_headers`). The API answers `GET /v1/mmo/version`
  (server.md §4.8) with the node's `contentHash` and `zoneFingerprint`. Both are fetched with `cache: 'no-store'`.
- **When it runs.** Only on these events, never per frame and never while the versions match: `/mmo/enter` or a
  transfer fails, the zone drops (`onLost`; `version` is true for `ZoneStats.close` 1, 100 `ProtoMismatch` or 101
  `FingerprintMismatch`, the typed refusals), and once right after sign-in, so the hero list shows a release before
  Enter.
- **Decision.** The web serves another build than this page's and its `contentHash` is the server's: `reload`
  ("Có bản mới, đang tải lại…"), at most once per build (`sessionStorage` `mmo.versionReload`; without storage it never
  reloads by itself). Otherwise, if the server answers with no zone node or a `contentHash` that is not this page's
  (or the web moved and the server did not): `wait`. A refusal the hashes do not explain (the wire layout moved)
  waits until the node's fingerprint changes. Same versions, or the API unreachable: nothing changes, the existing
  reconnect and "Đã mất kết nối khỏi vùng." stay (a real network drop).
- **Wait.** A plate at the top, no scrim (Back and Sign out work): "Máy chủ đang phát hành bản mới" and a 5:00
  countdown (an estimate). Both versions are read every 10 s. When the web changed: reload; when only the server
  changed: the failed entry is tried again. After 5:00 the plate says "Lâu hơn dự kiến" with a Retry button (a new
  estimate and a read now; a reload held back by the once-per-build guard goes ahead). Signing out cancels it.
- **Debug.** With `VITE_DEBUG_TOOLS=1`, `localStorage['debug.version'] = '{"server":{"contentHash":"…","zoneFingerprint":"…"}}'`
  (or `"none"`, `null`, and `"web"`) fakes one side.
- Effective from the deploy after the one that ships it: an older page has no detection.

### 9.9 Auto hunt

The hero can fight the monsters around a spot by itself (`docs/decisions.md`, "Auto hunt"). Files:
`features/mmo/auto-hunt.ts` (state, constants, picks), the loop in `mmo-zone.ts` (`huntFrame`), the badge in `walk-ui.tsx`
(`AutoHuntBadge`), the touch menu row in `touch-ui.tsx`, and the settings (`hunt-settings.ts`, rows in
`hunt-settings-panel.tsx`, opened from Settings or the badge's Settings button).

- **On and off.** Z, or the touch menu's "Auto hunt" row, turns it on where the hero stands (the spot); Z again, the
  badge's Stop, moving by keys or the stick, a click on the ground, a walk up to a person or a quest object, a blow at
  a player, an auto-walk, death (unless set to go back), a duel, a trade table opening, the timer and a zone change turn it off. Not while dead or in a duel. A cutscene or an open dialogue holds it.
- **Each look** (every `HUNT_THINK_S`, 0.2 s; nothing allocates): below `HUNT_TONIC_AT` (35 %) of health it drinks a
  tonic when it has one ready. A target is kept while it is a live monster in view within `HUNT_RADIUS` (18 u) of the
  spot plus 3 u; otherwise the nearest such monster to the hero is targeted with pursue, as a click on it does (the
  server walks up and swings slot 1). The target is named again every `HUNT_PURSUE_S` (2 s), for the server drops a
  pursuit on a step. Then one of slots 2–6 is cast: ready, payable (not `hud.dry`), and the target within the skill's
  range (`HUNT_SELF_REACH`, 4 u, for a skill without one); a slot it cast waits `HUNT_CAST_GAP_S` (0.6 s). On touch only
  the slots with a button. With no monster near, the hero walks back to the spot once farther than `HUNT_HOME` (4 u).
- **Settings** (per device, `mmo.hunt.v1`, never sent; defaults in brackets): the range, `RANGE_U` near 10, mid 18 or
  far 26 u [mid]; the health tonic below 25, 35, 50 or 70 % or never [35 %]; the mana tonic below 15, 25 or 40 % or
  never [25 %]; which of slots 2–6 it casts [all]; picking up drops [on]; the monsters it leaves alone, none, bosses,
  or elites and bosses [bosses], and those more than 3, 5 or 10 levels above the hero [5]; stop when health is low
  with no health tonic left [on]; stop when the bag is full [off]; after a death, stop or go back [stop]; stop after
  30 min, 1 h or 2 h or never [never]. The thresholds and radius below are the defaults.
- **After a death** with go back: the hunt waits for the server's respawn at the waystone (`AvatarRespawned`), then
  auto-walks (§9.6, by path) to the spot and hunts on there with the same spot, settings and counts; the badge reads
  "walking back" meanwhile (`huntReturning`). At most `HUNT_RETURNS` (3) returns in one hunt: the next death stops it.
  A walk that ends farther than `HUNT_BACK_NEAR` (5 u) from the spot found no way and stops it; keys, the badge's Stop
  or the walk's cancel do too.
- **Hidden tab.** A hidden page runs no frames, so the hunt does nothing there; back after `HUNT_AWAY_MS` (3 s) or
  more with the hunt on, the player is told it was paused while away.
- **Left alone** (`huntAvoids`, refreshed by the entity loop into `huntAvoid` by wire slot): never picked. One that
  strikes the hero is fought back at once, and the player is told once.
- **Stops by itself** when health is under the tonic share with no health tonic left (`stopNoTonic`), and on a full
  bag when `stopBagFull` is on, and when the timer set (`huntTimeUp`, from the hunt's start) runs out. Worn gear at or under `HUNT_WORN_LOW` (20) durability is named when it starts.
- **Mana tonic.** Below 25 % of the pool it drinks a mana tonic (slot 7) when it has one ready; a
  class whose resource fills from empty (`hud.resFill`) drinks none.
- **Loot.** When the target is gone and no monster stands within `HUNT_LOOT_SAFE` (5 u) of the hero, it goes for the
  nearest of the hero's own drops (`PERSONAL`; never a public one) within the radius of the spot plus 3 u
  (`HuntLoot`, filled by the entity loop): gold, materials and tonics out of the server's magnet (4 u) by walking into
  it, gear the loot filter labels (`loot-filter.ts` `minRarity`) by walking to it and sending `pickUp` once a second
  until it is taken. A drop not taken within `HUNT_LOOT_GIVE_UP_S` (8 s) is left for the rest of the hunt. A
  `BagFull` event tells the player once and leaves gear on the ground until the hunt starts again.
- **The badge counts** the hunt's kills (`MonsterDied` with the hero as killer), experience (`Xp`), gold and items
  (`Pickup`), from the zone's events (`huntStats`), and the experience an hour once half a minute has gone by. A new
  hunt counts from nothing.
- **Never a player**: it picks monsters only, in PK too, and its casts skip the skill key's own pick (which takes a
  hostile player first). It sends the player's own actions, which the server checks
  as any other.

## 10. Renderers

### 10.1 `@repo/renderer-three` (3D)

Files:

```
packages/renderer-three/package.json   deps: three (exact pin, import only from 'three/webgpu' and 'three/tsl'),
                                        @repo/contract; peer/type dep @repo/engine
packages/renderer-three/src/index.ts   export function createThreeRenderer(): RendererAdapter
packages/renderer-three/src/three-renderer.ts   ThreeRenderer implements RendererAdapter
packages/renderer-three/src/instanced-range.ts  InstancedRange: one InstancedMesh + 4 instanced attributes + upload policy
packages/renderer-three/src/instance-material.ts makeInstanceMaterial(): TSL node material (interp, visibility, tint)
packages/renderer-three/src/geometries.ts       low-poly geometry per Kind
packages/renderer-three/src/static-scene.ts     ground, walls, pillars from StaticView
packages/renderer-three/src/camera-rig.ts       PerspectiveCamera + setCamera/viewRect/screenToWorld (no allocation)
```

- `WebGPURenderer` from `three/webgpu`, `await renderer.init()`. The backend is chosen first
  (`backend-select.ts`): `webgl2`, or WebKit unless `webgpu` is asked for, → `forceWebGL: true`. Before WebGPU is
  used, a 32 × 32 test frame with the game's materials is drawn on a scratch canvas and read back; a GPU error, a
  blank frame or 4 s without an answer → WebGL2, with a console warning.
- three is patched (`patches/three@0.187.0.patch`) so that its per-frame path allocates nothing it can avoid
  (docs/performance.md lists what is left). The patch has to be redone when the pin moves.
  Both backends use the **instanced-attribute path** (TSL compiles to GLSL and WGSL); the storage-buffer path is
  M8. Axis map: sim `(x, y, z)` → three `(x, z_up, -y)`: three `x = x`, `y = z`, `z = -y`.
- `InstancedRange` per StaticView range (players, projectiles, 4 deco kinds = 6 meshes):
  - `InstancedMesh(geometry, material, count)`, `frustumCulled = false` (culling is done in Rust),
    `instanceMatrix` unused (the node material ignores it; set `count` only).
  - Attributes: `aPosePrev`, `aPoseCurr` (`InstancedBufferAttribute(Float32Array(count*4), 4)`, usage
    `StreamDrawUsage`; not `DynamicDrawUsage`, which three r187 re-uploads on every render, changed or not),
    `aMetaPrev`, `aMetaCurr` (`Uint32Array(count*4)`, 4, `gpuType = IntType` so WebGL uses
    `vertexAttribIPointer`). Upload: `attr.array.set(sub)` + `attr.needsUpdate = true` (or the staging-free
    direct path if three exposes it; `addUpdateRange` limits to the range).
  - Ping-pong: two attribute pairs; swapping = `geometry.setAttribute('aPosePrev', B)` etc. (attribute objects
    made at init; setAttribute with an existing object allocates nothing).
- Material (`makeInstanceMaterial(kindParams)`): `MeshBasicNodeMaterial` with Lambert lighting under one
  hemisphere and one directional light written in TSL (`shading.ts`; no shadows, no light objects).
  `renderer.lighting.enabled = false`, `outputColorSpace = LinearSRGBColorSpace` and the materials encode sRGB,
  so three renders straight to the canvas without its output pass; `sortObjects = false` and the static meshes
  are added last. `draw` is skipped while the GPU is more than two draws behind the last marked draw
  (`gpu-queue.ts`: a fence on WebGL2, `onSubmittedWorkDone` on WebGPU): without vsync the command queue otherwise
  grows until a call blocks for up to 0.8 s. `alpha` is a `renderGroup` uniform. Nodes: `instancedBufferAttribute` for the four attributes, `uniform(alpha)` shared by all
  ranges, `positionNode` = rotate local position around up by interpolated rot, scale by `visible ? 1 : 0`
  plus clip-collapse, add interpolated position; `colorNode` = tint unpack (`(t >> 24) & 255` …) / 255.
  If TSL rejects `uvec4` attributes on a backend, fall back to `Float32` attributes over the same bytes and
  `floatBitsToUint` via TSL `bitcast` (verify in the chunk; note the result in decisions).
- Geometries (triangles): player = cylinder 12 seg + cone nose (≈ 60), projectile = icosahedron detail 0 (20),
  rock = icosahedron (20), tree = cone 6 seg (12), crate = box (12), crystal = octahedron (8).
  50k deco ≈ 0.7 M triangles total.
- Static scene: ground plane (1 draw), walls + pillars as one `InstancedMesh` of boxes (1 draw).
- Camera rig: `PerspectiveCamera(fov 50)`, positioned above `(targetX, targetY)` at the distance that shows
  `zoom` units vertically, tilted by `tilt` (default 0.6 rad). `screenToWorld`: ray from NDC to the ground plane
  (reused `Vector3`/`Raycaster`). `viewRect`: intersect the 4 corner rays with ground, AABB, plus nothing (the
  engine caller adds the margin).
- `stats`: `renderer.info.render.drawCalls`/`triangles` (names per pinned version), `uploadMs` measured around
  uploads, `backend = renderer.backend.isWebGPUBackend ? 'webgpu' : 'webgl2'`.
- Device lost: `renderer.onDeviceLost` → call the registered callback; the engine treats it as fatal in M3
  (rebuild from `static` + caches is M9).

**Draw-call plan (three):** ground 1 + walls 1 + players 1 + projectiles 1 + deco 4 = **8** (≤ 12 budget with
debug helpers). Budget: upload ≤ 1 ms (≤ 2 × 0.8 MB per frame on a full re-upload, 0.8 MB on ping-pong),
submit ≤ 4 ms desktop iGPU at 50k. Zero allocation in our `draw` code; the allocations left are inside three
(`apps/web/e2e/heap.spec.ts` holds their ceiling, `docs/performance.md` lists them).

### 10.2 `@repo/renderer-pixi` (2D)

Files:

```
packages/renderer-pixi/package.json    deps: pixi.js (exact 8.x pin), @repo/contract; type dep @repo/engine
packages/renderer-pixi/src/index.ts    export function createPixiRenderer(): RendererAdapter
packages/renderer-pixi/src/pixi-renderer.ts   PixiRenderer implements RendererAdapter
packages/renderer-pixi/src/instanced-quads.ts  InstancedQuads: Mesh + Geometry(instance attributes) + Shader
packages/renderer-pixi/src/shaders.ts          GLSL ES 3.00 vertex/fragment (GlProgram); GpuProgram is M8
packages/renderer-pixi/src/atlas.ts            procedural atlas: draws one frame per Kind on a canvas at init
packages/renderer-pixi/src/static-layer.ts     ground grid + walls (Graphics, built once)
packages/renderer-pixi/src/camera-2d.ts        container transform, viewRect, screenToWorld (affine inverse)
```

- `new Application()`, `await app.init({ canvas, preference: 'webgl', antialias, resolution: dpr,
  autoDensity: false, autoStart: false })` (the page CSS sizes the canvas); the engine's rAF drives `app.renderer.render(app.stage)` inside
  `draw` (no Pixi ticker).
- Scene: `stage` → `world` container (camera transform) → [static layer, deco quads, projectile quads,
  player quads] in that order (= layer order, deviation 2).
- `InstancedQuads` per range group: a unit quad (4 vertices, 6 indices) + instance attributes `aPosePrev`,
  `aPoseCurr` (`float32x4`, `instance: true`), `aMetaPrev`, `aMetaCurr` (`uint32x4`, `instance: true`), each on
  its own `Buffer({ data, usage: VERTEX | COPY_DST })`; `geometry.instanceCount = count`. Upload:
  `gl.bufferSubData` with the frame view's subarray into the buffer Pixi created
  (`renderer.buffer.updateBuffer(buffer).buffer`), so `buffer.update()` is never called and nothing is copied on
  the CPU. A 16-byte probe at init falls back to a staging copy if the browser rejects `SharedArrayBuffer`
  views. `draw` is skipped while the GPU is more than two draws behind the last fenced upload (`gpu-queue.ts`):
  without vsync the command queue otherwise grows until `bufferSubData` blocks for up to 1 s. If Pixi's GL backend cannot bind integer attributes
  (check `getGlTypeFromFormat` / attribute setup in the pinned 8.x), fall back to `float32x4` over the same
  bytes + `floatBitsToUint` in GLSL (decision note).
- All deco kinds share one `InstancedQuads` (they are contiguous in slot order): kind → atlas frame from a
  `uniform vec4 uFrames[8]`, size per kind from `uniform vec2 uSize[8]`. So deco is **1 draw**.
- Shader: same interpolation/visibility/tint rules as §8.7; rotation via 2×2 matrix; `uWorld` = container
  world transform × projection (Pixi's global uniforms).
- Atlas: 256×256 canvas, circle (player), small circle (projectile), blob (rock), triangle (tree),
  square (crate), diamond (crystal), white with alpha so tint colors them. Built once into a `Texture`.
- Camera: pixels per unit = `screenHeightPx / zoom`; `world.position` centers `target`; y flipped (sim y up).
  `screenToWorld`/`viewRect` from the affine inverse, no allocation.
- `stats`: count draws by wrapping the GL context `drawElementsInstanced`/`drawElements` once at init in debug
  mode only; otherwise report the planned count.

**Draw-call plan (pixi):** static layer ≤ 2 (ground grid + walls Graphics) + deco 1 + projectiles 1 +
players 1 = **≤ 5** (≤ 8 budget). Same upload policy and budgets as three; submit ≤ 3 ms desktop.

---

### 10.3 Drop beams and upgrade glow (pencil renderer, issue 192)

- **Beams.** A rare, legendary, unique or set item on the ground (`gear_item` figure, rarity class in `gear`) gets a
  pencil beam (`pencil/drop-beams.ts`, effect `pillar`): about 13 m tall over a legendary (orange), unique (gold) or set
  (green) drop, 3.4 m over a rare (mustard). `PencilView` puts one upright quad per beam into the effect list after
  `fx.write` every frame (`PencilFx.upright`, the axis mode of `fx.js`), straight from the figures it draws: no
  particle, nothing to release, and the beam is gone the frame its drop is picked up or despawns. At most 24 beams,
  within 90 m of the camera's focus. **Graphics Low** (`quality` `low`): a beam three quarters the size, flat (no
  climbing hatching or ticks). The minimap marks a legendary drop with blip kind 7 and a unique or set one with kind 8
  (`minimap.js`): a larger dot in the rarity's colour with a ring.
- **Drop sounds.** `LootDropped` of an own item: `item:rare`, `item:legendary` or `item:unique`
  ([audio](../audio.md)).
- **Upgrade glow.** An avatar's `EntityInfo` carries, after its gear words, `GearUpgrades`: a `u32` with the upgrade
  level of each drawn piece (weapon, offhand, helm, chest, gloves, legs, boots), 4 bits a piece (15 and up read as 15),
  and the gear digest covers it, so a new level is sent again (`zone_info_ptr` word 18). `EntityInfo.value` still
  carries the main-hand weapon's level in bits 16..24 (the party id below). From **+5** a worn piece glows faintly (a
  sky pencil), from **+7** strongly (a flame pencil): in the gear pass the outline hull of the piece is widened and
  drawn as slanted strokes of the glow's pencil (a hatched aura), the metal takes the colour, and a strong glow runs a
  bright band up it. On Graphics Low the strokes and the band hold still (`GearPass.still`). Amulets, rings and the
  mount are not drawn and do not glow on the figure. The bag, the character sheet and market and mail rows show any
  item from +5 (jewels too)
  with a CSS glow on its icon (`glow-1`, `glow-2`; the strong one shimmers in steps unless reduced motion is asked
  for). On a desktop window from 760 px wide the bag panel widens (up to 860 px) and its paper doll sits left of the
  bag grid.
- **The paper doll is the hero's own picture.** The doll's figure is the own hero as the world draws it, worn gear and
  glow included: `PencilView.portrait` renders one extra frame with only a still copy of the hero, at its place, in a
  midday light, from a three-quarter view (no minimap, vignette or sprite cache), copies the middle into the doll's 2D
  canvas and puts the camera back; the frame drawn right after covers it in the same task. It runs only when the doll
  opens or is resized, the bag changes what is worn, or the hero's `EntityInfo` comes again (`doll-portrait.ts`), never
  every frame, and needs no canvas or WebGL context of its own. The extra frame leaves the play's next one alone: it
  builds no shadow map (it takes the play's), has its own paper anchor (`Renderer.renderAside`), leaves out the target's
  ring, guide, drop beams, rank rings and tethers, and does not count as the figures' next drawing. The hero stands
  alone on the panel's paper: the frame is `bare` (`Renderer.bare`), so the ground, props, sky and paper grain are not
  drawn and the final pass lays the figure over the panel's flat background colour (read from the page when the doll
  opens), with no frame round the picture. Until the first picture, and where the world cannot be drawn, the doll
  shows a pencil sketch.
- **Turning the doll.** A sideways drag across the picture turns the hero (a full turn across 240 px; the face goes the
  way the pointer goes; an upright drag still scrolls the sheet), and the ◀ ▶ buttons in its bottom corners ("Xoay
  trái", "Xoay phải"; 24 px, 32 px in touch mode) turn it 45°. A double click faces it back to the three-quarter view.
  Each turn asks for one picture (at most one a frame), and the turn is kept until the page reloads.
- **Cost.** No shader program of its own (issue 168): the beam is a case of the effect pass
  ([skill-effects.md §6.5](../content/skill-effects.md)), whose programs compile after the first frame, the glow a branch of the gear shader (renderer.js `warmExtra`), and the
  minimap's blip kinds are in its own program. A frame allocates nothing (§0.2).

- **Hero style.** Every avatar (`kind: 'player'`) is the modelled hero (`pencil/hero`, `hero.bin`) when the setting
  "Hero style" is New (the default), else the humanoid that townsfolk wear; `PencilView.setHeroStyle` switches in play.
  The setting is kept on the device with the other settings, `?hero=old|classic|new` overrides it for one page, and it is
  hidden where the figures are not meshes (iPhones and iPads, `?meshfigs=0`), which always draw the classic hero. Only the
  chosen style's file is fetched at the title; a page without `hero.bin` yet leaves avatars out for at most 2 s (10 s on the title) and then
  draws the classic ones, and does for good when the file fails. Title, creation preview and zone draw the same hero.

- **Pencil strokes.** Every figure, worn or dropped item and pet, and what the world lays hard (walls, stones, trunks), is
  drawn with the strokes of `pencil/strokes.js`, which follow the figure; the ground, the trees' crowns and the sky with the
  reference's `pencilLay`. "Hero style" Classic gives everything `pencilLay`, from the next load
  (`PencilViewOptions.classicStrokes`): a page compiles one set. Where the setting is hidden the new strokes are on, unless
  the link has `?hero=old`.

- **Monster rank (issue 246).** A common monster is drawn as before. An elite or a boss (`PencilEntity.rank` 1 or 2,
  monsters only) gets its own pencil, gold ochre or madder crimson (`ELITE_PENCIL`, `BOSS_PENCIL`): on its ink lines,
  as a rim where its surface turns from the eye (light on an elite), and, for a boss, a heavier outline. The rank rides
  in the figure's instance flags (`RANK_FLAG`, beside ghost and hover), so it is a uniform branch of each archetype's
  one program. A hovered or targeted one keeps its ink, mixed half way to the hover's. Under its feet `PencilView` puts
  one ground decal a frame (`pencil/rank-rings.ts`, effects `rank_elite`: one thin ring; `rank_boss`: a halo, a double
  ring and turning ticks, wider than the target's mark): at most 32, within 60 m of the camera's focus, none under a
  dead or burrowed monster, on every Graphics tier. The target frame's border, name and health bar take the same colour
  (`#target.elite`, `#target.boss`, game.css).
- **A barrier on the target.** A monster behind a barrier (the Warded affix: 30 % of its life, 15 % for a boss, back 6 s
  after the last hit; a boss phase) has `zflags::WARDED`. Its life stands still until the barrier is gone, so the target frame says so
  and its bar turns the barrier's blue (`#target.warded`, mmo.css).

### 10.4 Drop labels and the loot filter (issue 193)

- **Labels.** Every drop within 18 m of the hero and on screen has a name label (`features/mmo/drop-labels.ts`): the
  item's or unique's name in its rarity's colour, the material's name and count, the gold's amount, or the tonic. One
  pooled DOM node per entity slot; its words are built when the drop's `EntityInfo` arrives, its group changes or the
  filter changes, and a frame only writes the transforms that moved. Labels that would cover each other stack upwards
  (widths are estimated, so no layout is read). A frame places at most 32; legendary, unique and set ones go past
  that, up to 64. Labels take no pointer.
- **Showing** (issue 303, `features/mmo/drop-visibility.ts`): in the default **Auto** mode a label shows by itself for
  `SHOW_FOR` (8 s) after its drop was first seen, counted from the latest drop of its group (a drop that joins a pack
  starts its time again), then fades out over `FADE` (0.3 s): a CSS opacity transition, written by a frame only when it
  changes. After that a label shows while the player asks for labels: the Alt key is held (`keys.showLabels`; `AltLeft`
  and `AltRight` in `mmo-zone.ts`, prevented on both key events so Windows keeps its menu bar), the mouse is on a drop
  of its group (the figure under the pointer, found at input rate by `pickEntity` on a pointer move, cleared on
  `pointerleave`), or, on a touch screen, the **Drop labels** row of the touch menu is on (`touchLabels`, for this page
  only). **Always on** keeps every label on (the behaviour before the issue). **Only when held** never shows a label by
  itself. Legendary, unique and set gear follow the same rule: their beam and minimap mark (§10.3) already hold the
  eye, and one time for all keeps the rule plain. A label that is not shown takes no place in the stacking.
- **Grouping** (issue 238, `features/mmo/drop-groups.ts`): gold, materials (per material) and tonics within 3 m of
  an earlier drop of the same kind share one label, that of the first drop: gold shows the sum of its amounts, a
  material its total count, and tonics `name ×n` (`mmo.loot.count`). Gear keeps one label each. Gold, materials and
  tonics within `LOOT_MAGNET` (4 m, mirrored from the server's `MAGNET`) of the hero have no label: the server is
  drawing them in. A tonic the hero's belt has no room for is not drawn in at all (`loot.rs`, `belt_full`): it stays
  where it fell until a charge is used.
- **Filter** (`features/mmo/loot-filter.ts`, Settings, `localStorage` `mmo.loot.v1`, never synced): show gear names
  from All (default), Magic or Rare upwards. Legendary, unique and set gear, materials, gold and tonics always show
  (gems have no drop of their own). It hides labels only: the figure, beam, minimap mark, sound and pick-up stay.
- **Class mark** (on by default): a `✓` before gear whose base the hero's class can use, by the rule of `usable_by`
  (`rpg/items.rs`): weapons and off-hands by the class's weapon kinds, armour and jewellery for every class, a special
  base only for a class that lists it. `rb_bin_content_gen` writes it as `ITEM_BASE_CLASSES`.
- **About to vanish.** A drop with a minute or less left carries `zflags::EXPIRING` (GUARD's bit, read on a drop
  only): its label takes the `fading` class and blinks (a steady dim with reduced motion). When the hero's own
  (`PERSONAL`: its roll or its throw, though anybody may take it, mmo.md M9) rare or better item starts to fade, a toast says so (`mmo.loot.fading`), at most one per ~10 s. Lifetimes
  are the server's ([mmo.md §8.3](mmo.md) step 7).
- **No auto pick-up setting.** The server already takes gold, materials and tonics when their owner comes within
  4 m (`MAGNET`, issue 218; [mmo.md §8.3](mmo.md) step 7); the settings say so.

### 10.5 Tether lines (class branches, issue 403)

- **The lines held** (`features/mmo/tethers.ts`): every `Tether` event ([mmo.md §15.14](mmo.md)), ours and other
  players', in 64 fixed rows keyed by the holder and the line's number. A row goes when the server cuts it, when its
  ticks are up, when it was not told again for 4.5 s (two renewals), when either end dies, falls or its slot moves to
  another figure, and when an end is out of sight for 0.5 s (a renewal brings it back). One cut more than 0.3 s before
  its time, with both ends alive and in view, **snaps**.
- **Drawn** (`pencil/tether-lines.ts`): from chest to chest. Under 0.66 of its breaking length a line sags (0.9 m at
  most, kept over the ground) and lies in a shallow S to the sides, which shows from the high camera where the sag
  alone does not; past that it is straight and thins to under half at the break, and past 0.86 it
  trembles. A snapped one whips back to both ends in 0.42 s. A line that holds a foe is the **lash** (a rust twisted
  cord), one to a companion the **braid** (two green strands); another player's is paler and thinner.
- **Cost.** No program of its own: each straight piece is one axis quad of the effect pass, on its page `tamer`
  ([skill-effects.md §6.5](../content/skill-effects.md)) (as a drop
  beam, §10.3), 1 for a straight line, 7 for a hanging one, 4 on **Graphics Low** (which also leaves the tremble out).
  At most 64 lines within 48 m of the camera's focus and 16 flicks. A frame allocates nothing (§0.2). The line book's
  tests: `pnpm --filter web test:tethers`.

## 11. HUD (`apps/web/src/features/hud`)

Files:

```
apps/web/src/features/hud/hud.ts           Hud class: DOM built once, update(ctx) at 12 Hz, F3 debug panel
apps/web/src/features/hud/hud.css          imported by hud.ts (Vite)
apps/web/src/features/hud/strings.ts       prebuilt string tables: INT_STR[0..9999], PCT_SCALE[0..100] ("scaleX(0.37)"), YOU_NAME, BOT_NAME[8] ("BOT 3"), HUMAN_NAME[8] ("P3"); count() (≤ 999 999)
apps/web/src/features/hud/killfeed.ts      5 pooled rows, filled from Kill events
apps/web/src/features/overlay/fatal-overlay.ts  error overlay + reload button (onFatal)
```

```ts
export class Hud {
  constructor(root: HTMLElement, localPlayer: number);
  /** Called every frame from onFrame; internally returns at once unless >= 80 ms since the last update. */
  frame(ctx: FrameContext, render: RenderStats): void;
  /** Drains ctx.events every frame (not throttled) so the killfeed does not miss events. */
  toggleDebug(): void;
  dispose(): void;
}
```

Shows: own HP bar (`transform` from `PCT_SCALE`), respawn countdown (ticks → seconds via `INT_STR`),
scoreboard 8 rows (kills/deaths; row highlight for the local player; the name is `You`, `BOT n` when the frame's
player flags have `PLAYER_BOT`, else `Pn`, n = slot + 1; a slot without `PLAYER_CONNECTED` hides its row; online
matches fill free slots with bots, server.md D11), killfeed (5 rows, 4 s each), debug panel
(F3): FPS, frame p50/p95, tick avg/max µs, tier, backend, draw calls, triangles, visible/total, torn/stale/lost,
ticks dropped, snaps skipped.

Rules: every DOM node created in the constructor; an element's `textContent`/`style` is written only when its
cached value changed; numbers are formatted only through the tables (values above the table clamp to its
max). Exception: the debug panel's visible/total go to 999 999 (`count()`): above 9999 it joins an `INT_STR`
entry with a zero-padded 3-digit one, which allocates, at HUD rate and only while the panel is open. Killfeed text is concatenated on a Kill event (rare; accepted exception).
Budget: ≤ 1 ms on an update frame, ≈ 0 ms otherwise.

### 11.1 Party frame (MMO HUD, `social-ui.tsx` `PartyFrame`)

The MMO HUD's left column (under the player frame, above the chat) shows the party whenever the hero is in one,
a party of one included (mmo.md §11.2):

- **Header**: "Party (n/5)", with ★ when the player leads; a tap opens the Party & Guild panel (on touch it reads
  "Party n/5" and folds or unfolds the frame, §9.5; the panel is in the "⋯" sheet). An ✉ badge counts pending party
  invites; "⋯" opens the player's own actions (Invite, Leave).
- **A row per other member**: ★ for the leader, the name, then level · class, and the zone's name when they are in
  another zone or "Offline". The HP bar shows while they are in sight (from the zone snapshot), dashed while they are
  in the zone but out of sight, and is absent in another zone or offline. `data-state` is `seen`, `near`, `zone` or
  `off`.
- **Alone**: the hint "Chỉ có bạn — mời thêm người" ("Chỉ có bạn" on touch) with Invite (the online list, or the Party &
  Guild panel when the list is off).
- **Tap a member**: in sight and not yet the target, it targets them (the same target the click on their body sets);
  otherwise (or on a second tap, or a right click) their Details card opens (§11.2). With a mouse each row also has a
  small "Chi tiết" beside it; on touch the row's tap is the way in (the rows keep their width, one line each: the name
  and the level, or the zone or "Offline"; the class is on the card).
- **Not in a party** with a party invite waiting: only the ✉ badge, whose tap brings back the put-aside invite
  in the Party & Guild panel.
- **Desktop size**: below 600 px tall the detail line joins the name's line; the frame gives way before the chat's
  tabs and input (its rows scroll, the header stays). At 1150 × 500 the column has room for the header only.

Updates: the social overview (`GET .../social`, with each member's class and zone) is read every 10 s while in a
party (30 s otherwise) and at once when a player in sight carries the party flag (`ZFLAG_PARTY`) against the known
member list, at most every 5 s (doubling to 60 s while a read does not settle it). HP comes from `Social.seeMember` in the zone loop and is written to each row's signal
every 6th frame, rounded to 2 %, so a row redraws about 10 times a second only when it changes; the detail line is
resolved when the member changes, never on a health write. No per-frame allocation (§0.2).

### 11.2 Details card (MMO HUD, `person-ui.tsx` `PersonCard`)

One card for a person, whatever list they are in. It opens from "Chi tiết" (`data-act="details"`) on a row of the
Friends panel, a row of the party tab of the Party & Guild panel and a row of the online list, and from a party frame
row (§11.1). It is `Social.person` (a `Person`: id, name, level, class, zone, online). With a mouse it is a panel over
the list that opened it (above the other panels, below the yes/no dialogs); on touch a full sheet like the player
menu (`.mmo-player-sheet`, 44 px buttons in a grid), over the sheet that opened it. ✕ or Esc closes it.

- **Who**: the name and "Cấp n" as the title; the class; where they are: "Trực tuyến · Cùng vùng (zone)" (with "ở gần"
  while their avatar is drawn), "Trực tuyến · zone" in another zone, or "Ngoại tuyến". Tags: same party, party
  leader, friend (or a request sent, or one waiting on us), same guild, chat blocked.
- **Buttons**, only those that apply, Follow first:
  - **Theo sau** (`follow`): in sight, the player menu's Follow; otherwise the online list's Go to, which takes the
    gates to their zone and follows once there (§9.6). Disabled with the reason under the buttons when they are
    offline or no route reaches their zone. While following them it reads "Dừng theo sau" (`follow-stop`) and ends
    the follow; the walk badge ("Đang theo sau X — Dừng") shows as for any follow.
  - **Đi tới** (`goto`, same zone): walks to where they stand and stops.
  - **Nhắn riêng** (`whisper`, online).
  - **Mời vào đội** (`party`, online and not in our party; disabled while it is full), **Xóa khỏi đội** (`kick`, the
    leader on a member). On the player's own card only **Rời đội** (`leave`).
  - **Mời vào bang** (`guild`) when we have a guild and they are not in it.
  - **Kết bạn** (`friend`), **Đồng ý kết bạn** (`friend-accept`) on a request waiting on us, or **Xóa bạn** (`remove`,
    asked twice: `remove-sure`).
  - **Tỉ thí** (`duel`, same zone): the duel confirm while their avatar is in sight, else disabled ("come closer").
  - **Chặn chat / Bỏ chặn** (`mute`).
  - A button that hands over to the walk, the chat or a dialog closes the card and the panel under it.
- **Rows**: a friend row keeps Whisper and Invite and gains Details (Remove moved into the card); an online row's Kết bạn
  made way for Details, so it stays one line; a party tab row has Kick (the leader) and Details.

The card reads the online list once as it opens (`Online.refresh`) and merges it with the party and friend lists on
each draw: the online row first (where they are), then the party member, then the friend, then what the row that
opened it knew. It draws on those lists' reads and on the walk's state, never per frame; the avatar look-up
(`Social.findAvatar`) is a scan of the slots once per draw. `pnpm e2e friends` and `pnpm e2e party-chat` drive it on
a desktop (1280 × 720) and on phones (844 × 390, 667 × 290).

---

## 12. `apps/web` wiring and `pnpm gen renderer --keep`

### 12.1 Web files

```
apps/web/package.json                    deps: @repo/engine, @repo/contract, @repo/renderer-three, @repo/renderer-pixi
apps/web/vite.config.ts                  + worker: { format: 'es' }; build.target es2022; isolation headers kept
                                         + a `preview:noisolation` mode (env flag) without COOP/COEP for tier B tests
apps/web/play/index.html                 #game canvas + #hud root (the game at /play/), the first-load screen's slot
apps/web/src/app/boot-loader/            the first-load screen (12.3): boot-loader.ts (the app's API), inline.ts and
                                         inline.css (written into the page), vite-plugin.ts (writes them, the file list)
apps/web/src/main.ts                     start()
apps/web/src/app/start.ts                reads query (?tier, ?renderer, ?backend, ?deco), createEngine, wires features
apps/web/src/app/renderer.ts             loadRenderer(search): Promise<RendererAdapter>  (gen markers, 12.2)
apps/web/src/app/config.ts               SimConfig defaults (seed from query or 1, decoCount 50_000, tickHz 60, botMask 0xFE)
apps/web/src/features/arena-camera/follow-camera.ts   FollowCamera: smooth follow of own interpolated pose
apps/web/src/features/controls/bindings.ts + controls.ts
apps/web/src/features/hud/*              §11
```

`onFrame(ctx)` in `start.ts`, in order: read own pose from `ctx.pair` (prev/curr pose of slot `localPlayer`,
interpolated with `ctx.pair.alpha`, same rule as the shader) → `followCamera.update(x, y, frameMs)` →
`renderer.setCamera(cam)` → `renderer.viewRect(rect)` → `engine.setCullRect(rect.cx, rect.cy, rect.halfW + 4,
rect.halfH + 4)` (margin 4 u) → `renderer.screenToWorld(pointer, aim)` → `engine.input.sample(aim…, x, y)` →
`hud.frame(ctx, stats)`. Resize via `ResizeObserver` on the canvas → `renderer.resize`.

Renderer: `3d`, the only one (`pnpm gen renderer --keep 3d` ran; a touch page starts it `compact`, §9.5). Each is a separate dynamic-import chunk,
so a page loads one renderer (v4 principle 6 holds at runtime; `--keep` makes it hold in the repo).
`vite.config.ts` also puts `three.core.js` in its own `three-core` chunk (only the 3D chunk imports it); the
`three.webgpu.js` chunk stays over Vite's 500 kB warning because it is a single module.

### 12.2 `pnpm gen renderer --keep 2d|3d`

Files: `scripts/gen/gen.mjs` (dispatcher: `pnpm gen <target> [...]`; `targets/` per target),
`scripts/gen/targets/renderer.mjs`, root `package.json` `"gen": "node scripts/gen/gen.mjs"`.

Marker convention in source files (and only these files carry markers):

```ts
// gen:renderer-3d:begin
import('@repo/renderer-three').then((m) => m.createThreeRenderer())
// gen:renderer-3d:end
```

`apps/web/src/app/renderer.ts` has one block per renderer and a `// gen:renderer-select:begin/end` block with
the `?renderer=` switch. Markers are also used in `apps/web/src/app/start.ts` if it mentions a kind.

Steps of `--keep 2d` (mirror for 3d):

1. Refuse when `git status --porcelain` is non-empty (unless `--force`); `--dry-run` prints every step.
2. Delete `packages/renderer-three/`.
3. Remove `@repo/renderer-three` from `apps/web/package.json` dependencies.
4. In each marked file: drop the `renderer-3d` blocks, keep the `renderer-2d` block contents, replace the
   `renderer-select` block with the static call of the kept one; strip the kept block's marker lines.
5. Remove renderer-specific entries in `.prettierignore`, `eslint.config.mjs`, `.ls-lint.yml`, `turbo.json` if any
   (each listed in a `REFS` table in the script; the script fails if a listed file no longer has the expected line,
   so stale tables are caught).
6. `pnpm install` (lockfile update), then print `run pnpm check && pnpm --filter web build`.
7. Idempotent: `--keep 2d` when `renderer-three` is already gone prints "already 2d only" and exits 0;
   asking to keep the removed one fails with a clear message.

---

### 12.3 First-load screen (`app/boot-loader`)

`play/index.html` paints the first-load screen itself: the build (`vite-plugin.ts`) writes its markup in place of
`<!--boot-loader-->`, its CSS (`inline.css`, with the title's two font faces at their hashed names) in the head and its
script (`inline.ts`, about 5 kB as ES2017) right after the markup, so it is on the first paint before any bundle
arrives, on every browser and platform alike (no browser or device is skipped). The entry's own small stylesheet goes
in the page as well, so no file holds that first paint. It shows the app icon, the game's name, a hand-drawn bar (pen
outline, pencil hatching, the pencil on its edge), the % and the step, on the title's paper. The page background is
that paper too, so no blank colour shows before or after it.

- **Language:** `?lang=`, then the saved choice (`game.lang`), then Vietnamese; never the browser's. Its lines are
  `app.title` and `boot.*` of the web locales (`shared/i18n/locales`), which the build copies into the script.
- **Phases** (`PHASES` in inline.ts), in order: `code` (the boot's JS and CSS), `world` (the game text in the page's
  language), `gfx` (the renderer's programs linked and two title frames drawn: `view.compileProgress()`; on D3D11 also
  every figure program's first draw, below; and the world's props, `props.bin`, without which nothing is drawn), `account` (the saved session checked with the server, at once when signed
  out). `code` and `world` share 70 % of the bar by their bytes in the build; `gfx` 25 % (30 % of it the programs'
  link, 10 % the props' file by its bytes, the rest the first frame; on D3D11 see Done) and `account` 5 % (docs/performance.md, "First load").
- **Measured where it can be:** the build writes each boot file's path and bytes into the script (the entry's static
  imports and the boot chunk's, with their stylesheets) and the text chunk per language; a `PerformanceObserver` on
  resource entries counts each file as it arrives, from the network or the cache alike. The app reports the rest
  (`bootLoader.progress(phase, share)`); a share never goes back.
- **Eased where it cannot:** between reports the bar eases towards at most 85 % of what is left of the step it is in
  (a time constant per step), so it always moves, never goes back and never reaches 100 % before `done`. The shown
  value follows with a short ease; it writes the DOM only when the % or the bar's position changes.
- **Done:** `mmo-boot.tsx` calls `bootLoader.done()` once the title or sign-in screen is drawn (two frames after the
  programs linked), the session is checked and the fonts are in (at most 3 s more). **On ANGLE D3D11** (Chrome and Edge
  on Windows, `PencilView.heavyFirstDraws`) a program's first draw into the figure target builds its pixel shader again
  on the GPU process' main thread, which also paints the page: 0.5–3 s each on a cold shader cache, after the program's
  own link. There only the figures a zone shows are compiled and warmed (`view.wantFigures`, `features/mmo/
  zone-figures.ts`, issue 168), and, with the figures as meshes, **no raymarched program is made for one that meshes
  replace** (issue 429): it is not linked, not in the warm-up and not drawn raymarched while its meshes come, but left
  out of the frame until they are on (under the loading screen; later, its mesh's first draw comes as soon as it is
  linked). It is made after all where the meshes are off (`?meshfigs=0`), fail or take over 30 s for their files, or hold
  none of a state the figure shows. A raised guard is in the meshes of `mantlet`, `hush_poser` and `gall` (a second
  model, `<id>-guard.glb`) and of `shellsnap` (which draws it no differently); a burrow is in none. Models whose programs
  are the same source (the drop kinds, a figure's two looks) share one there. The lists are: heroes and townsfolk, the story's objects and marks, the six ambient monsters every
  overworld zone spawns, loot and arrows, then the zone's spots' monsters nearest its centre first and its events' world
  bosses (`ZONE_MONSTERS`, generated from the content), and a Tamer's companions. `gfx` waits for the start zone's set
  (Hearthmere: no character is known yet), the gear and sprite composite programs too (`view.warmNext()` under the
  screen; `view.warmProgress()` is the share): the links 10 %, the first frame 15 %, the warm-ups 75 %. The first time
  on a browser the hint line under the % says so at once (`boot.hint.windows`, then `mmo.gfxWarmed` is kept). The title
  sends them behind a fence (`view.gpuFence()`): none while the GPU has not run the last ones, one at a time while it
  takes over 60 ms over them, doubling up to 8 while it runs them at once (a warm visit: the browser kept the shaders).
  The screen goes only once the GPU has run the last (a fence waited for at most 60 s). A draw's compile happens when
  the GPU gets to it, long after the page sent it: sent unfenced, warm-ups counted as done compiled after the screen
  had gone, with the page frozen for 15 to 28 s (issue 429). Each zone's entry warms its own set before the zone starts
  (`launchTicket`: behind the hero list, or a zone change's overlay, below; a transfer starts the compiles as the zone
  fades out) and waits for the GPU to have run those draws (a fence, `view.gpuFence()`). An instance warms what it can
  hold: a dungeon or raid its theme's roster, boss and what they summon (`DELVE_MONSTERS`), a rift both themes' (its key
  names none), a lair its boss and summons (`LAIR_MONSTERS`), an arena no monsters; the jail and event instances still
  warm every figure. The zone itself never warms; a figure that no list named (a quest's or an event's own spawns,
  another player's companion) compiles when it first shows and is drawn once linked, a first draw in play. On a phone or tablet (`PencilView.sparing`,
  docs/decisions.md "Phones make only the figures they show") the same lists say which figures are made, one at a time
  and only those without meshes, and no screen waits for them. Elsewhere a first draw is cheap: every figure compiles after the first frame, the
  screen goes after the two frames and the title warms the rest one at a time, each at least twice the stall the last
  one caused; entering a zone warms whatever is left at once. The bar runs
  to 100 % (at least 4 bars a second), fades out in 0.26 s and the screen and its style leave the DOM: nothing of it
  runs once the game does. `?world` and `?bestiary` call it when their boot returns.
- **Zone change** (`features/mmo/zone-loading.ts`, `features/overlay/loading-overlay.tsx`): a transfer or a
  reconnect's relaunch has an "entering <zone>" overlay in this screen's style (the zone's content name, or a plain line
  where there is none; the bar and %). It goes up at once when the zone has figures to build, and the first draw waits
  three frames for it to be painted: such a draw holds the page, so what is on the screen then stays. Otherwise it goes
  up only if the change takes over 400 ms, and never once the new zone is in view. It goes when the hero has been in a
  frame and the ground around it is built, two frames running (the zone builds 6 ground chunks a frame until then, 2
  afterwards; a dungeon waits for its own ground), or 15 s after the engine started, whatever the zone shows, and at
  once when the link drops or the change fails. `LoadingOverlay` takes only a line and a share, for other loads. The
  hero list's entry has no overlay (issue #309).
- **Compiles ahead** (`features/mmo/zone-preload.ts`, ANGLE D3D11 only): 8 s into a zone, the figures of the four
  zones beside it that it does not show itself (`neighbourFigures`, the side nearest the hero first, 12 at most for
  each zone entered) are compiled one at a time when the page is idle (`view.preloadFigure`). Nothing is drawn: their
  first draws come with that zone's own warm-up. Nothing is fetched for a zone: figures, ground and sound are made in
  the page, and the sim's worker and wasm come from the browser's cache.
- **Return visit:** the card fades in from 200 ms after the page starts; a boot done within 400 ms (files from the
  cache) removes the screen at once, so at most a faint flash shows.
- **Upright phone (§9.5):** the screen shows as it is on an upright phone, and the sign-in card (or the title) is what
  shows when it leaves: no rotate hint comes after it. A device that had the removed rotated mode saved gets this plain
  screen too (`app/legacy-rotated.ts` clears the old key before anything boots).
- **Failure:** `showFatal` (fatal-overlay.ts) hands the error to `bootLoader.fail(null, message)` while the screen is
  up; a boot script or stylesheet that does not load does too (a window `error` listener). The card says why with
  Tải lại, and nothing else of the screen: no WebGL2, no float render targets or a lost context (`gpu`; on an iPhone or
  iPad its line says to update iOS, not a graphics driver), the world that cannot be drawn or whose file did not come
  (below), no cross-origin isolation (when the message
  says so; the MMO runs without it, tier B), a network error (also when the browser is offline) or the bare error. The
  card has `data-reason` (`network`, `files`, `webgl`, `gpu`, `draw`, `isolation`, `error`, `stall`) for tests. Once the screen is gone,
  failures go to the old overlays (`GraphicsLost`, `#fatal`).
- **The world cannot be drawn** (issue 338, docs/decisions.md "The raymarched world is gone"). There is no other way to draw
  it, so each case has an end (`PencilView.onFailed`, `onDroppedToLow`; `pnpm e2e draw-failures` forces them all):
  - *The props' file (`props.bin`) does not come or comes broken* (`features/mmo/world-props.ts`, `pencil/prop-file.ts`): a
    try without a byte for 15 s is given up, a slow one is not. It is asked for again after 1, 2, 4 and 8 s, past the
    browser's cache, and the hint line says so (`boot.hint.again`); after the fifth try the card (`files`) with Try again,
    which reloads. A host that answers with an error while `/version.json` names another build: the page reloads, once a
    build (`mmo.versionReload`, as §9.8), then the card. The world's code is in the boot's own files, no chunk apart.
  - *No `DecompressionStream`* for a raw stream (Safari and iOS before 16.4, Chrome before 103): `fflate`, a chunk of its own
    loaded only there.
  - *A program of the normal form does not compile or link, or the GPU cannot make a render target or the shadow map*
    (`renderer.js` `worldReady`, `noTargets`, `dropToLow`): the page goes on at Graphics Low with the low pencil for this
    visit, in play too. The stored setting stays, Settings says what is drawn, and the performance report counts it
    (`low-fallback`). A link that only takes long, or a context that is lost, is never taken for this.
  - *The low form fails too*: the card (`draw`, `boot.reason.draw`) with Try again, or over a running game the same words in
    the graphics' own notice (`GraphicsLost`). A low form that fails after the normal one has drawn changes nothing.
- **Stall:** no file in and no report for 20 s (a hidden tab does not count) shows "slow" with Tải lại; any news hides
  it again. After 3 s a first-visit hint says the first visit downloads the game once.
- **Motion:** only transforms and opacity move; `prefers-reduced-motion` stops the pencil, the fade-in and the fade-out (100 % holds 160 ms, then the screen goes).
- **API** (`boot-loader.ts`, for the app): `progress(phase, share)`, `done()`, `fail(reason | null, detail?)` (false
  when the screen is gone), `up`. A page without the screen gets a stand-in that does nothing. A new phase is a row in
  `PHASES`, a `boot.step.*` key in both locales and a name in `BootPhase`.
- **Not counted:** the sim's wasm loads and the zone's ground textures are made at zone entry, after the title, so they
  are not part of this screen (the zone has its own entry wait).
- **Checked by** `pnpm e2e loader` (slow 4G cold, every size and language, an old rotated-mode key, return visit, failures,
  reduced motion, Windows user agents), `pnpm e2e first-visit` and, on Windows, `pnpm e2e smooth-play` (cold and warm
  visits in the installed Chrome and Edge, the sign-in, the realm card and minutes of play with the hitch log).
- **Hitch log** (debug kit only, `features/debug/hitch-log.ts`): with `?hitches` (or `localStorage['debug.hitches']`)
  every frame over 50 ms goes to the console with what came with it: a program's first draw, Auto's scale or world
  shader change and the canvas or targets made again, a long animation frame (its script), a JS heap drop (GC), a zone
  change; or nothing seen on the main thread (the GPU process or the compositor). `__debug.hitches()` holds the counts.

### 12.4 Performance reports (`features/mmo/perf-report.ts`)

How the game runs on real players' machines, without knowing who they are (issue #172; the server side is server.md
§5.12).

- **What is measured:** each zone frame's time (`MmoZoneOptions.onFrameTime`, the engine's `frameMs`) while the world
  is played: not on the title, the Esc menu, Settings, Account or the map (the quiet screens of `frame-rate.ts`), not
  while the window is hidden. The frame after a gap (zone start, a quiet screen, the tab shown again) and frames over
  5 s are left out. A fixed `Uint32Array` histogram of 1 ms bins (and one for 1 s and more), the sum and the frames over
  50 and 100 ms: `record` allocates nothing.
- **The report:** fps average and the fps of the slowest 5 %, the p50/p95/p99 frame time, frames over 50 and 100 ms a
  minute, the Graphics setting (`?lite` reads as low), the Frame rate setting, the render scale the auto resolution
  reached, the WebGL renderer string (unmasked by `WEBGL_debug_renderer_info` where the browser allows), browser family
  and major version and OS family (from the user agent, only to group reports), touch mode, the window's CSS size and
  DPR, page start to the first drawn world and to the sign-in card, and the zone key. A random id made per page load
  ties a session's reports together.
- **Hitch causes** (`hitchCauses`, `features/mmo/hitch-causes.ts`): counts since the page loaded, no times and no places.
  The API takes at most 16 and refuses the whole report for a bad key, so a new one must fit (a test holds it). Only those
  that happened are sent:
  - `frame-zone`, `frame-auto`, `frame-first-draw`, `frame-ground`, `frame-none`: frames over 50 ms, by what came with them
    (the first 5 s of a zone, the Auto graphics scale changed, a program's first draw, a ground chunk's upload, nothing
    known). One cause a frame, in this order.
  - `hero-stand`, `hero-leap`: with the direction held and frames under 50 ms, the drawn hero stood for 50 ms to 1 s and ran
    on the same way, or went 1.8 times (and 0.25 units) farther than its speed gives. Not while a skill, a roll or a stun
    moves or holds it, nor in its first half second of running (a zone that loads is not a stand).
  - `stick-taken`, `stick-middle`: the touch stick gave no direction any more under the finger: the browser cancelled the
    pointer, or the finger came into the dead zone.
  - `link-250`, `link-1000`: nothing came from the server for that many ms while the client's own loop ran (a longer one
    counts in both).
  - `correction`, `resync`: the server had the hero more than half a tick's walk from where it was predicted; the whole zone
    was sent again.
  - `tick-late-25`, `tick-late-100`: a tick of the client's sim ran that many ms after it was due (in both, as above). A page
    that slept is not counted, nor a tick that a message from the server made due in the past.
  - `low-fallback`: 1 when the page had to go on at Graphics Low, whatever the setting says (§12.3); `graphics` then reads
    `low`. The sixteenth, so the last that fits. A page that could not draw at all sends nothing: a report needs frames.
- **When:** once after 3 minutes of play, then again when the tab hides or the page closes (`visibilitychange`,
  `pagehide`) if there are new frames, at most once a minute. `navigator.sendBeacon` with a JSON string (`text/plain`,
  no preflight); a `keepalive` fetch where there is no beacon. Nothing is retried.
- **Off switch:** Settings, "Send anonymous performance data" (`mmo.settings.perfReports*`), on by default, kept per
  device in `mmo.perfReports.v1` (never per account, never synced). Off, nothing is sent.

## 13. Implementation chunks

Each chunk is one PR-sized task for one worker, done = §0.1. Suggested model/effort follows the global worker
preferences (opus: design, wiring, concurrency; sonnet: modules and screens; haiku: exact fixes). Dependencies
are hard (the code does not compile without them).

### M1

| # | Chunk | Deps | Files (§) | Model / effort |
|---|---|---|---|---|
| 1 | **Math + lints.** `rb_sim_math` full API (2.2), clippy.toml additions, check-structure usize-field and mul_add rules (2.3), libm workspace pin | — | §2 | sonnet / medium |
| 2 | **RNG.** `Pcg32` + streams (3.2) | — | §3 | haiku / low |
| 3 | **Contract derive.** `layout.rs` traits + const fnv fns (4.2), `#[derive(Layout)]` and `#[derive(ContractEnum)]` with every compile_error rule (4.3) | — | §4.1–4.3 | opus / high |
| 4 | **Contract types + registry.** All structs/enums/consts (4.4), `REGISTRY`, `CONTRACT_FINGERPRINT`, `slot_layout` (4.5) | 3 | §4.4–4.5 | sonnet / medium |
| 5 | **Codegen bin + @repo/contract.** `rb_bin_contract_gen` (5.1), generated `layout.ts` (5.2), hand-written views and `packCommand*` (5.3), committed `contract.fingerprint`, `generate:contract`, `check.mjs` `contract-gen` step, GAME_BINS entry, `.gitignore`/`.prettierignore`/eslint ignores | 4 | §5 | sonnet / high |
| 6 | **World skeleton.** config + Tuning (6.2), arena map, SoA structs (6.3), `World::new` incl. deco init, `apply` + `Join`/`Leave`, read accessors, `state_hash` (6.6); `tick()` runs prologue/epilogue only | 1, 2, 4 | §6.1–6.4, 6.6 | sonnet / high |
| 7 | **Arena rules.** systems 1–6 of 6.5 (bots, movement + wall collide, fire, projectiles, hits, respawn) with events | 6 | §6.5 | opus / high |
| 8 | **Decorations system** (6.5 row 7) in range passes written for autovectorization; finalize the pipeline order | 6 | §6.5, 6.7 | sonnet / medium |

### M2

| # | Chunk | Deps | Files (§) | Model / effort |
|---|---|---|---|---|
| 9 | **bins/wasm.** `Sim` API (7.2), `InputMerger` (7.3), `SnapshotWriter` with culling and static-deco write-once (7.4), static image (7.5), `.cargo/config.toml`, `build-wasm.mjs`, turbo `build:wasm`, `@repo/sim-wasm` package (7.6) incl. parity tsconfig | 5, 7, 8 | §7 | opus / high |
| 10 | **Engine shared core.** `sab-layout.ts`, `SlotRingWriter/Reader` with the exact protocols of 8.2, input ring, event ring (8.3), `protocol.ts`, `detectTier` | 5 | §8.1–8.3 | opus / high |
| 11 | **Engine tier A.** `SimRunner`, `FixedStep`, `sim-worker.ts` (tier A path), `worker-host.ts`, `ring-source.ts` + `selectPair` (M2: `renderTick = +∞`), `engine.ts` frame pipeline, `adapter.ts` types, `FrameStats`, contract assert on ready | 9, 10 | §8.4–8.7 | opus / high |
| 12 | **Input.** actions, bindings, `KeyboardMouseDevice`, `InputSampler`, tier-A sink (9) | 10 | §9 | sonnet / medium |
| 13 | **renderer-three.** All files of 10.1, upload policy + ping-pong, TSL material, camera rig; record the uvec4 attribute finding in decisions | 11 | §8.7, §10.1 | opus / high |
| 14 | **Web wiring.** `start.ts`, `renderer.ts` with gen markers (3d block only for now), config, follow camera, controls, fatal overlay, vite worker config; 50k deco runs on `pnpm --filter web dev` | 11, 12, 13 | §12.1 | sonnet / medium |

### M2b

| # | Chunk | Deps | Files (§) | Model / effort |
|---|---|---|---|---|
| 15 | **renderer-pixi.** All files of 10.2; add its `gen:renderer-2d` block and the `?renderer=` select block in `renderer.ts` | 14 | §10.2 | sonnet / high |
| 16 | **`pnpm gen renderer --keep`.** `scripts/gen/gen.mjs`, `targets/renderer.mjs` (12.2). Verify by hand in a scratch copy of the repo (`git worktree add`), both directions, then delete the scratch worktree; do not commit a removal | 15 | §12.2 | sonnet / medium |

### M3

| # | Chunk | Deps | Files (§) | Model / effort |
|---|---|---|---|---|
| 17 | **Clock + interpolation.** `SimClock`, epoch seqlock in worker/control block, `renderTick` in `selectPair`, RESYNC handling, `visibility` pause/resume in worker, hidden-tab path end to end | 11 | §8.4–8.5 | opus / high |
| 18 | **Tier B.** worker pool + `frame`/`return`/`input`/`epoch` messages, `pool-source.ts`, tier-B input sink, `preview:noisolation` mode | 17 | §8.4–8.5, 9.3, 12.1 | opus / high |
| 19 | **Tier D.** `inline-host.ts`, plain-ArrayBuffer ring, `stepTicks`, `?tier=` override | 17 | §8.5 | sonnet / medium |
| 20 | **HUD.** `Hud`, string tables, killfeed, debug panel, wired into `onFrame` | 14, 17 | §11 | sonnet / medium |

Parallel lanes: {1, 2, 3} start together; 6 needs 1, 2, 4; 7 ∥ 8; 10 can start once 5 is merged (in parallel
with 6–9); 12 ∥ 13 after 11; 18 ∥ 19 ∥ 20 after 17.

---

## 14. Test and bench tickets (after the chunks)

| # | Ticket | What it proves | Covers |
|---|---|---|---|
| T1 | `rb_sim_math` + `rb_sim_rng` unit tests: golden values of libm calls (bit-exact constants), `wrap_angle`/`angle_diff` edges, PCG reference sequence, `below` range | wrapper and RNG are stable | 1, 2 |
| T2 | Contract tests: offsets/sizes of every struct, derive rejects bad input (`trybuild` dev-dep, or compile-fail doc tests), fingerprint stable across runs, `check-contract` rule table (4.6) via a temp fingerprint file, generated `layout.ts` snapshot | contract and codegen | 3, 4, 5 |
| T3 | World rules tests: movement clamp and wall push-out, fire cooldown, projectile life, hit/kill/score, respawn + invuln, bot determinism, command validation; `determinism.rs` (two runs, same hash every tick); replay golden (seed + scripted commands → committed hash at tick 600) | rules and determinism | 6, 7, 8 |
| T4 | No-alloc tests: counting `#[global_allocator]` in a test binary; warm up 60 ticks, then 600 × `world.tick()` and 600 × (`Sim::step` + `write_snapshot`) natively, assert 0 allocations | §0.2 Rust | 6–9 |
| T5 | Criterion benches: `world_tick_50k`, `state_hash_50k`, `snapshot_write_50k`; record baselines in `docs/performance.md` | §6.7, §7.4 budgets | 6–9 |
| T6 | Vitest: `SlotRing` protocol (scripted interleavings in one thread + a 2-thread stress with `worker_threads` and a SAB, 1 M frames, assert `torn == 0` and no read of a slot in WRITING), input/event rings incl. wrap and overflow, `selectPair` table, `SimClock` math, `packInput` parity with Rust fixtures | §8.2–8.5, §9 | 10, 11, 17 |
| T7 | Playwright smoke: tier A (default preview), tier B (`preview:noisolation`), tier D (`?tier=D`), both renderers, WebGL2 forced; no console errors, first frame < 3 s locally, contract assert passes, hidden-tab → visible snaps without errors | M2/M3 criteria | 11–20 |
| T8 | Playwright perf: 50k deco, 20 s, both renderers: FPS ≥ 60 desktop, main frame p95 ≤ 6 ms (`performance.measure` marks), draw calls within plan, engine `torn == 0`; heap stable (CDP `HeapProfiler` sampling: no growth trend after warm-up in tier A/D) | §0.2 TS, §14.1 v4 | 13–15, 20 |
| T9 | `pnpm gen renderer --keep` test: copies the repo to a temp dir, runs both directions, asserts `pnpm check` + `vite build` pass and no marker remains | §12.2 | 16 |
| T10 | Native ↔ wasm hash (M4 overlap, may move there): run the T3 replay in wasm under Node, compare with native | v4 §8 commitment | 9 |
| T11 | `bench-gate.mjs` baseline wiring for T5 + T8 numbers (gate stays `workflow_dispatch` only) | v4 §11 | T5, T8 |

---

## 15. Risks to verify inside the chunks

| Risk | Chunk | Fallback |
|---|---|---|
| TSL / three WebGL backend rejects `Uint32` (`uvec4`) instanced attributes | 13 | float attributes + bitcast (`floatBitsToUint`), note in decisions |
| Pixi 8 GL backend cannot bind integer attributes | 15 | same bitcast fallback in GLSL 300 es |
| `bufferSubData`/`writeBuffer` reject SAB-backed views in some browser | 13, 15 | per-range staging copy (detected by a probe at init) |
| Nested `setTimeout` clamping makes 60 Hz uneven in a throttled worker | 11, 17 | catch-up (max 3) + RESYNC already handle it; measure in T8 |
| `offset_of!` in const context inside derive output needs Rust ≥ 1.77 | 3 | toolchain is stable (current); nothing to do unless pinned older |
| `--max-memory` too low for 65 536 deco | 9 | 64 MB is ~10× the need; raise in `.cargo/config.toml` |
| `wasm-opt` from npm `binaryen` lags the Rust wasm features | 9 | `--dev` path works without it; pin a binaryen that knows the features used |
