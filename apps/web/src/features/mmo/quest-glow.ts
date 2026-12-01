// What an open objective asks for, picked out in the world for the hero who has it: a gold dashed ring on the ground
// and a gold star bobbing over each monster to hunt, each material drop to pick up and each thing to use. The flags
// are worked out when the quests change (an effect on the marks); a frame only moves held particles of the pencil
// effects pool, so it allocates nothing. Done objectives, other zones and anything beyond RANGE show nothing.
import { content, story } from '@repo/contract';
import {
  FX_COLORS,
  FX_RESERVED,
  type FxOpts,
  type Particle,
  type PencilEntity,
  type PencilFx,
} from '@repo/renderer-three/pencil';
import { effect } from '@preact/signals';

import type { Quests } from './quests';
import type { Objective } from './story-text';

/** Farther than this from the hero (m), nothing is picked out: the map marks the area. */
const RANGE = 48;
/** `foeArea`: the def is not hunted / counts wherever it is killed. Values from 0 are area ids. */
const NONE = -1;
const ANYWHERE = -2;
/** A drop's `ZoneMeta.ACTION` is its payload kind (sim loot.rs `DropPayload::kind`): 2 is a material. */
const DROP_MATERIAL = 2;
/** A use spot's ring (m) and how high its star stands; a puzzle's pieces lie close together, so theirs are small. */
const SPOT_RING = 1.7;
const SPOT_LIFT = 2.1;
const PIECE_RING = 0.75;
const PIECE_LIFT = 1.3;
/** An entity's star stands this high over its head. */
const HEAD_LIFT = 0.55;
const BOB = 0.14;
const MAX_SPOTS = 16;

interface Glow {
  ring: Particle | null;
  star: Particle | null;
  /** The entity the particles follow; null for a use spot. */
  e: PencilEntity | null;
  frame: number;
  x: number;
  z: number;
  lift: number;
  /** A use spot's ring size (m). */
  size: number;
}

const glow = (): Glow => ({ ring: null, star: null, e: null, frame: -1, x: 0, z: 0, lift: 0, size: 0 });

export class QuestGlow {
  /** By monster def: NONE, ANYWHERE, or the area a kill must be in. */
  private readonly foeArea = new Int16Array(content.MONSTER_KEYS.length).fill(NONE);
  /** By material id: 1 while a collect of it is open. */
  private readonly mats = new Uint8Array(content.MATERIAL_KEYS.length);
  private readonly slots: (Glow | undefined)[] = [];
  private readonly live: Glow[] = [];
  private readonly spots: Glow[] = Array.from({ length: MAX_SPOTS }, glow);
  private spotCount = 0;
  private any = false;
  private frame = 0;
  private time = 0;
  private hx = 0;
  private hz = 0;
  /** Reused spawn options: spawning copies them. */
  private readonly opts: FxOpts = {};
  private readonly stop: () => void;

  constructor(
    private readonly fx: PencilFx,
    private readonly quests: Quests,
    /** The story zone id of this zone (`story.ZONE_CELLS`), or -1. */
    private readonly zone: number,
    private readonly ground: (x: number, z: number) => number,
  ) {
    // The marks are set on every quest change: reading them subscribes.
    this.stop = effect(() => {
      if (quests.marks.value) this.rebuild();
    });
  }

  begin(time: number, hx: number, hz: number): void {
    this.frame++;
    this.time = time;
    this.hx = hx;
    this.hz = hz;
  }

  /** The entity in wire slot `slot` this frame: `kind` 7 a monster of def `def`, 9 a drop of payload `action`. */
  see(slot: number, e: PencilEntity, kind: number, def: number, action: number): void {
    if (!this.any || e.dead || def < 0) return;
    if (kind === 7) {
      const at = this.foeArea[def] ?? NONE;
      if (at === NONE || (at >= 0 && !inArea(at, e.x, e.z))) return;
    } else if (kind !== 9 || action !== DROP_MATERIAL || this.mats[def] !== 1) return;
    const dx = e.x - this.hx;
    const dz = e.z - this.hz;
    if (dx * dx + dz * dz > RANGE * RANGE) return;
    let g = this.slots[slot];
    if (!g) {
      g = glow();
      this.slots[slot] = g;
    }
    if (g.e !== e) this.drop(g);
    if (g.frame < 0) this.live.push(g);
    g.frame = this.frame;
    g.e = e;
    g.lift = e.height * e.scale + HEAD_LIFT + e.lift;
    if (!g.ring) g.ring = this.spawn('mark', e.x, e.y, e.z, e.radius * 2.6 + 0.45, e, 0.1);
    if (!g.star) g.star = this.spawn('quest', e.x, e.y + g.lift, e.z, kind === 7 ? 0.34 : 0.28, e, g.lift);
    if (g.star) g.star.dy = g.lift + Math.sin(this.time * 2.6 + slot) * BOB;
  }

