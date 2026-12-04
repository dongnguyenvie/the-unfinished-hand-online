// The figures as meshes: the production switch (issue 338). With
// it on (`PencilViewOptions.meshFigures.all`) the baked models of the humanoid, the creatures, pets, drops and missiles
// load in the background and each archetype is drawn as meshes once its own are ready (baked/figure-set.ts); until then,
// or for good when a file or a program fails, it is raymarched. A figure drawn only as meshes (an archetype with
// `meshOnly`, no SDF of its own) is marched as a common body then (stand-ins.js). With the switch off nothing loads.
//
// - What loads first: the archetypes a zone asks for (`want`, PencilView.wantMeshFigures), then any other seen in play.
//   Two at a time; the code is a chunk of its own (baked/figure-load.ts), fetched with the first.
// - No change in view: an archetype goes over to meshes at a frame's start only when none of its figures was drawn in
//   the last SEEN_FRAMES frames (so its first figure is drawn that way from its first frame), or at a zone's loading
//   screen (`warmLate`, PencilView.warmMeshFigures), for one that is always in view (the hero). One drawn only as meshes
//   goes over as soon as it is ready: what is in view is its stand-in. So does `hero`, the players' new style: a hero waits
//   a moment for it (`heroWaits`), and is the humanoid until then.
// - No first draw in play: the programs are optional (a failure is no error for the boot) and join the warm-up list
//   (renderer.js warmExtra, drawn into the entity target, as in a frame). Where a first draw is cheap (not ANGLE
//   D3D11) they are drawn once off screen as the archetype goes over; on D3D11 it waits, 'late', for warmNext or a
//   loading screen to draw them.
// - On a phone (PencilViewOptions.sparing) two archetypes at a time also covers their programs' links, and a figure in
//   view waits HOLD_MS for its meshes (`holds`) before its raymarched program is made.
// Per frame (`frame`, `seen`) it allocates nothing: map lookups and a loop over the archetypes in flight.
import type { Program } from './vendor/gfx/gl.js';
import { ARCHETYPES } from './vendor/gfx/passes/entities.js';
import type { AnyPass, MeshFigureSet } from './baked/figure-set';
import type { GearPass } from './gear/pass';

/** The players' figure in the new style (hero/pass.ts), loaded as an archetype is. */
export const HERO = 'hero';

/**
 * Where an archetype is: 'queued' and 'loading' (its files, then its passes made), 'linking' (its programs), 'late'
 * (linked, waiting for its first draws or a frame with none of its figures in view), 'on' (drawn as meshes), 'failed'
 * (raymarched for good on this page), 'none' (nothing to load: no baked model in this build).
 */
export type MeshFigureState = 'queued' | 'loading' | 'linking' | 'late' | 'on' | 'failed' | 'none';

/** The switch's own state, for the debug kit: 'off' when no archetype is wanted, else the archetypes' counts. */
export interface MeshFiguresInfo {
  all: boolean;
  states: Record<string, MeshFigureState>;
}

/** Frames an archetype must have been out of view before it goes over to meshes in play. */
const SEEN_FRAMES = 30;
/** Archetypes loading at once. */
const AT_ONCE = 2;
/** On a phone: how long a figure in view is left out while its meshes come; then it is raymarched until they are there. */
const HOLD_MS = 2000;
/** The same for a hero on the title: nothing is played there, and the old figure would be a second download. */
const TITLE_HOLD_MS = 10_000;
/** D3D11: meshes whose files are not here after this are given up on for the raymarched figure. */
const FILES_WAIT_MS = 30_000;

type Load = typeof import('./baked/figure-load');

interface Entry {
  archetype: string;
  meshOnly: boolean;
  state: MeshFigureState;
  seenFrame: number;
  /** When a figure of it was first held back (`holds`, on D3D11 `awaits`), ms; 0 for never. */
  heldAt: number;
  /** When it was asked for, ms. */
  askedAt: number;
  passes: AnyPass[];
  programs: Program[];
}

interface Frame {
  meshFigures: MeshFigureSet | null;
}
/** What this needs of the vendored renderer (renderer.js). */
interface Host {
  gl: unknown;
  heavyFirstDraws: boolean;
  sparing: boolean;
  framesDrawn: number;
  warmExtra: Program[];
  warmProgram(p: Program): boolean;
}
interface Cells {
  dropArchetype(archetype: string): void;
}

