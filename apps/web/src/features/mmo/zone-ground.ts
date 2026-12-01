// The ground a zone draws (docs/decisions.md, 2026-11-30): the overworld, or a dungeon's own from the welcome's seed
// and theme (`ZoneStats.terrain`), made by the wasm generator the server and the prediction run. A dungeon also tells
// where its way out is (the entrance room, `zones.rs` `trigger_at`), for the map and the minimap.
import { createZoneChunkOut, loadSimWasm, type ZoneChunkGenerator } from '@repo/engine';
import { dungeonGen, type PencilView } from '@repo/renderer-three/pencil';

/** `ZoneStats.terrain` of a cave (`1 + DungeonTheme::Cave`); `1` is a crypt, `0` the overworld. */
const TERRAIN_CAVE = 2;

export class ZoneGround {
  private kind = 0;
  private seed = 0;
  /** Bumped by each change, so a late wasm load for an older zone does nothing. */
  private ask = 0;
  private chunks: ZoneChunkGenerator | null = null;
  /** A dungeon's ground was asked for and its generator is not loaded yet: the overworld's is still drawn. */
  loading = false;

  /** `onExit`: a dungeon's way out once its ground is made, `null` on the overworld. */
  constructor(
    private readonly view: PencilView,
    private readonly onExit: (at: { x: number; z: number } | null) => void,
  ) {}

  /** The zone stats' `terrain` and `terrainSeed`, at each net report: nothing when unchanged. */
  set(kind: number, seed: number): void {
    if (kind === this.kind && seed === this.seed) return;
    this.kind = kind;
    this.seed = seed;
    const ask = ++this.ask;
    this.loading = kind !== 0;
    if (kind === 0) {
      this.view.setGround(0, 0, null);
      this.onExit(null);
      this.free();
      return;
    }
    const cave = kind === TERRAIN_CAVE;
    loadSimWasm()
      .then((m) => {
        if (ask !== this.ask) return;
        this.loading = false;
        const chunks = m.createDungeonChunks(seed, cave ? 'cave' : 'crypt');
        const out = createZoneChunkOut();
        this.view.setGround(kind, seed, () => dungeonGen(seed, cave, out, (cx, cz, o) => chunks.zoneChunk(cx, cz, o)));
        this.onExit(chunks.exit());
        this.free();
        this.chunks = chunks;
      })
      .catch(() => {
        // The sim wasm failed to load: the zone itself reports that; the overworld stays drawn.
        if (ask === this.ask) this.loading = false;
      });
  }

  /** Back to the overworld (the title screen draws it). */
  dispose(): void {
    this.ask++;
    this.loading = false;
    this.view.setGround(0, 0, null);
    this.onExit(null);
    this.free();
  }

  private free(): void {
    this.chunks?.free();
    this.chunks = null;
  }
}
