// GPU time per render pass, for the debug kit's `__debug.gfx()` and docs/performance.md. Off by default: when it is
// off the renderer keeps its one whole-frame query for adapt(). Two modes:
//   'query'   EXT_disjoint_timer_query_webgl2, one TIME_ELAPSED query per pass (WebGL allows one at a time, so the
//             whole-frame query is replaced). The queries are made once and reused from a ring of frames.
//   'fence'   a fence before and after each pass, timed with performance.now(): the pass's wall time on an idle GPU,
//             less the cost of an empty fence (measured each frame). The fence is a one-pixel readPixels of the
//             target the pass drew into, because Chrome's gl.finish() does not wait for the GPU. It stalls the pipeline (the frame rate
//             drops), but it is right where the queries are not: on ANGLE's Metal back end (Chrome on a Mac) a
//             TIME_ELAPSED query spans whole command buffers, and the sum of the passes came out at four or five
//             frames' time (docs/performance.md).
// adapt() reads the sum of the passes while it is on. A frame allocates nothing.

/** Pass order in Renderer.render: gear is the worn-gear meshes (gear/pass.ts), drawn at the end of the entity pass. */
export const PASSES = ['world', 'ink', 'entities', 'gear', 'fx', 'final', 'minimap'];
const P = PASSES.length;
/** Frames in flight: results come back a few frames late. */
const RING = 8;

export class PassTimer {
  constructor(gl) {
    this.gl = gl;
    this.ext = gl.getExtension('EXT_disjoint_timer_query_webgl2');
    this.on = false;
    this.mode = 'query';
    this.t0 = 0;
    this.pixel = new Uint8Array(4);
    this.pixelF = new Float32Array(4);
    /** The last empty fence, ms (subtracted from each pass). */
    this.idle = 0;
    this.queries = null;
    /** Per ring frame and pass: 1 while the query waits for its result. */
    this.pending = new Uint8Array(RING * P);
    this.frameMs = new Float64Array(RING);
    this.frameLeft = new Uint8Array(RING);
    this.ring = 0;
    this.open = -1;
    this.sum = new Float64Array(P);
    this.count = new Uint32Array(P);
    this.frames = 0;
    this.frameSum = 0;
    /** The last whole frame's GPU ms (sum of its passes), or 0 before the first. */
    this.lastFrame = 0;
  }

  get available() {
    return !!this.ext;
  }

  /** `mode` is 'query' or 'fence' (see the top of the file); 'query' without the extension falls back to 'fence'. */
  enable(on, mode = 'query') {
    this.mode = mode === 'fence' || !this.ext ? 'fence' : 'query';
    if (on && this.mode === 'query' && !this.queries) {
      this.queries = [];
      for (let i = 0; i < RING * P; i++) this.queries.push(this.gl.createQuery());
    }
    this.on = !!on;
    this.reset();
    return this.on;
  }

  reset() {
    this.sum.fill(0);
    this.count.fill(0);
    this.frames = 0;
    this.frameSum = 0;
  }

  /** Reads every finished query. Call once at the start of a frame, before any begin(). */
  collect() {
    if (!this.on || this.mode !== 'query') return;
    const gl = this.gl;
    const disjoint = gl.getParameter(this.ext.GPU_DISJOINT_EXT);
    for (let f = 0; f < RING; f++) {
      if (!this.frameLeft[f]) continue;
      for (let i = 0; i < P; i++) {
        const k = f * P + i;
        if (!this.pending[k]) continue;
        const q = this.queries[k];
        if (!gl.getQueryParameter(q, gl.QUERY_RESULT_AVAILABLE)) continue;
        const ms = gl.getQueryParameter(q, gl.QUERY_RESULT) / 1e6;
        this.pending[k] = 0;
        this.frameLeft[f]--;
        if (!disjoint) {
          this.sum[i] += ms;
          this.count[i]++;
          this.frameMs[f] += ms;
        }
      }
      if (!this.frameLeft[f]) {
        this.lastFrame = this.frameMs[f];
        this.frameSum += this.frameMs[f];
        this.frames++;
      }
    }
  }

  /** Starts the query of pass `i` in this frame; skipped while that query still waits for a result. */
  begin(i) {
    if (!this.on) return;
    if (this.mode === 'fence') {
      if (i === 0) {
        this.fence();
        const a = performance.now();
        this.fence();
        this.idle = performance.now() - a;
      } else this.fence();
      this.open = i;
      this.t0 = performance.now();
      return;
    }
    const k = this.ring * P + i;
    if (this.pending[k]) return;
    if (this.frameLeft[this.ring] === 0) this.frameMs[this.ring] = 0;
    this.gl.beginQuery(this.ext.TIME_ELAPSED_EXT, this.queries[k]);
    this.open = k;
  }

  end() {
    if (this.open < 0) return;
    if (this.mode === 'fence') {
      this.fence();
      const ms = Math.max(0, performance.now() - this.t0 - this.idle);
      this.sum[this.open] += ms;
      this.count[this.open]++;
      this.frameMs[this.ring] += ms;
      this.open = -1;
      return;
    }
    this.gl.endQuery(this.ext.TIME_ELAPSED_EXT);
    this.pending[this.open] = 1;
    this.frameLeft[this.ring]++;
    this.open = -1;
  }

  /**
   * Waits for the GPU: a readPixels of the bound target has to wait for the draws into it. (ANGLE Metal flushes only
   * what the read needs, so the read is of the target the pass drew into, not of the canvas.)
   */
  fence() {
    const gl = this.gl;
    if (gl.getParameter(gl.READ_FRAMEBUFFER_BINDING)) gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.FLOAT, this.pixelF);
    else gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, this.pixel);
  }

  /** Moves to the next ring frame. */
  frameEnd() {
    if (!this.on) return;
    if (this.mode === 'fence') {
      this.lastFrame = this.frameMs[this.ring];
      this.frameSum += this.lastFrame;
      this.frames++;
      this.frameMs[this.ring] = 0;
      return;
    }
    this.ring = (this.ring + 1) % RING;
  }

  /** Mean ms per pass over the frames that ran it since reset(), by pass name; `total` is the mean whole frame. */
  /** @returns {Record<string, number>} */
  read() {
    /** @type {Record<string, number>} */
    const out = {};
    for (let i = 0; i < P; i++) out[PASSES[i]] = this.count[i] ? this.sum[i] / this.count[i] : 0;
    out.total = this.frames ? this.frameSum / this.frames : 0;
    out.frames = this.frames;
    return out;
  }
}