export class MeshFigureSwitch {
  /** The production switch: every baked archetype. Off, none loads. */
  readonly all: boolean;
  /** Debug: a set the debug kit put in place (PencilView.useMeshFigures); the switch leaves `frame.meshFigures` alone. */
  private overridden = false;
  private readonly host: Host;
  private readonly frame: Frame;
  private readonly cells: Cells;
  private readonly files: Readonly<Record<string, () => Promise<ArrayBuffer>>>;
  private readonly gear: GearPass;
  private readonly entries = new Map<string, Entry>();
  /** The archetypes in flight, in the order they load: what the per-frame loop looks at. */
  private readonly pending: Entry[] = [];
  private loading = 0;
  private frameNo = 0;
  /**
   * D3D11 (issue 429): set once the first loading screen is gone. From then a mesh figure that is waited for in view
   * has its first draws as soon as it is linked; under that screen they stay with the warm-ups it paces.
   */
  live = false;
  private code: Promise<Load> | null = null;
  private set: MeshFigureSet | null = null;

  constructor(
    host: unknown,
    frame: Frame,
    cells: Cells,
    gear: GearPass,
    opts: { all: boolean; files: Readonly<Record<string, () => Promise<ArrayBuffer>>> },
  ) {
    this.host = host as Host;
    this.frame = frame;
    this.cells = cells;
    this.gear = gear;
    this.all = opts.all;
    this.files = opts.files;
  }

  /** The archetypes a zone shows, first in line. */
  want(ids: Iterable<string>): void {
    for (const id of ids) this.request(id);
  }

  /** A figure of `archetype` drawn raymarched this frame (PencilView.build). */
  seen(archetype: string): void {
    const e = this.entries.get(archetype);
    if (e) e.seenFrame = this.frameNo;
    else if (this.request(archetype)) this.entries.get(archetype)!.seenFrame = this.frameNo;
  }

  /** Whether an archetype is (about to be) drawn as meshes; null while its files are on their way. */
  drawn(archetype: string): boolean | null {
    const s = this.entries.get(archetype)?.state;
    if (s === 'queued' || s === 'loading') return null;
    return s === 'linking' || s === 'late' || s === 'on';
  }

  /** On a phone: true while a figure in view of `archetype` is left out until its meshes are there (HOLD_MS at most). */
  holds(archetype: string): boolean {
    let e = this.entries.get(archetype);
    if (!e && this.request(archetype)) e = this.entries.get(archetype);
    if (!e || e.state === 'on' || e.state === 'failed' || e.state === 'none') return false;
    const now = performance.now();
    if (!e.heldAt) e.heldAt = now;
    return now - e.heldAt < HOLD_MS;
  }

  /**
   * A hero in view whose new style is not on yet. `true`: left out of the frame for it (HOLD_MS at most, on the title
   * TITLE_HOLD_MS, and only where no hero was drawn before: `old`); false: drawn as the humanoid. Asks for it.
   */
  heroWaits(old: boolean, title: boolean): boolean {
    let e = this.entries.get(HERO);
    if (!e && this.request(HERO)) e = this.entries.get(HERO);
    if (!e || e.state === 'on' || e.state === 'failed' || e.state === 'none') return false;
    const now = performance.now();
    if (!e.heldAt) e.heldAt = now;
    return !old && now - e.heldAt < (title ? TITLE_HOLD_MS : HOLD_MS);
  }

  /**
   * D3D11 (issue 429): whether the meshes replace the archetype's raymarched program, so that it is not made: false
   * where it is needed (the switch off, no baked model, a failure, files that take too long), null while the files are
   * coming. A state no model holds still has it made when a figure first shows it.
   */
  replaces(archetype: string): boolean | null {
    const e = this.entries.get(archetype);
    if (!e || e.state === 'failed' || e.state === 'none') return false;
    if (e.state === 'queued' || e.state === 'loading')
      return performance.now() - e.askedAt > FILES_WAIT_MS ? false : null;
    return true;
  }

  /**
   * D3D11: true while a figure of `archetype` is left out of its frames for meshes that will replace its raymarched
   * program and are not on yet. Asks for them.
   */
  awaits(archetype: string): boolean {
    let e = this.entries.get(archetype);
    if (!e && this.request(archetype)) e = this.entries.get(archetype);
    if (!e || e.state === 'on' || this.replaces(archetype) === false) return false;
    if (!e.heldAt) e.heldAt = performance.now();
    return true;
  }

  /** At a frame's start: the archetypes ready go over to meshes (unless a figure of theirs is in view, raymarched). */
  tick(): void {
    this.frameNo++;
    const list = this.pending;
    for (let i = 0; i < list.length; i++) {
      const e = list[i] as Entry;
      if (e.state === 'linking') {
        this.linking(e);
        if (this.host.sparing && e.state !== 'linking') this.next();
      }
      const free = e.meshOnly || this.frameNo - e.seenFrame > SEEN_FRAMES;
      if (e.state === 'late' && free && this.warmed(e, this.live && e.heldAt > 0)) this.turnOn(e);
      // Out of the loop for good (a splice a change of state, not a frame).
      if (e.state === 'on' || e.state === 'failed' || e.state === 'none') list.splice(i--, 1);
    }
  }

