// Several mesh figure passes as one (issue 338, P3 drawing): PencilView has one `meshFigures` slot, the humanoid's pass
// (figure-pass.ts) and the creature passes (creature-pass.ts) go in it together. `covers` asks the passes of the figure's
// archetype and remembers the one that said yes; PencilView then calls `add()` and reads `data`, which are that pass'.
//
// Every pass draws its figures with their lines (direct.ts): a figure is staged in the sprite cache as a raymarched
// figure is, and drawn into its cell or live as the cache decides (`stage`, `liveLast`); `prepare` draws the cells'
// before the entity pass binds its target and `draw` puts the live ones on it.
import type { Program } from '../vendor/gfx/gl.js';
import { INSTANCE_FLOATS, RANK_FLAG } from '../vendor/gfx/passes/entities.js';
import type { MeshFigures } from './figure-pass';
import { MeshDirect, type FigureFrame, type LinedPass } from './direct';

type ApplyFrame = (program: Program) => void;
export type AnyPass = MeshFigures & LinedPass & { warm(): Program | Program[]; ready(): boolean };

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
  private readonly direct: MeshDirect;
  private lastFig = 0;
  private covered = 0;

  /** The passes, in the order `stage` numbers them; `direct` holds this same array. */
  readonly passes: AnyPass[] = [];

  constructor(gl: WebGL2RenderingContext, passes: readonly AnyPass[] = []) {
    this.direct = new MeshDirect(gl, this.passes);
    for (const p of passes) this.addPass(p);
    this.current = passes[0] as AnyPass;
  }

  /** One more pass, drawn from the next frame (the production switch adds an archetype's as it comes: mesh-figures.ts). */
  addPass(p: AnyPass): void {
    if (this.passes.includes(p)) return;
    // MeshDirect keeps a pass index a figure in an Int8Array, the sprite cache pass + 1 in a Uint8Array.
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

  get data(): Float32Array {
    return this.current.data;
  }

  get stride(): number {
    return this.current.stride;
  }

  /**
   * The figures drawn as meshes this frame: every one `covers` took, as one composited from its cell draws no mesh
   * (the passes' own counts are the figures drawn as meshes this frame).
   */
  get count(): number {
    return this.covered;
  }

  /** The last frame's figures drawn: rounds into the atlas (0 or 1), figures, live ones (debug kit). */
  get lineStats(): MeshDirect['stats'] {
    return this.direct.stats;
  }

  /** Every pass's program, for the warm-up. */
  warm(): Program[] {
    return this.passes.flatMap((p) => p.warm());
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

  /** The modelled style pass `i` draws (hero/pass.ts), 0 for none: the gear pass fits worn pieces to it. */
  styleOf(i: number): number {
    return (this.passes[i] as { gearStyle?: number }).gearStyle ?? 0;
  }

  /** The pass `covers` last said yes to, as `stage` takes it. */
  get pass(): number {
    return this.chosen;
  }

  begin(): void {
    this.covered = 0;
    for (const p of this.passes) p.begin();
    this.direct.begin();
  }

  add(owner: { meshLevel: number }): number {
    const o = this.current.add(owner);
    this.lastFig = o / this.current.stride;
    return o;
  }

  /** The figure just added (`add`) is drawn live. */
  liveLast(): void {
    this.direct.addLive(this.chosen, this.lastFig);
  }

  /**
   * Staged figure `i` of the sprite cache (floats `from` at `at`), of pass `pass`, is drawn live (`cells` null) or
   * into its cell.
   */
  stage(
    pass: number,
    owner: { meshLevel: number; archetype: string },
    from: Float32Array,
    at: number,
    cells: Cells | null,
    i: number,
  ) {
    const p = this.passes[pass] as AnyPass;
    // `add` gives a figure what `covers` last said yes to, and every figure of the frame has been asked about since this
    // one: ask again, or each staged humanoid wears the parts (hat, hair, kit) of the last one asked about.
    p.covers(owner.archetype, from[at + 19]!, from[at + 23]!, Math.floor(from[at + 11]! / RANK_FLAG));
    const o = p.add(owner);
    const d = p.data;
    for (let k = 0; k < INSTANCE_FLOATS; k++) d[o + k] = from[at + k]!;
    const fig = o / p.stride;
    if (cells) this.direct.addCell(pass, fig, cells, i);
    else this.direct.addLive(pass, fig);
  }

  /** Whether every pass has linked. */
  ready(): boolean {
    let all = true;
    for (const p of this.passes) all = p.ready() && all;
    return all;
  }

  /**
   * Called by the entity pass after the sprite cache refreshed its cells and before it binds its target: the figures
   * of the cells it refreshed, into the atlas.
   */
  prepare(
    gl: WebGL2RenderingContext,
    frame: FigureFrame,
    applyFrame: ApplyFrame,
    target: { width: number; height: number },
    sprites: Cells | null,
  ): void {
    this.direct.prepare(gl, frame, applyFrame, target.width, target.height, sprites);
  }

  /** Called by the entity pass with its target bound, depth test and blending on: the live figures. */
  draw(): void {
    this.direct.draw();
  }
}
