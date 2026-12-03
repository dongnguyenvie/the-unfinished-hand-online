// Several mesh figure passes as one (issue 338, P3 drawing): PencilView has one `meshFigures` slot, the humanoid's pass
// (figure-pass.ts) and the creature passes (creature-pass.ts) go in it together. `covers` asks the passes of the figure's
// archetype and remembers the one that said yes; PencilView then calls `add()` and reads `data`, which are that pass'.
//
// Every pass draws through the outline (outline.ts): a figure is staged in the sprite cache as a raymarched figure is,
// and drawn into its cell or live as the cache decides (`stage`, `liveLast`); `prepare` draws them before the entity
// pass binds its target and `draw` puts the live ones on it.
import type { Program } from '../vendor/gfx/gl.js';
import { INSTANCE_FLOATS } from '../vendor/gfx/passes/entities.js';
import type { MeshFigures } from './figure-pass';
import { MeshDirect } from './direct';
import { MeshOutline, type OutlinedPass, type OutlineFrame } from './outline';

type ApplyFrame = (program: Program) => void;
export type AnyPass = MeshFigures & OutlinedPass & { warm(): Program | Program[]; ready(): boolean };

/** The sprite cache, as the set reads it (sprite-cache.ts). */
interface Cells {
  readonly box: Float64Array;
  readonly cen: Float64Array;
  readonly tile: Float64Array;
  readonly atlasFbo: WebGLFramebuffer | null;
  readonly atlasW: number;
  readonly atlasH: number;
}

export class MeshFigureSet implements MeshFigures {
  private current: AnyPass;
  /** The index of `current` in `passes`. */
  private chosen = 0;
  /** The creature passes by archetype (a drop has a pass a kind); the others are asked every time. */
  private readonly byArchetype = new Map<string, number[]>();
  private readonly others: number[] = [];
  private readonly outline: MeshOutline;
  private readonly direct: MeshDirect;
  /** This frame's figures are drawn straight, lines as hulls (direct.ts), rather than through the outline. */
  private straight = false;
  private width = 0;
  private height = 0;
  private lastFig = 0;
  private covered = 0;

  /** The passes, in the order `stage` numbers them; the outline holds this same array. */
  readonly passes: AnyPass[] = [];

  constructor(gl: WebGL2RenderingContext, passes: readonly AnyPass[] = []) {
    this.outline = new MeshOutline(gl, this.passes);
    this.direct = new MeshDirect(gl, this.passes);
    for (const p of passes) this.addPass(p);
    this.current = passes[0] as AnyPass;
  }

  /** One more pass, drawn from the next frame (the production switch adds an archetype's as it comes: mesh-figures.ts). */
  addPass(p: AnyPass): void {
    if (this.passes.includes(p)) return;
    // The outline keeps a pass index a figure in an Int8Array, the sprite cache pass + 1 in a Uint8Array.
    if (this.passes.length >= 127) throw new Error('too many mesh figure passes');
    const i = this.passes.push(p) - 1;
    const archetype = (p as unknown as { rig?: { archetype: string } }).rig?.archetype;
    if (!archetype) this.others.push(i);
    else this.byArchetype.set(archetype, [...(this.byArchetype.get(archetype) ?? []), i]);
  }

  /** Whether a pass of this set draws `archetype`'s figures (any of them: a drop's kinds have a pass each). */
  has(archetype: string): boolean {
    return this.byArchetype.has(archetype);
  }

  /** The outline's programs, with `warmInto` set (the production switch's warm-up). */
  outlineWarm(): Program[] {
    return this.outline.warm();
  }

  /** Binds the target a pass's program draws into, for its first draw ahead of time (renderer.js warmProgram). */
  bindScratch(): void {
    this.outline.bindScratch();
  }

  get data(): Float32Array {
    return this.current.data;
  }

  get stride(): number {
    return this.current.stride;
  }

