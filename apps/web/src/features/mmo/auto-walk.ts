// Auto-walk (docs/specs/client.md §9.6): walks the hero to a quest mark or a map pin along a grid route, or only
// shows the way. The route comes from the sim's A* (`zone_path`), asked once per leg; the hero walks it by the
// same unit stick the movement keys write, so it is never faster than held keys and the server checks it alike.
// Every frame only reads the route it holds (no allocation).
import { signal } from '@preact/signals';
import { story } from '@repo/contract';
import { ZONE_GATE_FLOATS, ZONE_PATH_MAX_POINTS, type ZoneAction } from '@repo/engine';
import type { PencilGuide } from '@repo/renderer-three/pencil';

import { t } from '../../shared/i18n';
import { zoneLabel, type ContentText } from '../../shared/i18n/content-text';
import { showToast } from '../world/hud-store';
import type { Mark } from './quests';

/** `walk` steers the hero; `guide` only draws the trail and leaves the keys to the player. */
export type WalkMode = 'walk' | 'guide';

export interface WalkTarget {
  x: number;
  z: number;
  /** How near counts as there (m). */
  reach: number;
  /** What the badge names. */
  label: string;
  /** The story zone it stands in (`story.ZONE_CELLS` index), -1 for this zone. */
  zone: number;
  /** The quest it is for, or -1. */
  quest: number;
  /** The map pin: arrival removes it. */
  pin: boolean;
}

/** What the badge shows; null when the hero is not being walked or guided. */
export interface WalkState {
  mode: WalkMode;
  label: string;
  /** The zone behind the gate the route leads to, or '' when the target is in this zone. */
  via: string;
  /** The target's zone when it is not the one behind the gate, else ''. */
  zone: string;
}

export interface WalkPin {
  x: number;
  z: number;
}

/** What auto-walk needs from the zone session. */
export interface WalkSink {
  send(action: ZoneAction): void;
  guide: PencilGuide;
  /** A walk starts: an open dialogue closes, so it does not stop the walk at once. */
  onStart(): void;
}

/** Reach for a quest NPC (under `TALK_RANGE`), an area (its middle half), the pin and a gate. */
export const REACH_NPC = 2.5;
export const reachArea = (r: number): number => Math.min(4, Math.max(1, r * 0.5));
const REACH_THING = 1.5;
const REACH_PIN = 0.8;
const REACH_GATE = 0.8;
/** A waypoint counts as passed this near (walking), or this near while only guided. */
const PASS_WALK = 0.6;
const PASS_GUIDE = 2.5;
/** Walking: less than STUCK_GAIN closer to the waypoint in STUCK_TIME seconds asks for a new route, STUCK_TRIES times. */
const STUCK_GAIN = 0.3;
const STUCK_TIME = 1.2;
const STUCK_TRIES = 3;
/** A route that ends short of the goal (its 256 points ran out) is asked again from its end, this many times. */
const MAX_LEGS = 12;
/** Guided: this far off the route, checked this often, asks for a new route from where the hero is. */
const OFF_ROUTE = 6;
const OFF_EVERY = 1.5;
/** A pin's route that ends this far from the click was not dropped on walkable ground. */
const PIN_SNAP = 2.5;

const ROUTE_FLOATS = ZONE_PATH_MAX_POINTS * 2;

/** What the path reply in flight is for. */
const ASK_NONE = 0;
const ASK_LEG = 1;
const ASK_PIN = 2;

export class AutoWalk {
  readonly state = signal<WalkState | null>(null);
  readonly pin = signal<WalkPin | null>(null);
  /** The pin's choice (walk there, only show the way, remove) is open on the zone map. */
  readonly pinAsk = signal(false);

  private sink: WalkSink | null = null;
  private text: ContentText = {};
  /** This zone's overworld cell, or none (a dungeon): then no gate leads anywhere. */
  private cellOn = false;
  private cellX = 0;
  private cellZ = 0;

  /** The route being walked or shown: `x, z` pairs, `routeCount` of them, from `routeNext` on still ahead. */
  readonly route = new Float32Array(ROUTE_FLOATS);
  private count = 0;
  private next = 0;
  private reached = false;
  private target: WalkTarget | null = null;
  /** How the last walk or guide ended ('arrived', 'failed'; '' while one runs or after a stop), for the probe. */
  private ended = '';
  private mode: WalkMode = 'walk';
  /** The current leg's goal: the target, or the gate towards its zone. */
  private legX = 0;
  private legZ = 0;
  private legReach = 0;
  private toGate = false;
  private legs = 0;
  /** Where the current route starts (the hero when it was asked). */
  private fromX = 0;
  private fromZ = 0;

