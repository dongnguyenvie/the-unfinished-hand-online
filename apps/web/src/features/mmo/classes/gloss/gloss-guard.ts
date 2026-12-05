// The Sketch-Guard's marks (docs/content/skill-effects.md §4.10): the soldiers' feet, the Wall's ruled line and its snap,
// the Volley's brackets and its cue, the erase tag on the weakest soldier, the eraser's sweep where a soldier is rubbed
// out, Share the Ink's strokes, the form-up lines of others and the ink the soldiers hold (`hud.resHeld`). Every record
// and list is made here once: a frame or an event allocates nothing.
import { content } from '@repo/contract';
import {
  FX_COLORS,
  FX_RESERVED,
  LINE_FOE,
  type FxType,
  type PencilEntity,
  type SkillCastFx,
  type Vec3,
} from '@repo/renderer-three/pencil';

import { hud } from '../../../world/hud-store';
import { ZACTION_ATTACK } from '../../zone-audio';
import type { GlossKit } from './gloss-kit';

const { RED } = FX_COLORS;
/** Content rows: the archer of the Sketch-Guard, and its Rub Out. */
const BOW = content.PET_KEYS.indexOf('draftbow');
const RUB = content.SKILL_KEYS.indexOf('rub_out');
/** `formation` of an owner: 1 the Wall, 2 the Volley. */
const WALL = 1;
/** Colours: blueprint blue, its flash, and graphite. */
const BLUE: Vec3 = [0.29, 0.455, 0.68];
const BLUE_LIT: Vec3 = [0.52, 0.7, 0.92];
const GRAPHITE: Vec3 = [0.36, 0.34, 0.33];
/** Half the width of the Wall line's ground quad (a ground quad's size is that in metres), and of a soldier's foot. */
const LINE_SIZE = 0.45;
const FOOT_SIZE = 0.68;
/** The Wall line runs this far past each end swordsman, and a lone one gets a line this long (its half). */
const WALL_EXT = 1.4;
const LONE_HALF = 1.7;
/** Own soldiers and other avatars' soldiers kept a frame; the most form-up flashes at once. */
const OWN_MAX = 24;
const OTHER_MAX = 48;
const FORMS = 4;
/** Seconds of the Wall's snap, the Volley's flash, its cue's gap, a form-up flash, Share the Ink's window. */
const SNAP_S = 0.5;
const VOLLEY_S = 0.3;
const VOLLEY_CUE_S = 0.6;
const FORM_S = 0.7;
const SHARE_S = 1;
/** Seconds Rub Out stays on the bar after it was last seen there. */
const RUB_SEEN_S = 0.3;
/** Seconds a maximum holds with nobody standing before it counts as the whole inkwell. */
const SETTLED_S = 1;
/** Half a soldier's life: below it, the erase tag may mark the weakest. */
const HURT = 0.5;
/** The swordsman's life counts this much more when the weakest is picked: it is the one to keep. */
const SWORD_KEEP = 1.4;
/** Crumbs of an erased soldier and the strokes from a shared one, each to every other soldier. */
const CRUMBS = 5;
const SHARE_STROKES = 2;

interface Soldier {
  slot: number;
  owner: number;
  x: number;
  y: number;
  z: number;
  /** Over the head, where the marks stand. */
  head: number;
  life: number;
  bow: boolean;
}

interface Form {
  used: boolean;
  actor: number;
  at: number;
  until: number;
  foe: boolean;
}

function soldier(): Soldier {
  return { slot: -1, owner: -1, x: 0, y: 0, z: 0, head: 0, life: 0, bow: false };
}

