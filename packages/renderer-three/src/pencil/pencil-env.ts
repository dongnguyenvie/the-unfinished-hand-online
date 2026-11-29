// Sun, moon, night and golden hour from the hour of day. Port of procedural-rpg src/game/environment.ts (MIT,
// THIRD_PARTY_NOTICES.md), written in place so a frame allocates nothing.
import type { Vec3 } from './pencil-types';

export interface PencilEnv {
  hour: number;
  /** How dark the frame is drawn: `hourNight`, held at the night cap (`updateEnv`). */
  night: number;
  /** How much night the hour is, uncapped: the moon as key light, fireflies. */
  hourNight: number;
  gold: number;
  cloud: number;
  wind: [number, number];
  keyDir: Vec3;
  sunDir: Vec3;
  moonDir: Vec3;
  rockCol: Vec3;
}

export function createEnv(): PencilEnv {
  return {
    hour: 12,
    night: 0,
    hourNight: 0,
    gold: 0,
    cloud: 0.36,
    wind: [0.8, 0.45],
    keyDir: [0.4, 0.8, 0.3],
    sunDir: [0.4, 0.8, 0.3],
    moonDir: [-0.4, 0.6, -0.3],
    rockCol: [0.59, 0.56, 0.52],
  };
}

const smoothstep = (a: number, b: number, x: number): number => {
  const t = Math.min(1, Math.max(0, (x - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

function setNorm(out: Vec3, x: number, y: number, z: number): void {
  const l = Math.sqrt(x * x + y * y + z * z) || 1;
  out[0] = x / l;
  out[1] = y / l;
  out[2] = z / l;
}

/**
 * The most night drawn outdoors while the Dark nights setting is off: a light blue tint and stars, roads and figures
 * still clear (issue 106). The night rules (mmo.md M15) keep the real hour.
 */
export const READABLE_NIGHT = 0.4;

/** `nightCap` (0 to 1) holds the drawn night strength; the sun, moon and golden hour still follow the hour. */
export function updateEnv(env: PencilEnv, hour: number, rockTint: readonly number[], nightCap = 1): PencilEnv {
  env.hour = hour;
  const d = (hour - 5.5) / 15;
  const ang = d * Math.PI;
  const up = d >= 0 && d <= 1;
  setNorm(
    env.sunDir,
    Math.cos(ang) * 0.9,
    up ? Math.sin(ang) * 1.05 : -0.3,
    up ? 0.42 * Math.cos(ang * 0.5) + 0.2 : 0.4,
  );
  const sy = up ? env.sunDir[1] : -0.3;
  const m = ((hour + 24 - 20.5) % 24) / 9;
  setNorm(env.moonDir, -Math.cos(m * Math.PI) * 0.8, Math.max(0.08, Math.sin(m * Math.PI)) * 0.9 + 0.2, -0.45);

  const night = 1 - smoothstep(-0.08, 0.12, sy);
  env.hourNight = night;
  env.night = Math.min(night, nightCap);
  env.gold = (1 - smoothstep(0.1, 0.5, sy)) * (1 - night);
  const src = night > 0.5 ? env.moonDir : env.sunDir;
  setNorm(env.keyDir, src[0], Math.max(src[1], 0.34), src[2]);
  env.rockCol[0] = rockTint[0] ?? 0.59;
  env.rockCol[1] = rockTint[1] ?? 0.56;
  env.rockCol[2] = rockTint[2] ?? 0.52;
  return env;
}

/**
 * Each word until its hour. Night runs from sunset (20.5) to sunrise (5.5), where the night factor the rules use
 * (`stakes.rs`, mmo.md M15) passes one half, so the clock says Night while the night rules apply even though the
 * outdoor night is drawn light (issue 106). procedural-rpg's table called 0 to 5 o'clock Dawn.
 */
const HOURS: readonly [number, string][] = [
  [5.5, 'Night'],
  [7, 'Dawn'],
  [11, 'Morning'],
  [14, 'Midday'],
  [18, 'Afternoon'],
  [20.5, 'Dusk'],
  [24, 'Night'],
];

/** The HUD's word for the hour (after procedural-rpg src/ui/hud.tsx). */
export function hourName(hour: number): string {
  for (let i = 0; i < HOURS.length; i++) {
    const row = HOURS[i] as (typeof HOURS)[number];
    if (hour < row[0]) return row[1];
  }
  return 'Night';
}