  private reqId = 0;
  private asking = ASK_NONE;
  private wantGates = false;
  private pinX = 0;
  private pinZ = 0;

  private heroX = 0;
  private heroZ = 0;
  private bestD = Infinity;
  private stuckT = 0;
  private stuckTries = 0;
  private offT = 0;

  bind(sink: WalkSink, zoneKey: string, text: ContentText): void {
    this.sink = sink;
    this.text = text;
    const cell = /^ow:(-?\d+):(-?\d+)$/.exec(zoneKey);
    this.cellOn = cell !== null;
    this.cellX = cell ? Number(cell[1]) : 0;
    this.cellZ = cell ? Number(cell[2]) : 0;
    this.stop();
    this.clearPin();
  }

  /** The zone is gone (a transfer, a reload): the walk and the pin with it. */
  unbind(): void {
    this.stop();
    this.clearPin();
    this.sink = null;
  }

  get routeCount(): number {
    return this.count;
  }

  get routeNext(): number {
    return this.next;
  }

  /** True while the hero is being walked (not only guided). */
  get walking(): boolean {
    return this.target !== null && this.mode === 'walk';
  }

  /** Starts walking (or guiding) to `target`. */
  go(target: WalkTarget, mode: WalkMode): void {
    const sink = this.sink;
    if (!sink) return;
    this.stop();
    this.target = target;
    this.ended = '';
    this.mode = mode;
    this.legs = 0;
    this.stuckTries = 0;
    if (mode === 'walk') sink.onStart();
    if (target.zone >= 0 && this.cellOn && !story.ZONE_CELLS[target.zone]) {
      // A zone no overworld gate leads to (a dungeon's): there is no way to walk.
      this.fail(t('walk.toast.noWay'));
      return;
    }
    const here = target.zone < 0 || !this.cellOn || this.zoneOf(target.zone) === this.zoneOf(-1);
    if (here) {
      this.legX = target.x;
      this.legZ = target.z;
      this.legReach = target.reach;
      this.toGate = false;
      this.state.value = { mode, label: target.label, via: '', zone: '' };
      this.ask(ASK_LEG, target.x, target.z);
    } else {
      this.wantGates = true;
      this.state.value = { mode, label: target.label, via: '', zone: this.zoneName(target.zone) };
      sink.send({ kind: 'gates' });
    }
  }

  /** Walks to a quest mark (the zone map's, the tracker's, the guide arrow's). */
  goMark(m: Mark, mode: WalkMode = 'walk'): void {
    // A person is talked to from a step or two away; a place is reached once inside its middle; a thing is touched.
    const reach = m.npc >= 0 ? REACH_NPC : m.r > 0 ? reachArea(m.r) : REACH_THING;
    this.go({ x: m.x, z: m.z, reach, label: m.label, zone: m.zone, quest: m.quest, pin: false }, mode);
  }

  /** Walks to (or only shows the way to) the pin. */
  goPin(mode: WalkMode): void {
    const p = this.pin.peek();
    this.pinAsk.value = false;
    if (!p) return;
    this.go({ x: p.x, z: p.z, reach: REACH_PIN, label: t('walk.pin.label'), zone: -1, quest: -1, pin: true }, mode);
  }

  /** Drops the pin at (x, z) if it is walkable ground (a route that ends there); then asks what to do with it. */
  dropPin(x: number, z: number): void {
    if (!this.sink) return;
    this.pinX = x;
    this.pinZ = z;
    this.ask(ASK_PIN, x, z);
  }

  clearPin(): void {
    if (this.target?.pin) this.stop();
    this.pin.value = null;
    this.pinAsk.value = false;
    this.sink?.guide.clearPin();
  }

  /** Ends the walk or the guide (the badge's cancel, death, a transfer, arrival). */
  stop(): void {
    this.target = null;
    this.count = 0;
    this.next = 0;
    this.wantGates = false;
    if (this.asking === ASK_LEG) this.asking = ASK_NONE;
    this.sink?.guide.hide();
    if (this.state.peek() !== null) this.state.value = null;
  }

  /** A movement key, a click on the ground, a skill or an evade: the player took over a walk (a guide stays). */
  interrupt(): void {
    if (this.walking) this.stop();
  }