export class SketchGuard {
  // The own soldiers of this frame, and of the frame before (to tell who went), and the count the frame before had.
  private own: Soldier[];
  private prev: Soldier[];
  private ownLen = 0;
  private prevLen = 0;
  private readonly others: Soldier[];
  private othersLen = 0;
  /** The swordsmen picked for a line, and the line itself. */
  private readonly picked: Soldier[];
  private readonly rule = { x: 0, z: 0, rot: 0, half: 0 };
  private readonly forms: Form[] = [];
  /** Each companion's action the last time it was told, for a volley's start. */
  private readonly lastAction: Int16Array;
  private formation = 0;
  private snapTo = -1;
  private snapCue = false;
  private flashTo = -1;
  private cueVolleyAt = -Infinity;
  /** The Wet Ink maximum now, when it last changed, the one with no own soldier standing, and what they hold. */
  private max = 0;
  private maxAt = 0;
  private base = 0;
  private heldNow = 0;
  private rubAt = -1;
  private shareAt = -1;
  private shareTo = -1;

  constructor(private readonly kit: GlossKit) {
    this.own = Array.from({ length: OWN_MAX }, soldier);
    this.prev = Array.from({ length: OWN_MAX }, soldier);
    this.others = Array.from({ length: OTHER_MAX }, soldier);
    this.picked = Array.from({ length: OWN_MAX + OTHER_MAX }, soldier);
    for (let i = 0; i < FORMS; i++) this.forms.push({ used: false, actor: -1, at: 0, until: 0, foe: false });
    this.lastAction = new Int16Array(kit.host.slots.length).fill(-1);
  }

  reset(): void {
    this.ownLen = 0;
    this.prevLen = 0;
    this.othersLen = 0;
    this.formation = 0;
    this.snapTo = -1;
    this.snapCue = false;
    this.flashTo = -1;
    this.cueVolleyAt = -Infinity;
    this.max = 0;
    this.base = 0;
    this.heldNow = 0;
    if (hud.resHeld.peek() !== 0) hud.resHeld.value = 0;
    this.rubAt = -1;
    this.shareAt = -1;
    this.shareTo = -1;
    this.lastAction.fill(-1);
    for (const f of this.forms) f.used = false;
  }

  /** One owner frame: the own formation (0 none, 1 Wall, 2 Volley), Wet Ink and its maximum. */
  owner(formation: number, max: number): void {
    if (formation === WALL && this.formation !== WALL) {
      this.snapTo = this.kit.now + SNAP_S;
      this.snapCue = true;
    }
    this.formation = formation;
    if (max !== this.max) {
      this.max = max;
      this.maxAt = this.kit.now;
    }
  }

  /**
   * What the standing soldiers take from the maximum: it is less than the one with nobody standing by that. A maximum
   * is taken as that one only after it has held a while, for the owner words are ahead of the figures.
   */
  private hold(now: number): void {
    if (this.ownLen === 0 && (this.base === 0 || now - this.maxAt > SETTLED_S)) this.base = this.max;
    const held = this.ownLen > 0 ? Math.max(0, this.base - this.max) : 0;
    if (held !== this.heldNow) {
      this.heldNow = held;
      hud.resHeld.value = held;
    }
  }

  cast(c: SkillCastFx, _skill: number, key: string, fork: number): void {
    const at = this.kit.now + c.delay;
    if (!c.own && key === 'form_up') this.formFlash(c.actor, at);
    // Share the Ink (fork 2): a soldier that goes within a second is shared out.
    if (c.own && key === 'rub_out' && fork === 2) {
      this.shareAt = at;
      this.shareTo = at + SHARE_S;
    }
  }

