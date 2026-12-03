// The world as meshes: one switch for the mesh terrain with its shadow map (terrain-mesh/) and the baked props
// (mesh-props/), issue 338 P4. The two are only ever turned on together: the terrain alone marches the props in a program
// that takes D3D11 seconds to build, the props alone cost more than marching them (docs/performance.md).
//
// `start` (PencilViewOptions.meshWorld) loads the props' file and compiles the programs while the loading screen is up,
// and the raymarched world's programs are not made. The first frame waits for them and draws with them, so their first
// draws (seconds on ANGLE D3D11) are behind that screen, as the raymarched world's were.
//   - The file or a program fails: the raymarched world's program is asked for, the first frame waits for it, and the game
//     draws as without the switch.
//   - The file takes longer than FILE_WAIT_MS: the same, the meshes still loading beside it. Whichever is there first draws
//     the first frame; meshes that come later wait for `warmLate` (a zone's loading screen).
// The code of both passes is a chunk of its own: a page without the switch does not load it.
import type { MeshPropsPass } from './mesh-props/pass';
import type { MeshWorld } from './terrain-mesh/pass';

/**
 * 'off': not asked for; 'loading': the file or the programs are on their way; 'late': there, after the first frame was
 * drawn without them; 'on': the world is drawn as meshes; 'failed': it never will be on this page.
 */
export type MeshWorldState = 'off' | 'loading' | 'late' | 'on' | 'failed';

/** The props' file gets this long before the raymarched world's program is compiled beside it. */
const FILE_WAIT_MS = 8000;

interface Frame {
  meshProps: MeshPropsPass | null;
}
/** What this needs of the vendored renderer (renderer.js). */
interface Host {
  gl: unknown;
  quality: string;
  worldAlt: unknown;
  framesDrawn: number;
  held: { drop(): void };
  raymarch(): void;
  /** True once the mesh world's programs are linked, with the low pencil or without. */
  linkedWorld(meshProps: unknown, low: boolean): boolean;
  low: boolean;
  wantsLow(): boolean;
  /** The programs of the final pass, which have the low pencil's form too. */
  post: { failed(low: boolean): boolean };
  useMeshProps(on: boolean): void;
  worldPass: { program(q: string): unknown; ready(p: unknown): boolean };
  warmWorld(alt: unknown, meshProps: unknown): void;
}

const pause = (ms: number): Promise<void> => new Promise((done) => setTimeout(done, ms));

export class MeshWorldSwitch {
  state: MeshWorldState = 'off';
  private readonly host: Host;
  private readonly frame: Frame;
  private terrain: MeshWorld | null = null;
  private props: MeshPropsPass | null = null;
  private loaded = false;
  /** The raymarched world's program was asked for, so a frame can do without the meshes. */
  private fallback = true;

  constructor(host: unknown, frame: Frame) {
    this.host = host as Host;
    this.frame = frame;
  }

  /** The production switch: from now on the first frame waits for the meshes, or for what stands in for them. */
  start(file: () => Promise<ArrayBuffer>): void {
    this.state = 'loading';
    this.fallback = false;
    // The code and the file come side by side, and the programs compile from the moment their code is here.
    const bytes = file();
    // It may fail before the code that awaits it is here: `load` below reports it.
    bytes.catch(() => undefined);
    this.make()
      .then(() => this.load(() => bytes))
      .catch((e: unknown) => {
        console.warn('The world is raymarched: the meshes did not load.', e);
        this.fail();
      });
    setTimeout(() => {
      if (this.state === 'loading' && !this.loaded) this.useFallback();
    }, FILE_WAIT_MS);
  }

  /**
   * Once a frame: true when the world can be drawn, one way or the other (the meshes linked, or the raymarched world's
   * program asked for, which the renderer then waits for). Allocates nothing.
   */
  settled(): boolean {
    if (this.state !== 'loading') return true;
    if (this.loaded) {
      const linked = this.linked();
      if (this.anyFailed()) this.fail();
      else if (linked) this.arrive();
    }
    return this.state !== 'loading' || this.fallback;
  }

