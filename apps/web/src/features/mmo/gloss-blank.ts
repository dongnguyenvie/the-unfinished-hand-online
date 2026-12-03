// The Blank Page's marks (docs/content/skill-effects.md §4.10): the Words it writes for the party, which mend the ones
// who stand in them where they are read; the party's and strangers' Words, held until they are read; a foe's Words as
// a threat, held in red; Stand By You's ring on the figure it shields; and the trickle of drying ink. The own Words are
// resource-fx.ts's. Every record is made in the constructor: a frame or an event allocates nothing.
import { content, story } from '@repo/contract';
import {
  FX_COLORS,
  FX_RESERVED,
  LINE_FOE,
  type PencilEntity,
  type SkillCastFx,
  type Vec3,
} from '@repo/renderer-three/pencil';

import { AVATARS, type GlossKit, PAGE_GREEN, POSE } from './gloss-kit';

/** Whose a Word is, the `pageword` code: the hero's own is 0 (resource-fx.ts), the party's 1, a stranger's 2, a foe's 3. */
const OWN = 0;
const PARTY = 1;
const STRANGER = 2;
const FOE = 3;
/** Held Words of others at once, and stet marks at once. */
const HELD = 32;
const STETS = 4;
/** A held Word goes off to a blast of its writer this near it. */
const NEAR = 1.5;
/** Seconds a Word lasts when its skill has no `glyphLife`, and the radius of a Word with no `radius`. */
const GLYPH_LIFE = 20;
const RADIUS = 2.4;
/** A mend read reaches this far past a Word's radius: the avatars that stand there get a stroke each. */
const READ_REACH = 0.4;
const READ_STREAKS = 5;
const READ_LIFE = 0.7;
/** Stand By You: the ring's half width, the party's alpha, the seconds the barrier fades, the own barrier's grace, and the
 * ally's reach (`leastLife`) and barrier time (`duration`) when the skill has none. */
const STET_HALF = 1.2;
const PARTY_ALPHA = 0.7;
const STET_FADE = 0.6;
const OWN_GRACE = 0.4;
const LEAST_LIFE = 12;
const DURATION = 6;
/** The alpha of a party's and a stranger's Words; a foe's is full. */
const PARTY_WORD = 0.8;
const STRANGER_WORD = 0.55;
/** The drying trickle's half width, and its alpha. */
const TRICKLE_WIDE = 0.05;
const TRICKLE_ALPHA = 0.6;
/** A foe's threat is red ink. */
const FOE_INK: Vec3 = [0.78, 0.16, 0.1];

interface Held {
  used: boolean;
  actor: number;
  tier: number;
  x: number;
  z: number;
  r: number;
  from: number;
  until: number;
  threat: boolean;
  seed: number;
}

interface Ring {
  used: boolean;
  slot: number;
  tier: number;
  castAt: number;
  releaseAt: number;
  until: number;
  cued: boolean;
}

function held(): Held {
  return { used: false, actor: -1, tier: 0, x: 0, z: 0, r: 0, from: 0, until: 0, threat: false, seed: 0 };
}

function ring(): Ring {
  return { used: false, slot: -1, tier: OWN, castAt: 0, releaseAt: 0, until: 0, cued: false };
}

export class BlankPage {
  private on = false;
  private barrier = 0;
  private readonly marks: Held[];
  private readonly rings: Ring[];
  private readonly far = { x: 0, y: 0, z: 0 };

  constructor(private readonly kit: GlossKit) {
    this.marks = Array.from({ length: HELD }, held);
    this.rings = Array.from({ length: STETS }, ring);
  }

  reset(): void {
    for (const m of this.marks) m.used = false;
    for (const s of this.rings) s.used = false;
    this.barrier = 0;
  }

  /** The hero's class branch: the Blank Page's drying ink soaks into its page. */
  setBranch(main: number): void {
    this.on = main === content.BRANCH.blank_page;
  }

  /** One owner frame: the own Barrier. */
  owner(barrier: number): void {
    this.barrier = barrier;
  }

  /** `amount` of the own Wet Ink dried: the Blank Page's soaks into its oldest Word. */
  dried(amount: number): void {
    if (this.on) this.kit.host.page.soak(amount);
  }

  cast(c: SkillCastFx, skill: number, key: string, fork: number): void {
    const kit = this.kit;
    if (key === 'stet_other') {
      this.stet(c, skill, fork);
      return;
    }
    if (key !== 'word_mending' && key !== 'write_word' && key !== 'footnote') return;
    const p = story.SKILLS[skill]?.params;
    const radius = p?.['radius'] ?? RADIUS;
    const life = p?.['glyphLife'] ?? GLYPH_LIFE;
    const from = kit.now + c.delay;
    if ((c.own || c.party) && key !== 'footnote') kit.host.cue('page:written', c.ax, c.az, c.own, c.own ? 1 : 0.5);
    if (kit.whose(c.actor) === LINE_FOE) {
      // A foe's Words are a threat: all of them, held in red until they are read.
      if (key === 'footnote') this.footnote(c, fork, radius, from, life, FOE);
      else this.hold(c.actor, FOE, c.ax, c.az, radius, from, life, true);
      return;
    }
    // The hero's own Words are resource-fx.ts's; a party's or a stranger's mending Word is held here.
    if (c.own) return;
    const tier = c.party ? PARTY : STRANGER;
    if (key === 'footnote') return;
    if ((key === 'word_mending' && fork !== 2) || (key === 'write_word' && fork === 2)) {
      this.hold(c.actor, tier, c.ax, c.az, radius, from, life, false);
    }
  }