  /** A blast of `actor` that is an erasing: the eraser sweeps over the spot. True when it is drawn here. */
  blast(actor: number, x: number, z: number, r: number): boolean {
    const p = this.kit.recent(actor, 1.2);
    if (!p || (p['erase'] ?? 0) <= 0) return false;
    const own = actor === this.kit.ownId;
    const foe = this.kit.whose(actor) === LINE_FOE;
    const { view } = this.kit.host;
    const y = view.world.surface(x, z);
    const size = own ? 1.3 : 0.8;
    const alpha = own ? 1 : 0.45;
    this.particle('rubbed', x, y + 0.9, z, size, 0.8, BLUE, alpha, false, 0, 0, 0, 0, 0, 0, 1);
    for (let i = 0; i < CRUMBS; i++) {
      const a = (i * Math.PI * 2) / CRUMBS;
      this.particle(
        'bit',
        x,
        y + 0.5,
        z,
        0.09,
        0.6,
        GRAPHITE,
        alpha,
        false,
        Math.cos(a) * 1.2,
        1.6,
        Math.sin(a) * 1.2,
        4,
        0,
        0,
        1,
      );
    }
    // The pool appears after the sweep: it grows out to the blast's size.
    this.particle(
      'inkblot',
      x,
      y + 0.07,
      z,
      0.3,
      2.2,
      foe ? RED : GRAPHITE,
      own ? 0.85 : 0.5,
      true,
      0,
      0,
      0,
      0,
      (Math.max(0.9, r * 0.6) - 0.3) / 2.2,
      0,
      1,
    );
    this.kit.host.cue('guard:erase', x, z, own, own ? 1 : 0.5);
    return true;
  }

  /** Rub Out on the bar: noted with the time, so the erase tag can show. Never lights a slot. */
  ready(skill: number): boolean {
    if (skill === RUB) this.rubAt = this.kit.now;
    return false;
  }

  /** A new frame: the soldiers of the one that ended are kept, and a soldier gone within a share is shared out. */
  frame(): void {
    const now = this.kit.now;
    if (now >= this.shareAt && now <= this.shareTo) this.vanished();
    const t = this.prev;
    this.prev = this.own;
    this.own = t;
    this.prevLen = this.ownLen;
    this.ownLen = 0;
  }

  /** A companion in view: its content row, its owner's slot, its life 0 to 1 and what it is doing. */
  soldier(slot: number, e: PencilEntity, def: number, owner: number, life: number, action: number): void {
    if (slot >= this.lastAction.length) return;
    const was = this.lastAction[slot] as number;
    this.lastAction[slot] = action;
    if (e.dead || life <= 0) return;
    const bow = def === BOW;
    if (owner === this.kit.ownId) {
      if (bow && action === ZACTION_ATTACK && was !== ZACTION_ATTACK) this.volley(e);
      if (this.ownLen < OWN_MAX) this.fill(this.own[this.ownLen++] as Soldier, slot, owner, e, life, bow);
    } else if (this.othersLen < OTHER_MAX) {
      this.fill(this.others[this.othersLen++] as Soldier, slot, owner, e, life, bow);
    }
  }

  /** One frame, after the figures are told: the marks of the own soldiers, the formations and the erase tag. */
  draw(hero: PencilEntity): void {
    const kit = this.kit;
    const now = kit.now;
    const { fx } = kit.host.view;
    this.hold(now);
    if (this.snapCue) {
      this.snapCue = false;
      kit.host.cue('guard:snap', hero.x, hero.z, true, 1);
    }
    for (let i = 0; i < this.ownLen; i++) {
      const s = this.own[i] as Soldier;
      fx.put('soldierfoot', s.x, s.y + 0.06, s.z, FOOT_SIZE, 0, 1, BLUE, 0.55, true, (s.slot * 0.137) % 1, 0);
    }
    const flash = now < this.flashTo;
    for (let i = 0; i < this.ownLen; i++) {
      const s = this.own[i] as Soldier;
      if (!s.bow) continue;
      fx.put(
        'volleymark',
        s.x,
        s.head + 0.3,
        s.z,
        0.3,
        0,
        1,
        flash ? BLUE_LIT : BLUE,
        1,
        false,
        (s.slot * 0.137) % 1,
        flash ? 1 : 0,
      );
    }
    if (this.formation === WALL) {
      const m = this.pick(this.own, this.ownLen, -1);
      if (m > 0 && this.lineOf(m, hero)) {
        const snap = now < this.snapTo;
        this.drawRule(snap ? BLUE_LIT : BLUE, 1, snap ? 1 : 0, 0.3);
      }
    }
    this.drawForms(hero, now);
    this.drawEraseTag(now);
  }

