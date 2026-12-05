// Auto-walk (docs/specs/client.md §9.6): walks the hero to a quest mark or a map pin along a grid route, or only
// shows the way. The route comes from the sim's A* (`zone_path`), asked once per leg; the hero walks it by the
// same unit stick the movement keys write, so it is never faster than held keys and the server checks it alike.
// Every frame only reads the route it holds (no allocation). It also walks to another hero and follows them (mmo.md
// §11.6): the target then moves, so the leg is asked again as they walk away, and on arrival the hero keeps a step
// or two behind. A goal in another overworld zone is walked to gate by gate: the route of zones comes from the
// content's zone graph (`ZoneRoute`), the walk is carried through each transfer and picks up again in the next zone.
import { signal } from '@preact/signals';
import { story } from '@repo/contract';
import { ZONE_GATE_FLOATS, ZONE_PATH_MAX_POINTS, type ZoneAction } from '@repo/engine';
import type { PencilGuide } from '@repo/renderer-three/pencil';

import { t } from '../../shared/i18n';
import { zoneLabel, type ContentText } from '../../shared/i18n/content-text';
import { showToast } from '../world/hud-store';
import type { Mark } from './quests';
import { ZoneRoute } from './zone-route';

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
  /** Another hero's name: the walk follows them once there (`follow`). */
  follow?: string;
  /** The target's zone key (`ow:<zx>:<zz>`) when `zone` cannot name it; '' or absent: by `zone`. */
  zoneKey?: string;
}

/** What the badge shows; null when the hero is not being walked or guided. */
export interface WalkState {
  mode: WalkMode;
  label: string;
  /** The zone behind the gate the route leads to, or '' when the target is in this zone. */
  via: string;
  /** The target's zone when it is not the one behind the gate, else ''. */
  zone: string;
  /** Walking to another hero (to follow them), or already beside them and following. */
  follow: '' | 'going' | 'following';
  /** Gates still to go through to the target's zone (0: it is in this one). */
  hops: number;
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
  /** The hero's level, for the zones' level gates on the way (mmo.md §13.9). */
  level(): number;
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
/** Following: there within FOLLOW_NEAR, and a new leg once they are FOLLOW_FAR away. */
export const FOLLOW_NEAR = 2.5;
const FOLLOW_FAR = 4;
/** Following: a hero that moved this far from the leg's goal asks for a new leg, at most every RETARGET_EVERY s. */
const RETARGET = 2;
const RETARGET_EVERY = 0.4;
/** A follow that went through a gate picks up again in the next zone for this long (ms). */
const RESUME_MS = 30_000;
/** A walk through a gate picks up again once the hero has stood this long (s) inside the next zone's cell. */
const CARRY_DELAY = 0.8;
/** An overworld zone's side (m): zone `ow:x:z` covers `x * ZONE_SIZE ± ZONE_SIZE / 2` (mmo.md §5.1). */
const ZONE_SIZE = 1024;
/**
 * Inside this share of a gate's radius the server has the hero (it freezes them for the transfer): the walk stops
 * steering and waits this long (s) for the transfer, which carries it on; a gate that turned the hero back ends it.
 */
const IN_GATE = 0.75;
const GATE_WAIT = 10;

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
  private boundKey = '';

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
  private gatesId = 0;
  private pinX = 0;
  private pinZ = 0;
  /** Following: where the hero followed was last seen, and whether the walk is beside them. */
  private folX = 0;
  private folZ = 0;
  private holding = false;
  private retargetT = 0;
  /** `see` came this frame, and so the last frame (the online list's older rows then wait). */
  private seenNow = false;
  private seenLast = false;
  /** The target zone's overworld cell (a gate leg leads towards it), and the land of it the target is on. */
  private goalX = 0;
  private goalZ = 0;
  private goalLand = 0;
  /** The target is in this zone: the gates were asked only to see whether its ground leads there. */
  private inZone = false;
  /** The target's zone key ('' for this zone), for the probe. */
  private goalKey = '';
  /** A follow that left through a gate: its name, until when it picks up again (`resume`). */
  private resumeName = '';
  private resumeUntil = 0;
  /** The overworld's zones and gates between them, planned towards the target's zone. */
  private readonly zones = new ZoneRoute();
  /** The zone behind the gate the current leg leads to (its `ow:` key), and gates left from here. */
  private nextKey = '';
  private hops = 0;
  /** A walk that went through a gate: what it was, in which mode, the zone it went into and until when (ms). */
  private carry: WalkTarget | null = null;
  private carryMode: WalkMode = 'walk';
  private carryKey = '';
  private carryUntil = 0;
  /** The carried walk, once this zone is the one it went into: it starts again `CARRY_DELAY` s on. */
  private pending: WalkTarget | null = null;
  private pendingMode: WalkMode = 'walk';
  private pendingT = 0;
  /** The radius of the gate walked to, and the seconds the hero has stood in it, the transfer not come yet. */
  private gateR = 0;
  private gateT = 0;