  /** A foe's footnote: one Word about the writer, or two on a ring of 1.6 m (fork 1). */
  private footnote(c: SkillCastFx, fork: number, radius: number, from: number, life: number, tier: number): void {
    const facing = Math.atan2(c.az - c.z, c.ax - c.x);
    const count = fork === 1 ? 2 : 1;
    const out = count > 1 ? 1.6 : 0;
    for (let i = 0; i < count; i++) {
      const a = facing + (i / count) * Math.PI * 2;
      this.hold(c.actor, tier, c.x + Math.cos(a) * out, c.z + Math.sin(a) * out, radius, from, life, tier === FOE);
    }
  }

  /** A word of `actor`'s goes off: the mend read where it is one that mends, and the held Word taken. */
  word(actor: number, x: number, z: number, element: number): void {
    const kit = this.kit;
    const mine = actor === kit.ownId;
    let r = 0;
    if (mine) {
      r = kit.host.page.mendingAt(x, z, element);
    } else {
      const m = this.blasted(actor, x, z);
      if (m && !m.threat) r = m.r;
    }
    if (r > 0) this.read(x, z, r, mine);
  }

  /** The held Word of `actor` nearest to a blast at (x, z), taken off the page. */
  private blasted(actor: number, x: number, z: number): Held | null {
    let hit: Held | null = null;
    let near = NEAR * NEAR;
    for (const m of this.marks) {
      if (!m.used || m.actor !== actor) continue;
      const d = (m.x - x) * (m.x - x) + (m.z - z) * (m.z - z);
      if (d <= near) {
        near = d;
        hit = m;
      }
    }
    if (hit) hit.used = false;
    return hit;
  }

  /** A mending Word of radius `r` is read at (x, z): a ring, and green strokes rise from those who stand in it. */
  private read(x: number, z: number, r: number, mine: boolean): void {
    const kit = this.kit;
    const host = kit.host;
    const reach = r + READ_REACH;
    host.cue('page:read', x, z, mine, mine ? 1 : 0.5);
    kit.burst('ring', x, host.view.world.surface(x, z) + 0.09, z, r, READ_LIFE, PAGE_GREEN, true);
    for (let slot = 0; slot < AVATARS; slot++) {
      const e = host.slots[slot];
      if (!e || e.dead) continue;
      if (slot !== kit.ownId && !host.party(slot)) continue;
      if (Math.hypot(e.x - x, e.z - z) > reach) continue;
      for (let i = 0; i < READ_STREAKS; i++) this.rise(e, i);
    }
  }

  /** What mending looks like: green crosses and upright strokes rising from an avatar's feet, one of each by turns. */
  private rise(e: PencilEntity, i: number): void {
    const kit = this.kit;
    const cross = i % 2 === 0;
    const o = kit.options(cross ? 0.23 : 0.45, READ_LIFE + 0.07 * i, FX_COLORS.LEAFY);
    o.vy = 1.5 + 0.25 * i;
    // A bar stood on end: a turned quad is stretched after its turn.
    if (!cross) {
      o.rot = Math.PI / 2;
      o.aspect = 0.16;
    }
    const a = (i * Math.PI * 2) / READ_STREAKS;
    kit.host.view.fx.spawn(
      cross ? 'heal' : 'strike',
      e.x + Math.cos(a) * 0.55,
      e.y + 0.5,
      e.z + Math.sin(a) * 0.55,
      o,
      FX_RESERVED,
    );
  }

  /** Holds a Word of `actor`'s at (x, z) until a blast of its writer, or `life` seconds from `from`. */
  private hold(
    actor: number,
    tier: number,
    x: number,
    z: number,
    r: number,
    from: number,
    life: number,
    threat: boolean,
  ): void {
    let m = this.marks[0] as Held;
    for (const q of this.marks) {
      if (!q.used) {
        m = q;
        break;
      }
      if (q.until < m.until) m = q;
    }
    m.used = true;
    m.actor = actor;
    m.tier = tier;
    m.x = x;
    m.z = z;
    m.r = r;
    m.from = from;
    m.until = from + life;
    m.threat = threat;
    m.seed = (actor % 11) * 0.09;
  }