  onPath(id: number, points: Float32Array, count: number, reached: boolean): void {
    if (id !== this.reqId || this.asking === ASK_NONE) return;
    const kind = this.asking;
    this.asking = ASK_NONE;
    const n = Math.min(count, ZONE_PATH_MAX_POINTS);
    if (kind === ASK_PIN) {
      const ex = n > 0 ? (points[n * 2 - 2] as number) : this.heroX;
      const ez = n > 0 ? (points[n * 2 - 1] as number) : this.heroZ;
      const near = Math.hypot(ex - this.pinX, ez - this.pinZ) <= PIN_SNAP;
      const atHero = Math.hypot(this.pinX - this.heroX, this.pinZ - this.heroZ) <= PIN_SNAP;
      // A route that reached a goal it had to move is water or a wall: no pin there. A long one that ran out is
      // taken on trust; the walk asks again from its end.
      if ((reached && near) || (!reached && n > 0) || atHero) {
        if (this.target?.pin) this.stop();
        this.pin.value = { x: this.pinX, z: this.pinZ };
        this.sink?.guide.setPin(this.pinX, this.pinZ);
        this.pinAsk.value = true;
      } else {
        showToast(t('walk.toast.notGround'), '', 2.5);
      }
      return;
    }
    if (!this.target) return;
    if (n === 0) {
      if (this.within(this.legX, this.legZ, this.legReach)) this.arrive();
      else this.fail(t('walk.toast.noWay'));
      return;
    }
    this.route.set(points.subarray(0, n * 2));
    this.count = n;
    this.next = 0;
    this.reached = reached;
    this.bestD = Infinity;
    this.stuckT = 0;
    this.offT = 0;
    this.sink?.guide.show(this.route, n);
  }

  onGates(gates: Float32Array, count: number): void {
    if (!this.wantGates || !this.target) return;
    this.wantGates = false;
    const cell = story.ZONE_CELLS[this.target.zone];
    let best = -1;
    let bestScore = Infinity;
    let bestD = Infinity;
    for (let i = 0; i < count; i++) {
      const o = i * ZONE_GATE_FLOATS;
      const gx = gates[o] as number;
      const gz = gates[o + 1] as number;
      const tzx = gates[o + 3] as number;
      const tzz = gates[o + 4] as number;
      // The gate whose zone is nearest the target's (by cells), the nearest of those to the hero.
      const score = cell ? Math.abs(tzx - (cell[0] ?? 0)) + Math.abs(tzz - (cell[1] ?? 0)) : 0;
      const d = Math.hypot(gx - this.heroX, gz - this.heroZ);
      if (score < bestScore || (score === bestScore && d < bestD)) {
        best = i;
        bestScore = score;
        bestD = d;
      }
    }
    if (best < 0) {
      this.fail(t('walk.toast.noWay'));
      return;
    }
    const o = best * ZONE_GATE_FLOATS;
    this.legX = gates[o] as number;
    this.legZ = gates[o + 1] as number;
    this.legReach = REACH_GATE;
    this.toGate = true;
    const next = zoneLabel(this.text, `ow:${gates[o + 3] as number}:${gates[o + 4] as number}`, '?');
    const s = this.state.peek();
    if (s) this.state.value = { ...s, via: next, zone: s.zone === next ? '' : s.zone };
    this.ask(ASK_LEG, this.legX, this.legZ);
  }