  private heroX = 0;
  private heroZ = 0;
  private bestD = Infinity;
  private stuckT = 0;
  private stuckTries = 0;
  private offT = 0;

  bind(sink: WalkSink, zoneKey: string, text: ContentText): void {
    this.sink = sink;
    this.text = text;
    this.boundKey = zoneKey;
    const cell = /^ow:(-?\d+):(-?\d+)$/.exec(zoneKey);
    this.cellOn = cell !== null;
    this.cellX = cell ? Number(cell[1]) : 0;
    this.cellZ = cell ? Number(cell[2]) : 0;
    this.stop();
    this.clearPin();
    // A walk that came through the gate into this zone goes on to its target from here.
    const carried = this.carry;
    this.carry = null;
    if (carried && zoneKey === this.carryKey && performance.now() <= this.carryUntil) {
      this.pending = carried;
      this.pendingMode = this.carryMode;
      this.pendingT = 0;
      this.state.value = { mode: this.carryMode, label: carried.label, via: '', zone: '', follow: '', hops: 0 };
    }
  }

  /** The zone is gone (a transfer, a reload): the walk and the pin with it. */
  unbind(): void {
    const t0 = this.target;
    if (t0?.follow && this.toGate) {
      this.resumeName = t0.follow;
      this.resumeUntil = performance.now() + RESUME_MS;
    } else if (t0 && this.toGate && this.nextKey) {
      // Through a gate on the way to another zone: the walk goes on in the next one (`bind`).
      this.carry = t0;
      this.carryMode = this.mode;
      this.carryKey = this.nextKey;
      this.carryUntil = performance.now() + RESUME_MS;
    }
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

  /** True while the hero is being walked (not only guided), or about to be again after a gate. */
  get walking(): boolean {
    return (this.target !== null && this.mode === 'walk') || (this.pending !== null && this.pendingMode === 'walk');
  }

  /** The hero being walked to or followed, or ''. */
  get following(): string {
    return this.target?.follow ?? '';
  }

  /** True while the walk heads for a gate (the target is in another zone). */
  get viaGate(): boolean {
    return this.toGate || this.wantGates;
  }

  /** The name of a follow that went through a gate into this zone, to pick up once they are seen here; or ''. */
  resume(): string {
    if (this.resumeName && performance.now() > this.resumeUntil) this.resumeName = '';
    return this.resumeName;
  }

  /**
   * Walks to the hero `name` at (x, z), last seen in zone `zoneKey`, and follows them once there. Their position comes
   * in through `see` while the walk runs; `lost` ends it.
   */
  goTo(name: string, x: number, z: number, zoneKey: string): void {
    this.resumeName = '';
    this.go({ x, z, reach: FOLLOW_NEAR, label: name, zone: -1, quest: -1, pin: false, follow: name, zoneKey }, 'walk');
  }

  /** Where the hero being followed is now (their avatar in view each frame, or the online list's few-second-old row). */
  see(x: number, z: number): void {
    if (!this.target?.follow) return;
    this.folX = x;
    this.folZ = z;
    this.seenNow = true;
  }

  /** The online list's row of the hero followed: used only while their avatar is out of sight. */
  seeFar(x: number, z: number): void {
    if (!this.seenLast) this.see(x, z);
  }

  /** The hero followed is gone from this zone (another zone, offline): the follow ends with `line`. */
  lost(line: string): void {
    if (this.target?.follow) this.fail(line);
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
    this.holding = false;
    this.retargetT = 0;
    this.folX = target.x;
    this.folZ = target.z;
    if (mode === 'walk') sink.onStart();
    const key = target.zoneKey || (target.zone >= 0 ? this.zoneOf(target.zone) || '?' : '');
    const cell = /^ow:(-?\d+):(-?\d+)$/.exec(key);
    this.goalX = cell ? Number(cell[1]) : 0;
    this.goalZ = cell ? Number(cell[2]) : 0;
    this.goalKey = key;
    // Outside the overworld only a target in a zone with no cell (the jail, from inside it) is here: an overworld
    // one has no way from a dungeon, whose ground its x, z do not name.
    const here = key === '' || key === this.boundKey || (!this.cellOn && target.zone >= 0 && !cell);
    if (!here && (!this.cellOn || !cell)) {
      // A zone no overworld gate leads to (a dungeon's), or none from here: there is no way to walk.
      this.fail(t('walk.toast.noWay'));
      return;
    }
    const follow = target.follow ? 'going' : '';
    this.inZone = here;
    if (here) {
      this.hops = 0;
      this.state.value = { mode, label: target.label, via: '', zone: '', follow, hops: 0 };
      // A zone cut in two by water: ask first whether the ground here leads to the target, or the way is through gates.
      const cellIndex = this.cellOn ? this.zones.index(this.cellX, this.cellZ) : -1;
      if (target.follow || !this.zones.split(cellIndex)) {
        this.legToTarget(target);
        return;
      }
      this.goalX = this.cellX;
      this.goalZ = this.cellZ;
      this.goalLand = this.zones.landAt(cellIndex, target.x, target.z);
    } else {
      this.goalLand = this.zones.landAt(this.zones.index(this.goalX, this.goalZ), target.x, target.z);
      // The zones to cross, before the gates are asked: a level gate on the way stops it here.
      if (!this.planZones(sink.level(), -1)) return;
      const hops = this.hops;
      this.state.value = { mode, label: target.label, via: '', zone: zoneLabel(this.text, key, key), follow, hops };
    }
    this.wantGates = true;
    this.gatesId = (this.gatesId + 1) >>> 0;
    sink.send({ kind: 'gates', id: this.gatesId, fx: this.heroX, fz: this.heroZ, tx: target.x, tz: target.z });
  }

  /** The leg that ends at the target itself, over this zone's ground. */
  private legToTarget(target: WalkTarget): void {
    this.legX = target.x;
    this.legZ = target.z;
    this.legReach = target.reach;
    this.toGate = false;
    this.ask(ASK_LEG, target.x, target.z);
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
    this.pending = null;
    this.count = 0;
    this.next = 0;
    this.wantGates = false;
    this.nextKey = '';
    this.gateT = 0;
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
      if (this.target.follow && !this.toGate) {
        // Beside them already, or the ground between is cut off for now: wait, and ask again as they move.
        this.count = 0;
        this.sink?.guide.hide();
        return;
      }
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

  /** The zone's gates, with those the ground under the hero leads to, and whether it leads to the target (`goal`). */
  onGates(id: number, gates: Float32Array, count: number, goal: boolean): void {
    const target = this.target;
    if (id !== this.gatesId || !this.wantGates || !target || !this.sink) return;
    this.wantGates = false;
    const zones = this.zones;
    const here = zones.index(this.cellX, this.cellZ);
    // The land the hero stands on is the one its reached gates stand on; -1 when it has none.
    let land = -1;
    for (let i = 0; i < count && land < 0; i++) {
      if ((gates[i * ZONE_GATE_FLOATS + 6] as number) !== 0) land = zones.gateLand(here, i);
    }
    const level = this.sink.level();
    if (this.inZone) {
      zones.plan(this.goalX, this.goalZ, this.goalLand, level);
      if (goal || land < 0 || zones.steps(here, land) <= 0) {
        this.legToTarget(target);
        return;
      }
      // On the other side of the water: out through a gate and in through another. The target's zone has to be named, so
      // the walk that comes through the first gate still knows it.
      this.target = { ...target, zoneKey: this.boundKey };
      this.goalKey = this.boundKey;
    }
    if (land < 0) {
      this.fail(t('walk.toast.noWay'));
      return;
    }
    if (!this.planZones(level, land)) return;
    const d = this.hops;
    let best = -1;
    let bestD = Infinity;
    for (let i = 0; i < count; i++) {
      // A gate on the hero's land, one nearer the target, into a zone the hero may enter; the nearest of those.
      if (zones.gateLand(here, i) !== land || zones.stepsThrough(here, i, level) !== d - 1) continue;
      const o = i * ZONE_GATE_FLOATS;
      const gd = Math.hypot((gates[o] as number) - this.heroX, (gates[o + 1] as number) - this.heroZ);
      if (gd < bestD) {
        best = i;
        bestD = gd;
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
    this.gateR = gates[o + 2] as number;
    this.gateT = 0;
    this.nextKey = `ow:${gates[o + 3] as number}:${gates[o + 4] as number}`;
    const next = zoneLabel(this.text, this.nextKey, '?');
    const s = this.state.peek();
    if (s) this.state.value = { ...s, via: next, zone: s.zone === next ? '' : s.zone, hops: d };
    this.ask(ASK_LEG, this.legX, this.legZ);
  }

  /**
   * Once a frame, after the movement keys: follows the route. Writes the stick (`st`) and returns true while it
   * walks the hero; false leaves the stick to the caller.
   */
  frame(hx: number, hz: number, dt: number, st: { moveX: number; moveY: number }): boolean {
    this.heroX = hx;
    this.heroZ = hz;
    this.seenLast = this.seenNow;
    this.seenNow = false;
    const pending = this.pending;
    if (pending) {
      // Come through a gate: once the hero stands in the new zone (not where the old one last drew them), the walk
      // goes on from there.
      const half = ZONE_SIZE / 2 - 1;
      const inside = Math.abs(hx - this.cellX * ZONE_SIZE) < half && Math.abs(hz - this.cellZ * ZONE_SIZE) < half;
      this.pendingT = inside ? this.pendingT + dt : 0;
      if (this.pendingT >= CARRY_DELAY) {
        this.pending = null;
        this.go(pending, this.pendingMode);
      }
      return false;
    }
    const target = this.target;
    // Waiting for the zone's gates: the leg held is the last walk's, so it must not count as arrived.
    if (!target || this.wantGates) return false;
    if (target.follow && !this.toGate) {
      if (this.followFrame(dt)) return false;
    } else if (!this.toGate && this.within(this.legX, this.legZ, this.legReach)) {
      this.arrive();
      return false;
    } else if (this.toGate && this.within(this.legX, this.legZ, this.gateR * IN_GATE)) {
      // In the gate: no steering and no stuck check while the server takes the hero through.
      this.gateT += dt;
      if (this.gateT >= GATE_WAIT) this.stop();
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
      else if (target.follow) {
        if (this.asking === ASK_NONE) this.ask(ASK_LEG, this.folX, this.folZ, true);
      } else if (this.reached) this.arrive();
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
      follow: s?.follow ?? '',
      followDist: this.target?.follow
        ? Math.round(Math.hypot(this.folX - this.heroX, this.folZ - this.heroZ) * 10) / 10
        : -1,
      resume: this.resumeName,
      hops: s?.hops ?? 0,
      nextZone: this.nextKey,
      goalZone: this.goalKey,
      carried: this.pending !== null,
    };
  }

  /**
   * Following, once a frame: keeps a step or two behind the hero followed. True when this frame is done (beside them,
   * or waiting for a route); false lets `frame` walk the route it holds.
   */
  private followFrame(dt: number): boolean {
    const dx = this.folX - this.heroX;
    const dz = this.folZ - this.heroZ;
    const d2 = dx * dx + dz * dz;
    this.retargetT += dt;
    if (this.holding) {
      if (d2 <= FOLLOW_FAR * FOLLOW_FAR) return true;
      this.holding = false;
      this.stuckTries = 0;
      this.ask(ASK_LEG, this.folX, this.folZ, false);
      return true;
    }
    if (d2 <= FOLLOW_NEAR * FOLLOW_NEAR) {
      // There: stand beside them until they walk off.
      const first = this.state.peek()?.follow === 'going';
      this.holding = true;
      this.count = 0;
      this.next = 0;
      if (this.asking === ASK_LEG) this.asking = ASK_NONE;
      this.sink?.guide.hide();
      const s = this.state.peek();
      if (s && first) {
        this.state.value = { ...s, follow: 'following', via: '', zone: '' };
        showToast(t('follow.toast.following', { name: s.label }), '', 2.5);
      }
      return true;
    }
    // They walked on: the leg's goal follows them, the old route walked meanwhile.
    const mx = this.folX - this.legX;
    const mz = this.folZ - this.legZ;
    if (mx * mx + mz * mz > RETARGET * RETARGET && this.retargetT >= RETARGET_EVERY && this.asking === ASK_NONE) {
      this.ask(ASK_LEG, this.folX, this.folZ, true);
    }
    return this.count === 0;
  }

  /**
   * Plans the gates from `land` of this zone (-1: not known yet) to the target's for a hero of `level`, and keeps how many
   * are left (`hops`). False when there is no way: a zone on it the hero may not enter yet names its level, else "no way".
   */
  private planZones(level: number, land: number): boolean {
    const zones = this.zones;
    const here = zones.index(this.cellX, this.cellZ);
    zones.plan(this.goalX, this.goalZ, this.goalLand, level);
    const d = zones.steps(here, land);
    if (d > 0) {
      this.hops = d;
      return true;
    }
    zones.plan(this.goalX, this.goalZ, this.goalLand, -1);
    const b = zones.blocker(here, land, level);
    if (b < 0) {
      this.fail(t('walk.toast.noWay'));
    } else {
      const key = `ow:${zones.cellX(b)}:${zones.cellZ(b)}`;
      this.fail(t('walk.toast.level', { zone: zoneLabel(this.text, key, key), level: zones.minLevel(b) }));
    }
    return false;
  }

  private again(): void {
    if (++this.legs > MAX_LEGS) {
      this.fail(t('walk.toast.noWay'));
      return;
    }
    this.ask(ASK_LEG, this.legX, this.legZ);
  }

  /** `keep`: the route held is walked on until the new one comes (a follow's leg after a moving hero). */
  private ask(kind: number, tx: number, tz: number, keep = false): void {
    const sink = this.sink;
    if (!sink) return;
    this.asking = kind;
    this.reqId = (this.reqId + 1) >>> 0;
    if (kind === ASK_LEG) {
      this.legX = tx;
      this.legZ = tz;
      this.retargetT = 0;
      this.fromX = this.heroX;
      this.fromZ = this.heroZ;
      if (!keep) {
        this.count = 0;
        sink.guide.hide();
      }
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
}
