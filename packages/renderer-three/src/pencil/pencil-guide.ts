// The auto-walk guide (docs/specs/client.md §9.6): a dashed pencil trail along the route the hero walks or is shown,
// on the ground and on the minimap, and the pin a player drops on the zone map. The route is the caller's array,
// read in place; every frame only writes quads into the effect list and blips into the minimap (no allocation).
import type { PencilFx } from './pencil-fx';
import type { Vec3 } from './pencil-types';

/** Metres between two dashes on the ground, and how many are drawn ahead of the hero at most. */
const DASH_GAP = 1.1;
const DASHES = 48;
/** The first dash this far ahead of the hero, so the trail does not start under the feet. */
const DASH_START = 0.9;
/** How fast the dashes march along the route (m/s), so the trail reads as a way and not a fence. */
const DASH_MARCH = 0.9;
const DASH_SIZE = 0.26;
const DASH_ASPECT = 1.6;
/** Metres between two trail dots on the minimap, and how many at most (the minimap holds 32 blips in all). */
const MAP_GAP = 4;
const MAP_DOTS = 12;
/** Minimap blip kinds (vendor minimap.js `blipColor`): paper for the trail, sun for the pin. */
const BLIP_PAPER = 3;
const BLIP_SUN = 5;

const TRAIL: Vec3 = [0.93, 0.5, 0.16];
const PIN: Vec3 = [0.88, 0.33, 0.22];

/** The slice of the vendored minimap the guide writes to. */
export interface GuideMinimap {
  add(at: { x: number; z: number }, kind: number, size: number): void;
}

export class PencilGuide {
  private route: Float32Array = new Float32Array(0);
  /** Distance along the route to each waypoint, so the dashes stay put on the ground while the hero walks. */
  private arc: Float32Array = new Float32Array(0);
  private count = 0;
  private from = 0;
  private pinOn = false;
  private pinX = 0;
  private pinZ = 0;
  /** The minimap copies a blip's x and z when it is added, so one scratch point serves every blip. */
  private readonly blip = { x: 0, z: 0 };

  /** Shows the trail along `route` (x, z pairs, `count` of them), from the hero to the end. */
  show(route: Float32Array, count: number): void {
    this.route = route;
    this.count = Math.min(count, route.length >> 1);
    this.from = 0;
    if (this.arc.length < this.count) this.arc = new Float32Array(route.length >> 1);
    let s = 0;
    for (let i = 0; i < this.count; i++) {
      if (i > 0) {
        const dx = (route[i * 2] as number) - (route[i * 2 - 2] as number);
        const dz = (route[i * 2 + 1] as number) - (route[i * 2 - 1] as number);
        s += Math.sqrt(dx * dx + dz * dz);
      }
      this.arc[i] = s;
    }
  }

  /** The waypoint the hero walks to next: the trail starts there. */
  progress(from: number): void {
    this.from = from;
  }

  hide(): void {
    this.count = 0;
    this.from = 0;
  }

  setPin(x: number, z: number): void {
    this.pinOn = true;
    this.pinX = x;
    this.pinZ = z;
  }

  clearPin(): void {
    this.pinOn = false;
  }

  /** Lays the dashes and the pin into the effect list, after `fx.write`. */
  drawWorld(fx: PencilFx, surface: (x: number, z: number) => number, hx: number, hz: number, time: number): void {
    if (this.pinOn) {
      const y = surface(this.pinX, this.pinZ);
      fx.put('click', this.pinX, y + 0.05, this.pinZ, 0.8, 0, 1, PIN, 1, true, 0.37);
      fx.put('pin', this.pinX, y + 1.15, this.pinZ, 0.55, 0, 1.25, PIN, 1, false, 0.61);
    }
    if (this.from >= this.count) return;
    const r = this.route;
    // The dashes sit every DASH_GAP along the route, shifted forward by the march; `need` is the distance from the
    // hero to the first one at least DASH_START ahead.
    const wx = (r[this.from * 2] as number) - hx;
    const wz = (r[this.from * 2 + 1] as number) - hz;
    const at = (this.arc[this.from] as number) - Math.sqrt(wx * wx + wz * wz);
    const march = (time * DASH_MARCH) % DASH_GAP;
    let need = Math.ceil((at + DASH_START - march) / DASH_GAP) * DASH_GAP + march - at;
    let ax = hx;
    let az = hz;
    let placed = 0;
    for (let i = this.from; i < this.count && placed < DASHES; i++) {
      const bx = r[i * 2] as number;
      const bz = r[i * 2 + 1] as number;
      const dx = bx - ax;
      const dz = bz - az;
      const len = Math.sqrt(dx * dx + dz * dz);
      if (len > 1e-4) {
        const ux = dx / len;
        const uz = dz / len;
        const rot = Math.atan2(ux, uz);
        while (need <= len && placed < DASHES) {
          const x = ax + ux * need;
          const z = az + uz * need;
          // The far dashes fade, so the trail ends softly where the route runs on.
          const fade = 1 - placed / DASHES;
          fx.put(
            'dash',
            x,
            surface(x, z) + 0.05,
            z,
            DASH_SIZE,
            rot,
            DASH_ASPECT,
            TRAIL,
            0.35 + 0.65 * fade,
            true,
            0.13,
          );
          placed++;
          need += DASH_GAP;
        }
        need -= len;
      }
      ax = bx;
      az = bz;
    }
  }

  /** Adds the pin and the trail's dots to the minimap, within `range` metres of the hero; first, so the cap keeps them. */
  drawMap(mm: GuideMinimap, hx: number, hz: number, range: number): void {
    const b = this.blip;
    if (this.pinOn) {
      const dx = this.pinX - hx;
      const dz = this.pinZ - hz;
      if (dx * dx + dz * dz <= range * range) {
        b.x = this.pinX;
        b.z = this.pinZ;
        mm.add(b, BLIP_SUN, 3.6);
      }
    }
    if (this.from >= this.count) return;
    const r = this.route;
    let need = MAP_GAP;
    let ax = hx;
    let az = hz;
    let placed = 0;
    for (let i = this.from; i < this.count && placed < MAP_DOTS; i++) {
      const bx = r[i * 2] as number;
      const bz = r[i * 2 + 1] as number;
      const dx = bx - ax;
      const dz = bz - az;
      const len = Math.sqrt(dx * dx + dz * dz);
      while (need <= len && placed < MAP_DOTS) {
        const k = need / len;
        b.x = ax + dx * k;
        b.z = az + dz * k;
        const ox = b.x - hx;
        const oz = b.z - hz;
        if (ox * ox + oz * oz > range * range) return;
        mm.add(b, BLIP_PAPER, 1.3);
        placed++;
        need += MAP_GAP;
      }
      need -= len;
      ax = bx;
      az = bz;
    }
  }
}