  /**
   * The figures drawn as meshes this frame: every one `covers` took, as one composited from its cell draws no mesh
   * (the passes' own counts are the figures drawn into the scratch target this frame).
   */
  get count(): number {
    return this.covered;
  }

  /** The last frame's outline: rounds, figures, live ones, scratch target size (debug kit). */
  get outlineStats(): MeshOutline['stats'] {
    return this.outline.stats;
  }

  /** Every pass's program and the outline's, for the warm-up. */
  warm(): Program[] {
    return [...this.passes.flatMap((p) => p.warm()), ...this.outline.warm()];
  }

  covers(archetype: string, extra: number, spare: number, rank: number): boolean {
    const own = this.byArchetype.get(archetype);
    if (own) for (let i = 0; i < own.length; i++) if (this.pick(own[i]!, archetype, extra, spare, rank)) return true;
    for (let i = 0; i < this.others.length; i++)
      if (this.pick(this.others[i]!, archetype, extra, spare, rank)) return true;
    return false;
  }

  private pick(i: number, archetype: string, extra: number, spare: number, rank: number): boolean {
    const p = this.passes[i] as AnyPass;
    if (!p.covers(archetype, extra, spare, rank)) return false;
    this.current = p;
    this.chosen = i;
    this.covered++;
    return true;
  }

  /** The pass `covers` last said yes to, as `stage` takes it. */
  get pass(): number {
    return this.chosen;
  }

  begin(): void {
    this.covered = 0;
    for (const p of this.passes) p.begin();
    this.straight = !!(((globalThis as { __outlineCut?: number }).__outlineCut ?? 0) & 32);
    if (this.straight) this.direct.begin();
    else this.outline.begin();
  }

  add(owner: { meshLevel: number }): number {
    const o = this.current.add(owner);
    this.lastFig = o / this.current.stride;
    return o;
  }

  /** The figure just added (`add`) is drawn live through the outline. */
  liveLast(): void {
    if (this.straight) this.direct.addLive(this.chosen, this.lastFig);
    else this.outline.addLive(this.chosen, this.lastFig);
  }

  /**
   * Staged figure `i` of the sprite cache (floats `from` at `at`), of pass `pass`, is drawn live (`cells` null) or
   * into its cell.
   */
  stage(pass: number, owner: { meshLevel: number }, from: Float32Array, at: number, cells: Cells | null, i: number) {
    const p = this.passes[pass] as AnyPass;
    const o = p.add(owner);
    const d = p.data;
    for (let k = 0; k < INSTANCE_FLOATS; k++) d[o + k] = from[at + k]!;
    const fig = o / p.stride;
    if (this.straight) {
      if (cells) this.direct.addCell(pass, fig, cells, i);
      else this.direct.addLive(pass, fig);
    } else if (cells) this.outline.addCell(pass, fig, cells, i);
    else this.outline.addLive(pass, fig);
  }

  /** Whether every pass and the outline have linked. */
  ready(): boolean {
    let all = true;
    for (const p of this.passes) all = p.ready() && all;
    return this.outline.ready() && all;
  }

  /**
   * Called by the entity pass after the sprite cache refreshed its cells and before it binds its target: the outlined
   * figures, into their cells and the scratch target.
   */
  prepare(
    gl: WebGL2RenderingContext,
    frame: OutlineFrame,
    applyFrame: ApplyFrame,
    target: { width: number; height: number },
    sprites: Cells | null,
  ): void {
    this.width = target.width;
    this.height = target.height;
    if (this.straight) this.direct.prepare(gl, frame, applyFrame, target.width, target.height, sprites);
    else this.outline.prepare(gl, frame, applyFrame, target.width, target.height, sprites);
  }

  /** Called by the entity pass with its target bound, depth test and blending on: the live figures. */
  draw(): void {
    if (this.straight) this.direct.draw();
    else this.outline.draw(this.width, this.height);
  }
}