  /**
   * Once a frame, after the movement keys: follows the route. Writes the stick (`st`) and returns true while it
   * walks the hero; false leaves the stick to the caller.
   */
  frame(hx: number, hz: number, dt: number, st: { moveX: number; moveY: number }): boolean {
    this.heroX = hx;
    this.heroZ = hz;
    const target = this.target;
    if (!target) return false;
    if (!this.toGate && this.within(this.legX, this.legZ, this.legReach)) {
      this.arrive();
      return false;
    }
    if (this.count === 0) return false;
    const r = this.route;
    const walk = this.mode === 'walk';
    const pass = walk ? PASS_WALK : PASS_GUIDE;
    // Pass the waypoints already reached.
    while (this.next < this.count - 1) {
      const dx = (r[this.next * 2] as number) - hx;
      const dz = (r[this.next * 2 + 1] as number) - hz;
      if (dx * dx + dz * dz > pass * pass) break;
      this.next++;
      this.bestD = Infinity;
      this.stuckT = 0;
    }
    this.sink?.guide.progress(this.next);
    const wx = (r[this.next * 2] as number) - hx;
    const wz = (r[this.next * 2 + 1] as number) - hz;
    const wd = Math.sqrt(wx * wx + wz * wz);
    const last = this.next === this.count - 1;
    if (last && wd < (this.toGate ? this.legReach : PASS_WALK)) {
      // The route's end. A gate that did not take the hero refused them (a toast says why); a route that reached a
      // goal the grid had to move (a mark in a wall) is as near as the ground goes; one that ran out goes on from here.
      if (this.toGate) this.stop();
      else if (this.reached) this.arrive();
      else this.again();
      return false;
    }
    if (!walk) {
      this.offT += dt;
      if (this.offT >= OFF_EVERY) {
        this.offT = 0;
        if (this.offRoute(hx, hz) > OFF_ROUTE) this.ask(ASK_LEG, this.legX, this.legZ);
      }
      return false;
    }
    // Stuck on something the grid does not know (a crowd, a closed door): a fresh route, then give up.
    this.stuckT += dt;
    if (wd < this.bestD - STUCK_GAIN) {
      this.bestD = wd;
      this.stuckT = 0;
    } else if (this.stuckT > STUCK_TIME) {
      if (++this.stuckTries > STUCK_TRIES) {
        this.fail(t('walk.toast.stuck'));
        return false;
      }
      this.ask(ASK_LEG, this.legX, this.legZ);
      return false;
    }
    st.moveX = wx / wd;
    st.moveY = wz / wd;
    return true;
  }

  /** For the debug kit's probe. */
  debugState(): Record<string, unknown> {
    const s = this.state.peek();
    return {
      mode: s ? s.mode : null,
      label: s?.label ?? '',
      via: s?.via ?? '',
      points: this.count,
      next: this.next,
      toGate: this.toGate,
      pin: this.pin.peek(),
      ended: this.ended,
    };
  }

  private again(): void {
    if (++this.legs > MAX_LEGS) {
      this.fail(t('walk.toast.noWay'));
      return;
    }
    this.ask(ASK_LEG, this.legX, this.legZ);
  }

  private ask(kind: number, tx: number, tz: number): void {
    const sink = this.sink;
    if (!sink) return;
    this.asking = kind;
    this.reqId = (this.reqId + 1) >>> 0;
    if (kind === ASK_LEG) {
      this.fromX = this.heroX;
      this.fromZ = this.heroZ;
      this.count = 0;
      sink.guide.hide();
    }
    sink.send({ kind: 'path', id: this.reqId, fx: this.heroX, fz: this.heroZ, tx, tz });
  }

  private arrive(): void {
    const target = this.target;
    this.stop();
    if (!target) return;
    this.ended = 'arrived';
    showToast(t('walk.toast.arrived', { name: target.label }), '', 2.5);
    if (target.pin) this.clearPin();
  }

  private fail(line: string): void {
    this.stop();
    this.ended = 'failed';
    showToast(line, '', 3);
  }

  private within(x: number, z: number, reach: number): boolean {
    const dx = x - this.heroX;
    const dz = z - this.heroZ;
    return dx * dx + dz * dz <= reach * reach;
  }

  /** Distance from the hero to the route's segment it is on. */
  private offRoute(hx: number, hz: number): number {
    const r = this.route;
    const i = this.next;
    const ax = i > 0 ? (r[i * 2 - 2] as number) : this.fromX;
    const az = i > 0 ? (r[i * 2 - 1] as number) : this.fromZ;
    const bx = r[i * 2] as number;
    const bz = r[i * 2 + 1] as number;
    const sx = bx - ax;
    const sz = bz - az;
    const len2 = sx * sx + sz * sz;
    const k = len2 > 1e-6 ? Math.min(1, Math.max(0, ((hx - ax) * sx + (hz - az) * sz) / len2)) : 0;
    return Math.hypot(hx - (ax + sx * k), hz - (az + sz * k));
  }

  /** The `ow:x:z` key of a story zone (-1: this one). */
  private zoneOf(zone: number): string {
    if (zone < 0) return `ow:${this.cellX}:${this.cellZ}`;
    const c = story.ZONE_CELLS[zone];
    return c ? `ow:${c[0] ?? 0}:${c[1] ?? 0}` : '';
  }

  private zoneName(zone: number): string {
    const key = this.zoneOf(zone);
    return key ? zoneLabel(this.text, key, key) : '';
  }
}