  private arrive(): void {
    if (this.host.framesDrawn > 0) {
      this.state = 'late';
      return;
    }
    this.turnOn();
  }

  private turnOn(): void {
    try {
      this.terrain!.allocate(this.host.quality);
    } catch (e) {
      console.warn('The world is raymarched:', e);
      this.fail();
      return;
    }
    this.state = 'on';
    this.set(true, true);
  }

  /** See PencilView.warmMeshWorld. */
  warmLate(): boolean {
    if (this.state !== 'late') return false;
    this.host.warmWorld(this.terrain, this.props);
    this.turnOn();
    return this.state !== 'late';
  }

  private fail(): void {
    this.state = 'failed';
    this.set(false, false);
    this.useFallback();
  }

  private useFallback(): void {
    if (this.fallback) return;
    this.fallback = true;
    this.host.raymarch();
  }

  /** The two passes, their programs compiling. */
  private async make(): Promise<void> {
    const [{ MeshWorld }, { MeshPropsPass }] = await Promise.all([
      import('./terrain-mesh/pass'),
      import('./mesh-props/pass'),
    ]);
    const gl = this.host.gl as WebGL2RenderingContext;
    this.terrain ??= new MeshWorld(gl);
    this.props ??= new MeshPropsPass(gl);
    this.linked();
  }

  private async load(file: () => Promise<ArrayBuffer>): Promise<void> {
    if (this.loaded) return;
    await this.props!.load(await file());
    this.loaded = true;
  }

  /** True once every program of the mesh world is linked; asks for the ones not made yet. Never waits. */
  private linked(): boolean {
    const h = this.host,
      was = h.worldAlt;
    h.worldAlt = this.terrain;
    const linked = h.linkedWorld(this.props, h.wantsLow());
    h.worldAlt = was;
    return linked;
  }

  private anyFailed(): boolean {
    const q = this.host.quality,
      low = this.host.wantsLow();
    return (
      this.terrain!.failed(low) ||
      this.props!.warm(q, true, low).failed !== null ||
      (low && this.host.post.failed(true))
    );
  }

  private set(terrain: boolean, props: boolean): void {
    this.host.worldAlt = terrain ? this.terrain : null;
    this.frame.meshProps = props ? this.props : null;
    this.host.held.drop();
  }

  /**
   * The debug flags: the terrain and the props on or off (null: as they are), at once, whatever is loaded. Resolves once
   * their programs are linked, so that the next frame is drawn that way.
   */
  async use(terrain: boolean | null, props: boolean | null, file?: () => Promise<ArrayBuffer>): Promise<void> {
    const t = terrain ?? this.host.worldAlt !== null,
      p = props ?? this.frame.meshProps !== null;
    if (t || p) await this.make();
    if (p && !this.loaded) {
      if (!file) throw new Error('no prop file');
      await this.load(file);
    }
    this.fallback = true;
    this.set(t, p);
    this.state = t && p ? 'on' : 'off';
    const q = this.host.quality;
    while (
      t ? !this.host.linkedWorld(p ? this.props : null, p && this.host.wantsLow()) : p && !this.props!.warm(q).poll()
    ) {
      if (this.anyFailed()) throw new Error('a program of the mesh world failed');
      await pause(25);
    }
    if (p && !t) {
      // The props on the raymarched ground: a world program of its own.
      this.host.useMeshProps(true);
      const world = this.host.worldPass.program(q);
      while (!this.host.worldPass.ready(world)) await pause(25);
    }
  }

  /** For the debug kit: null when the terrain is not drawn as meshes. */
  info(): { linked: boolean; patches: number; shadowBuilds: number } | null {
    const m = this.terrain;
    if (!m || this.host.worldAlt !== m) return null;
    const linked = m.ready(this.host.quality, this.frame.meshProps !== null, this.host.low);
    return { linked, patches: m.patches, shadowBuilds: m.shadows.builds };
  }
}