  /** The erase tag: on the weakest own soldier, once rub_out is on the bar and a soldier is under half. */
  private drawEraseTag(now: number): void {
    if (now - this.rubAt > RUB_SEEN_S) return;
    let hurt = false;
    for (let i = 0; i < this.ownLen; i++) if ((this.own[i] as Soldier).life < HURT) hurt = true;
    if (!hurt) return;
    let weak = -1;
    let least = Infinity;
    for (let i = 0; i < this.ownLen; i++) {
      const s = this.own[i] as Soldier;
      const score = s.bow ? s.life : s.life * SWORD_KEEP;
      if (score < least) {
        least = score;
        weak = i;
      }
    }
    const s = this.own[weak] as Soldier | undefined;
    if (!s) return;
    const bob = 0.08 * Math.sin(now * 4);
    this.kit.host.view.fx.put(
      'erasetag',
      s.x,
      s.head + 0.95 + bob,
      s.z,
      0.46,
      0,
      1,
      BLUE,
      1,
      false,
      (s.slot * 0.137) % 1,
      0,
    );
  }

  /** Form Up's line through each other avatar's swordsmen, flashing for a moment: thin and quiet, red and heavy for a foe. */
  private drawForms(hero: PencilEntity, now: number): void {
    for (const f of this.forms) {
      if (!f.used) continue;
      const left = f.until - now;
      if (left <= 0) {
        f.used = false;
        continue;
      }
      if (now < f.at) continue;
      const m = this.pick(this.others, this.othersLen, f.actor);
      if (m === 0 || !this.lineOf(m, hero)) continue;
      const fade = Math.min(1, left / FORM_S);
      if (f.foe) this.drawRule(RED, fade, 1, 0.7);
      else this.drawRule(BLUE, 0.6 * fade, 0, 0.7);
    }
  }

  /** The ruled line in `this.rule`: its ground quad, with the ticks, the stops and `thick` (0 or 1). */
  private drawRule(color: Vec3, alpha: number, thick: number, seed: number): void {
    const r = this.rule;
    const { fx, world } = this.kit.host.view;
    fx.put(
      'ruleline',
      r.x,
      world.surface(r.x, r.z) + 0.07,
      r.z,
      LINE_SIZE,
      r.rot,
      r.half / LINE_SIZE,
      color,
      alpha,
      true,
      seed,
      thick,
    );
  }

  /** Soldiers left a share: each goes out where it stood, with a sweep and a few strokes to every other own soldier. */
  private vanished(): void {
    for (let i = 0; i < this.prevLen; i++) {
      const g = this.prev[i] as Soldier;
      if (this.isOwn(g.slot)) continue;
      this.particle('rubbed', g.x, g.y + 0.9, g.z, 1.3, 0.8, BLUE, 1, false, 0, 0, 0, 0, 0, 0, 1);
      for (let j = 0; j < this.ownLen; j++) {
        const s = this.own[j] as Soldier;
        const dx = s.x - g.x;
        const dz = s.z - g.z;
        const rot = Math.atan2(dx, dz) + Math.PI / 2;
        for (let k = 1; k <= SHARE_STROKES; k++) {
          const f = k / (SHARE_STROKES + 1);
          this.particle(
            'strike',
            g.x + dx * f,
            g.y + 0.6,
            g.z + dz * f,
            0.35,
            0.5,
            BLUE,
            1,
            false,
            dx * 1.4,
            0,
            dz * 1.4,
            0,
            0,
            rot,
            0.2,
          );
        }
      }
      this.kit.host.cue('guard:share', g.x, g.z, true, 0.5);
    }
  }

  private isOwn(slot: number): boolean {
    for (let i = 0; i < this.ownLen; i++) if ((this.own[i] as Soldier).slot === slot) return true;
    return false;
  }