  /**
   * At a zone's loading screen: every archetype linked draws its programs once (off screen) and goes over to meshes, in
   * view or not. True when one did.
   */
  warmLate(): boolean {
    let any = false;
    for (const e of this.pending) {
      if (e.state === 'linking') this.linking(e);
      if (e.state === 'late' && this.warmed(e, true)) {
        this.turnOn(e);
        any = true;
      }
    }
    return any;
  }

  /** True when nothing a zone asked for is still on its way (on, late, failed or nothing to load). */
  settled(): boolean {
    for (const e of this.pending)
      if (e.state === 'queued' || e.state === 'loading' || e.state === 'linking') return false;
    return true;
  }

  info(): MeshFiguresInfo {
    const states: Record<string, MeshFigureState> = {};
    for (const [id, e] of this.entries) states[id] = e.state;
    return { all: this.all, states };
  }

  /** Debug: the debug kit's set in place of the switch's (true), or the switch's back (false). */
  override(on: boolean): void {
    this.overridden = on;
    if (!on && this.set && this.set.passes.length) this.frame.meshFigures = this.set;
  }

  /** Debug: whether an archetype is drawn as meshes by the switch. */
  state(archetype: string): MeshFigureState | null {
    return this.entries.get(archetype)?.state ?? null;
  }

  /** Starts an archetype's load when the switch takes it; false when it does not (or it is known already). */
  private request(archetype: string): boolean {
    if (this.entries.has(archetype)) return false;
    const def = ARCHETYPES.get(archetype) as { meshOnly?: boolean } | undefined;
    if (archetype !== 'humanoid' && archetype !== HERO && !def) return false;
    if (!this.all) return false;
    const e: Entry = {
      archetype,
      meshOnly: archetype === HERO || !!def?.meshOnly,
      state: 'queued',
      seenFrame: -SEEN_FRAMES * 2,
      heldAt: 0,
      askedAt: performance.now(),
      passes: [],
      programs: [],
    };
    this.entries.set(archetype, e);
    this.pending.push(e);
    this.next();
    return true;
  }

  private next(): void {
    let busy = this.loading;
    if (this.host.sparing) for (const e of this.pending) if (e.state === 'linking') busy++;
    for (const e of this.pending) {
      if (busy >= AT_ONCE) return;
      if (e.state !== 'queued') continue;
      e.state = 'loading';
      this.loading++;
      busy++;
      this.load(e)
        .catch((err: unknown) => {
          console.warn(`${e.archetype} is drawn the old way: its meshes did not load.`, err);
          e.state = 'failed';
        })
        .finally(() => {
          this.loading--;
          this.next();
        });
    }
  }

  private chunk(): Promise<Load> {
    return (this.code ??= import('./baked/figure-load'));
  }

  private async load(e: Entry): Promise<void> {
    const load = await this.chunk();
    const files = load.filesOf(e.archetype, (name) => name in this.files);
    if (!files) {
      e.state = 'none';
      return;
    }
    const bytes = await Promise.all(files.map((f) => this.files[f]!()));
    const gl = this.host.gl as WebGL2RenderingContext;
    if (gl.isContextLost()) throw new Error('the context is lost');
    e.passes = await load.makePasses(gl, e.archetype, files, bytes, this.gear, this.host.heavyFirstDraws);
    this.set ??= new load.MeshFigureSet(gl);
    for (const pass of e.passes)
      for (const p of [pass.warm()].flat()) {
        this.join(p);
        e.programs.push(p);
      }
    e.state = 'linking';
  }

  /** A program the game can do without, in the warm-up list. */
  private join(p: Program): void {
    p.optional = true;
    if (!this.host.warmExtra.includes(p)) this.host.warmExtra.push(p);
  }

  private linking(e: Entry): void {
    let all = true;
    for (const p of e.programs) {
      if (p.failed) {
        console.warn(`${e.archetype} is drawn the old way: a program of its meshes failed.`);
        e.state = 'failed';
        return;
      }
      if (!p.poll()) all = false;
    }
    if (all) e.state = 'late';
  }

  /** Whether the archetype's programs were drawn once; `now`, or where it is cheap, draws them. */
  private warmed(e: Entry, now: boolean): boolean {
    const draw = now || !this.host.heavyFirstDraws;
    let all = true;
    for (const p of e.programs)
      if (!p.drawn && !(draw && this.host.framesDrawn > 0 && this.host.warmProgram(p))) all = false;
    return all;
  }

  private turnOn(e: Entry): void {
    const set = this.set!;
    for (const p of e.passes) set.addPass(p);
    e.state = 'on';
    if (!this.overridden) this.frame.meshFigures = set;
    this.cells.dropArchetype(e.archetype === HERO ? 'humanoid' : e.archetype);
  }
}