  /** Lets go of what this frame did not see, and places the use spots near the hero. */
  end(): void {
    const hx = this.hx;
    const hz = this.hz;
    const live = this.live;
    let w = 0;
    for (let i = 0; i < live.length; i++) {
      const g = live[i] as Glow;
      if (g.frame === this.frame) live[w++] = g;
      else {
        this.drop(g);
        g.frame = -1;
      }
    }
    live.length = w;
    for (let i = 0; i < this.spotCount; i++) {
      const s = this.spots[i] as Glow;
      const dx = s.x - hx;
      const dz = s.z - hz;
      if (dx * dx + dz * dz > RANGE * RANGE) {
        this.drop(s);
        continue;
      }
      const y = this.ground(s.x, s.z);
      if (!s.ring) s.ring = this.spawn('mark', s.x, y + 0.08, s.z, s.size, null, 0);
      if (!s.star) s.star = this.spawn('quest', s.x, y + s.lift, s.z, s.size > PIECE_RING ? 0.36 : 0.24, null, 0);
      if (s.star) s.star.y = y + s.lift + Math.sin(this.time * 2.6 + i) * BOB;
    }
  }

  dispose(): void {
    this.stop();
    for (const g of this.live) this.drop(g);
    this.live.length = 0;
    for (const s of this.spots) this.drop(s);
    this.spotCount = 0;
  }

  private spawn(
    type: 'mark' | 'quest',
    x: number,
    y: number,
    z: number,
    size: number,
    follow: PencilEntity | null,
    dy: number,
  ): Particle | null {
    const o = this.opts;
    o.size = size;
    o.color = FX_COLORS.GOLD;
    o.ground = type === 'mark';
    o.hold = true;
    o.follow = follow;
    o.dy = dy;
    o.alpha = type === 'mark' ? 1.1 : 1;
    return this.fx.spawn(type, x, y, z, o, FX_RESERVED);
  }

  private drop(g: Glow): void {
    // The pool takes a released particle back once it fades, so the handles go now.
    this.fx.release(g.ring);
    this.fx.release(g.star);
    g.ring = null;
    g.star = null;
    g.e = null;
  }

  /** The flags and spots of the open objectives: the same ones the marks are built from (quests.ts `refresh`). */
  private rebuild(): void {
    this.foeArea.fill(NONE);
    this.mats.fill(0);
    for (let i = 0; i < this.spotCount; i++) this.drop(this.spots[i] as Glow);
    this.spotCount = 0;
    for (const a of this.quests.active.peek()) {
      const stage = a.ready ? undefined : story.QUESTS[a.quest]?.stages[a.stage];
      if (!stage) continue;
      let first = true;
      stage.objectives.forEach((o, i) => {
        if (((a.done >> i) & 1) !== 0 || (stage.mode === 'in_order' && !first)) return;
        first = false;
        this.want(o);
      });
    }
    let any = this.spotCount > 0;
    for (let i = 0; !any && i < this.mats.length; i++) any = this.mats[i] === 1;
    for (let i = 0; !any && i < this.foeArea.length; i++) any = this.foeArea[i] !== NONE;
    this.any = any;
  }

  private want(o: Objective): void {
    const here = (area: number): boolean => {
      const at = story.AREAS[area];
      return !!at?.placed && (this.zone < 0 || at.zone === this.zone);
    };
    if (o.kind === 'kill' && o.table !== 'rank') {
      if (o.area >= 0 && !here(o.area)) return;
      for (const def of o.foes) {
        const was = this.foeArea[def] ?? NONE;
        const now = o.area >= 0 ? o.area : ANYWHERE;
        this.foeArea[def] = was === NONE || was === now ? now : ANYWHERE;
      }
    } else if (o.kind === 'collect' && o.table === 'material') {
      const id = (content.MATERIAL_KEYS as readonly string[]).indexOf(o.target);
      if (id < 0) return;
      this.mats[id] = 1;
      // Its drop sources count wherever they fall.
      for (const def of o.foes) this.foeArea[def] = ANYWHERE;
    } else if (o.kind === 'interact' && o.area >= 0 && here(o.area)) {
      const at = story.AREAS[o.area];
      if (at) this.spot(at.x, at.z, SPOT_RING, SPOT_LIFT);
    } else if (o.kind === 'puzzle') {
      const puzzle = story.PUZZLES[o.puzzle];
      if (!puzzle || !here(puzzle.area)) return;
      const at = story.AREAS[puzzle.area];
      if (at) for (const [, dx, dz] of puzzle.elements) this.spot(at.x + dx, at.z + dz, PIECE_RING, PIECE_LIFT);
    }
  }

  private spot(x: number, z: number, size: number, lift: number): void {
    if (this.spotCount >= MAX_SPOTS) return;
    const s = this.spots[this.spotCount++] as Glow;
    s.x = x;
    s.z = z;
    s.size = size;
    s.lift = lift;
  }
}

/** The story zone id (`story.ZONE_CELLS`) of an overworld zone key `ow:<x>:<y>`, or -1 (as quests.ts `bind`). */
export function storyZone(key: string): number {
  const cell = /^ow:(-?\d+):(-?\d+)$/.exec(key);
  return cell ? story.ZONE_CELLS.findIndex((at) => at?.[0] === Number(cell[1]) && at[1] === Number(cell[2])) : -1;
}

function inArea(area: number, x: number, z: number): boolean {
  const a = story.AREAS[area];
  if (!a) return false;
  const dx = x - a.x;
  const dz = z - a.z;
  return dx * dx + dz * dz <= a.r * a.r;
}