  private fill(s: Soldier, slot: number, owner: number, e: PencilEntity, life: number, bow: boolean): void {
    s.slot = slot;
    s.owner = owner;
    s.x = e.x;
    s.y = e.y;
    s.z = e.z;
    s.head = e.y + e.height * e.scale + e.lift + 0.1;
    s.life = life;
    s.bow = bow;
  }

  /** A volley starts: the own archers' brackets flash, and one cue plays however many fire. */
  private volley(e: PencilEntity): void {
    const now = this.kit.now;
    this.flashTo = now + VOLLEY_S;
    if (now - this.cueVolleyAt >= VOLLEY_CUE_S) {
      this.cueVolleyAt = now;
      this.kit.host.cue('guard:volley', e.x, e.z, true, 0.6);
    }
  }

  /** An avatar other than the hero casts Form Up: its line is flashed for a moment. */
  private formFlash(actor: number, at: number): void {
    let f = this.forms[0] as Form;
    for (let i = 0; i < FORMS; i++) {
      const q = this.forms[i] as Form;
      if (!q.used) {
        f = q;
        break;
      }
    }
    f.used = true;
    f.actor = actor;
    f.at = at;
    f.until = at + FORM_S;
    f.foe = this.kit.whose(actor) === LINE_FOE;
  }

  /** The swordsmen of `list` (of `owner`, any when -1) into `picked`: how many. */
  private pick(list: Soldier[], n: number, owner: number): number {
    let m = 0;
    for (let i = 0; i < n; i++) {
      const s = list[i] as Soldier;
      if (s.bow || (owner >= 0 && s.owner !== owner)) continue;
      this.picked[m++] = s;
    }
    return m;
  }

  /**
   * The ruled line through the `m` picked swordsmen, into `rule`: the two farthest apart, extended past each; with one,
   * a short line across the way from the hero to it.
   */
  private lineOf(m: number, hero: PencilEntity): boolean {
    const r = this.rule;
    if (m === 1) {
      const s = this.picked[0] as Soldier;
      let ux = s.x - hero.x;
      let uz = s.z - hero.z;
      const len = Math.hypot(ux, uz);
      if (len < 0.01) {
        ux = 0;
        uz = 1;
      } else {
        ux /= len;
        uz /= len;
      }
      r.x = s.x;
      r.z = s.z;
      r.rot = Math.atan2(-uz, ux);
      r.half = LONE_HALF;
      return true;
    }
    let bi = 0;
    let bj = 1;
    let best = -1;
    for (let i = 0; i < m; i++) {
      const a = this.picked[i] as Soldier;
      for (let j = i + 1; j < m; j++) {
        const b = this.picked[j] as Soldier;
        const d2 = (b.x - a.x) ** 2 + (b.z - a.z) ** 2;
        if (d2 > best) {
          best = d2;
          bi = i;
          bj = j;
        }
      }
    }
    const a = this.picked[bi] as Soldier;
    const b = this.picked[bj] as Soldier;
    const dx = b.x - a.x;
    const dz = b.z - a.z;
    r.x = (a.x + b.x) / 2;
    r.z = (a.z + b.z) / 2;
    r.rot = Math.atan2(dx, dz);
    r.half = Math.sqrt(Math.max(best, 0)) / 2 + WALL_EXT;
    return true;
  }

  /** One particle of the Sketch-Guard, with its options set here: the shared options are reset each time. */
  private particle(
    type: FxType,
    x: number,
    y: number,
    z: number,
    size: number,
    life: number,
    color: Vec3,
    alpha: number,
    ground: boolean,
    vx: number,
    vy: number,
    vz: number,
    gravity: number,
    grow: number,
    rot: number,
    aspect: number,
  ): void {
    const o = this.kit.options(size, life, color);
    o.alpha = alpha;
    o.ground = ground;
    o.vx = vx;
    o.vy = vy;
    o.vz = vz;
    o.gravity = gravity;
    o.grow = grow;
    o.rot = rot;
    o.aspect = aspect;
    this.kit.host.view.fx.spawn(type, x, y, z, o, FX_RESERVED);
  }
}
