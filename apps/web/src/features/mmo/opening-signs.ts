// Openings for the player's own hero (mmo.md §15.16): the owner words name the foes whose guard is down for it now,
// which only a build that reads openings is ever sent. Each gets the seam mark of the pencil renderer
// (`putOpeningMark`), placed again every frame, and the resource bar a short sign with their number; a shot loaded by
// running has its own sign there. Nothing here allocates after the constructor.
import { OPENINGS_SEEN, ZONE_OWNER } from '@repo/engine';
import { putOpeningMark, type PencilEntity, type PencilFx, type PencilView } from '@repo/renderer-three/pencil';

import { hud } from '../world/hud-store';

/** Seconds a new mark is drawn larger and settles: a window that just opened catches the eye. */
const POP_S = 0.18;
const POP = 0.6;
/** `since` of a foe no frame has drawn yet. */
const UNSEEN = -1;

/** What draws the held marks before these (the class resource on the hero, resource-fx.ts). */
export interface HeldMarks {
  draw(fx: PencilFx, hero: PencilEntity, time: number): void;
}

export class OpeningSigns {
  /** The wire ids of the open foes, and when each was first drawn; the last owner frame's, to carry that over. */
  private readonly ids = new Int32Array(OPENINGS_SEEN);
  private readonly since = new Float64Array(OPENINGS_SEEN);
  private readonly wasIds = new Int32Array(OPENINGS_SEEN);
  private readonly wasSince = new Float64Array(OPENINGS_SEEN);
  private count = 0;

  constructor(
    private readonly view: PencilView,
    /** The figure in each wire slot. */
    private readonly slots: readonly (PencilEntity | null)[],
    private readonly under: HeldMarks,
  ) {
    this.reset();
  }

  /** A new hero or a new place: nothing is open and nothing loaded until the server says so. */
  reset(): void {
    this.count = 0;
    hud.resOpenings.value = 0;
    hud.resLoaded.value = false;
  }

  /** One owner frame. */
  owner(w: Uint32Array): void {
    const head = w[ZONE_OWNER.OPENINGS] ?? 0;
    const n = Math.min(OPENINGS_SEEN, head & 0xff);
    const was = this.count;
    for (let i = 0; i < was; i++) {
      this.wasIds[i] = this.ids[i] as number;
      this.wasSince[i] = this.since[i] as number;
    }
    for (let i = 0; i < n; i++) {
      const id = w[ZONE_OWNER.OPENINGS + 1 + i] ?? 0;
      let since = UNSEEN;
      for (let j = 0; j < was; j++) if (this.wasIds[j] === id) since = this.wasSince[j] as number;
      this.ids[i] = id;
      this.since[i] = since;
    }
    this.count = n;
    hud.resOpenings.value = n;
    hud.resLoaded.value = ((head >>> 8) & 1) === 1;
  }

  /** One frame, after the view has packed its particles. */
  draw(fx: PencilFx, hero: PencilEntity, time: number): void {
    this.under.draw(fx, hero, time);
    for (let i = 0; i < this.count; i++) {
      const e = this.slots[this.ids[i] as number];
      if (!e || e.dead || e.grow <= 0 || (e.kind !== 'monster' && e.kind !== 'player')) continue;
      let since = this.since[i] as number;
      if (since === UNSEEN) this.since[i] = since = time;
      const pop = 1 + POP * Math.max(0, 1 - (time - since) / POP_S);
      putOpeningMark(fx, this.view.camera.pos as [number, number, number], e, pop);
    }
  }

  /** The wire ids marked now, for the debug kit's probe. */
  marked(): number[] {
    return Array.from(this.ids.subarray(0, this.count));
  }
}
