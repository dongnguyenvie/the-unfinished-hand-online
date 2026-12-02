// Several mesh figure passes as one (issue 338, P3 drawing): PencilView has one `meshFigures` slot, the humanoid's pass
// (figure-pass.ts) and the creature passes (creature-pass.ts) go in it together. `covers` asks the passes of the figure's
// archetype and remembers the one that said yes; PencilView then calls `add()` and reads `data`, which are that pass'.
import type { Program } from '../vendor/gfx/gl.js';
import type { MeshFigures } from './figure-pass';

type Draw = MeshFigures['draw'];

export class MeshFigureSet implements MeshFigures {
  private current: MeshFigures;
  /** The creature passes by archetype (a drop has a pass a kind); the others are asked every time. */
  private readonly byArchetype = new Map<string, MeshFigures[]>();
  private readonly others: MeshFigures[] = [];

  constructor(readonly passes: readonly (MeshFigures & { warm(): Program })[]) {
    this.current = passes[0] as MeshFigures;
    for (const p of passes) {
      const archetype = (p as unknown as { rig?: { archetype: string } }).rig?.archetype;
      if (!archetype) this.others.push(p);
      else this.byArchetype.set(archetype, [...(this.byArchetype.get(archetype) ?? []), p]);
    }
  }

  get data(): Float32Array {
    return this.current.data;
  }

  get count(): number {
    let n = 0;
    for (const p of this.passes) n += p.count;
    return n;
  }

  /** Every pass's program, for the warm-up. */
  warm(): Program[] {
    return this.passes.map((p) => p.warm());
  }

  covers(archetype: string, extra: number, spare: number, rank: number): boolean {
    const own = this.byArchetype.get(archetype);
    if (own)
      for (let i = 0; i < own.length; i++)
        if (own[i]!.covers(archetype, extra, spare, rank)) {
          this.current = own[i]!;
          return true;
        }
    for (let i = 0; i < this.others.length; i++)
      if (this.others[i]!.covers(archetype, extra, spare, rank)) {
        this.current = this.others[i]!;
        return true;
      }
    return false;
  }

  begin(): void {
    for (const p of this.passes) p.begin();
  }

  add(owner: { meshLevel: number }): number {
    return this.current.add(owner);
  }

  /** Whether every pass has linked. */
  ready(): boolean {
    let all = true;
    for (const p of this.passes) all = (p as unknown as { ready(): boolean }).ready() && all;
    return all;
  }

  draw(...args: Parameters<Draw>): void {
    for (const p of this.passes) p.draw(...args);
  }
}