  /** Stand By You: the ally the stet is for (or the caster), with a ring from the cast to its release and the barrier after. */
  private stet(c: SkillCastFx, skill: number, fork: number): void {
    const kit = this.kit;
    const host = kit.host;
    // The Blank Page's own, and a party's; a stranger's and a foe's stet has no mark.
    if (!c.own && !c.party) return;
    const p = story.SKILLS[skill]?.params;
    const slot = this.shielded(c, fork, p?.['leastLife'] ?? LEAST_LIFE);
    if (slot < 0) return;
    const now = kit.now;
    const releaseAt = now + c.delay;
    const s = this.freeRing();
    s.used = true;
    s.slot = slot;
    s.tier = c.own ? OWN : PARTY;
    s.castAt = now;
    s.releaseAt = releaseAt;
    s.until = releaseAt + (p?.['duration'] ?? DURATION);
    s.cued = false;
    // Margin Note (fork 1): a mending Word under the ally, the Blank Page's own by resource-fx.ts, a party's held here.
    if (fork === 1) {
      const e = host.slots[slot];
      const ax = e ? e.x : c.x;
      const az = e ? e.z : c.z;
      const r = p?.['radius'] ?? RADIUS;
      if (c.own) host.page.margin(host.view.world, ax, az, r, c.delay);
      else this.hold(c.actor, PARTY, ax, az, r, releaseAt, p?.['glyphLife'] ?? GLYPH_LIFE, false);
    }
  }

  /** The avatar a stet shields: the caster for fork 2; else the living one of the caster and its party within `reach` with the lowest life. */
  private shielded(c: SkillCastFx, fork: number, reach: number): number {
    if (fork === 2) return c.actor;
    const kit = this.kit;
    const host = kit.host;
    let best = -1;
    let least = Infinity;
    for (let slot = 0; slot < AVATARS; slot++) {
      const e = host.slots[slot];
      if (!e || e.dead) continue;
      if (slot !== c.actor && slot !== kit.ownId && !host.party(slot)) continue;
      if (Math.hypot(e.x - c.x, e.z - c.z) > reach) continue;
      const life = host.life(slot);
      if (life < least) {
        least = life;
        best = slot;
      }
    }
    return best;
  }

  private freeRing(): Ring {
    let pick = this.rings[0] as Ring;
    for (const s of this.rings) {
      if (!s.used) return s;
      if (s.until < pick.until) pick = s;
    }
    return pick;
  }

  /** One frame, after the figures are told: the held Words, the stet rings and, while ink dries, its trickle to the oldest Word. */
  draw(hero: PencilEntity, drying: boolean): void {
    const kit = this.kit;
    const now = kit.now;
    const host = kit.host;
    const { fx, world } = host.view;
    for (const m of this.marks) {
      if (!m.used) continue;
      if (now >= m.until) {
        m.used = false;
        continue;
      }
      if (now < m.from) continue;
      const alpha = m.tier === PARTY ? PARTY_WORD : m.tier === STRANGER ? STRANGER_WORD : 1;
      const color = m.tier === FOE ? FOE_INK : PAGE_GREEN;
      fx.put('pageword', m.x, world.surface(m.x, m.z) + 0.09, m.z, m.r, 0, 1, color, alpha, true, m.seed, m.tier);
    }
    for (const s of this.rings) {
      if (!s.used) continue;
      const self = s.slot === kit.ownId;
      if (now >= s.until || (self && now >= s.releaseAt + OWN_GRACE && this.barrier <= 0)) {
        s.used = false;
        continue;
      }
      const e = host.slots[s.slot];
      if (!e || e.dead) continue;
      const alpha = s.tier === OWN ? 1 : PARTY_ALPHA;
      const seed = (s.slot * 0.137) % 1;
      if (now < s.releaseAt) {
        // Wound up: the four dots close in on the figure until the release.
        const span = s.releaseAt - s.castAt;
        const code = span > 0 ? Math.min(0.99, (now - s.castAt) / span) : 0.99;
        fx.put('stetring', e.x, e.y + 0.07, e.z, STET_HALF, 0, 1, PAGE_GREEN, alpha, true, seed, code);
        continue;
      }
      if (!s.cued) {
        s.cued = true;
        host.cue('page:stet', e.x, e.z, s.tier === OWN, s.tier === OWN ? 1 : 0.6);
      }
      // Released: the barrier ring, fading in its last seconds.
      const fade = Math.min(1, (s.until - now) / STET_FADE);
      fx.put('stetring', e.x, e.y + 0.07, e.z, STET_HALF, 0, 1, PAGE_GREEN, alpha * fade, true, seed, 2);
    }
    if (drying && this.on && host.page.oldest(this.far)) {
      const dx = this.far.x - hero.x;
      const dz = this.far.z - hero.z;
      const len = Math.hypot(dx, dz);
      if (len > 0.3) {
        const mx = hero.x + dx / 2;
        const mz = hero.z + dz / 2;
        // A ground quad's half length is its size times its aspect.
        const aspect = len / (2 * TRICKLE_WIDE);
        fx.put(
          'dots',
          mx,
          world.surface(mx, mz) + 0.09,
          mz,
          TRICKLE_WIDE,
          Math.atan2(dx, dz),
          aspect,
          PAGE_GREEN,
          TRICKLE_ALPHA,
          true,
          0.29,
          POSE,
        );
      }
    }
  }
}
