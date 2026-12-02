// The GPU plumbing the bake pages share (issue 338, P4b): a WebGL2 context with float targets, programs, a voxel grid
// read back from a slice-by-slice draw, and a probe of a program at a list of points. `bake-models.ts` (P0b) keeps its
// own copy of this, written first: this one is the same code with the page's uniforms passed in as callbacks. Not part
// of the game's build.

export const VS = `#version 300 es
void main() {
  int id = int(gl_VertexID);
  vec2 c = vec2(float((id & 1) << 2), float((id & 2) << 1)) - 1.0;
  gl_Position = vec4(c, 0.0, 1.0);
}
`;

export interface Target {
  fb: WebGLFramebuffer;
  tex: WebGLTexture[];
}

export function createBakeGl(assemble: (source: string) => string) {
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = 4;
  const gl = canvas.getContext('webgl2', { antialias: false, depth: false, stencil: false }) as WebGL2RenderingContext;
  const maxSize = gl.getParameter(gl.MAX_TEXTURE_SIZE) as number;
  if (!gl.getExtension('EXT_color_buffer_float')) throw new Error('no float render targets');
  const vao = gl.createVertexArray();

  const program = (fs: string, label: string): WebGLProgram => {
    const p = gl.createProgram()!;
    for (const [type, src] of [
      [gl.VERTEX_SHADER, VS],
      [gl.FRAGMENT_SHADER, assemble(fs)],
    ] as const) {
      const s = gl.createShader(type)!;
      gl.shaderSource(s, src);
      gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(`${label}: ${gl.getShaderInfoLog(s)}`);
      gl.attachShader(p, s);
    }
    gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(`${label}: ${gl.getProgramInfoLog(p)}`);
    return p;
  };
  const loc = (p: WebGLProgram, n: string): WebGLUniformLocation | null => gl.getUniformLocation(p, n);

  const target = (w: number, h: number, count: number): Target => {
    const fb = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
    const tex: WebGLTexture[] = [];
    for (let i = 0; i < count; i++) {
      const t = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, w, h);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_2D, t, 0);
      tex.push(t);
    }
    gl.drawBuffers(tex.map((_, i) => gl.COLOR_ATTACHMENT0 + i));
    if (gl.checkFramebufferStatus(gl.FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE) throw new Error('incomplete target');
    return { fb, tex };
  };
  const release = (t: Target): void => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.deleteFramebuffer(t.fb);
    for (const x of t.tex) gl.deleteTexture(x);
  };

  const toBase64 = (a: Float32Array): string => {
    const bytes = new Uint8Array(a.buffer, a.byteOffset, a.byteLength);
    let s = '';
    for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
    return btoa(s);
  };
  const fromBase64 = (s: string): Float32Array => {
    const bin = atob(s);
    const bytes = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
    return new Float32Array(bytes.buffer);
  };

  /**
   * `program`'s field on a grid of `dim` voxels from `min` by `step`, one draw per z slice into a tile of one RGBA32F
   * texture (four x voxels a texel), read back once. The program reads uMin, uStep, uDim, uSlice and uTile; `set` gives
   * it the rest. Returns the voxels x-fastest (base64) and the GPU time.
   */
  const voxelize = (
    p: WebGLProgram,
    set: () => void,
    min: number[],
    step: number,
    dim: number[],
  ): { gpuMs: number; unpackMs: number; data: string } => {
    const [nx, ny, nz] = dim as [number, number, number];
    const tw = Math.ceil(nx / 4);
    const across = Math.max(1, Math.floor(maxSize / tw));
    const rows = Math.ceil(nz / across);
    const w = tw * Math.min(across, nz);
    const h = ny * rows;
    if (h > maxSize) throw new Error(`grid too large: ${nx}x${ny}x${nz}`);
    const start = performance.now();
    const t = target(w, h, 1);
    gl.useProgram(p);
    gl.bindVertexArray(vao);
    set();
    gl.uniform3f(loc(p, 'uMin'), min[0]!, min[1]!, min[2]!);
    gl.uniform1f(loc(p, 'uStep'), step);
    gl.uniform3i(loc(p, 'uDim'), nx, ny, nz);
    const uSlice = loc(p, 'uSlice');
    const uTile = loc(p, 'uTile');
    for (let z = 0; z < nz; z++) {
      const x0 = (z % across) * tw;
      const y0 = Math.floor(z / across) * ny;
      gl.viewport(x0, y0, tw, ny);
      gl.uniform1i(uSlice, z);
      gl.uniform2i(uTile, x0, y0);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    }
    const raw = new Float32Array(w * h * 4);
    gl.readPixels(0, 0, w, h, gl.RGBA, gl.FLOAT, raw);
    const gpuMs = performance.now() - start;
    release(t);
    const out = new Float32Array(nx * ny * nz);
    for (let z = 0; z < nz; z++) {
      const x0 = (z % across) * tw * 4;
      const y0 = Math.floor(z / across) * ny;
      for (let y = 0; y < ny; y++) {
        const row = (y0 + y) * w * 4 + x0;
        out.set(raw.subarray(row, row + nx), (z * ny + y) * nx);
      }
    }
    return { gpuMs, unpackMs: performance.now() - start - gpuMs, data: toBase64(out) };
  };

  /** `program` at `points` (base64 Float32, xyz each; uPoints is a texel a point): two RGBA32F outputs, 8 floats a point. */
  const probe = (p: WebGLProgram, set: () => void, points: string): { gpuMs: number; data: string } => {
    const xyz = fromBase64(points);
    const n = xyz.length / 3;
    const w = Math.min(n, 1024);
    const h = Math.ceil(n / w);
    const start = performance.now();
    const input = new Float32Array(w * h * 4);
    for (let i = 0; i < n; i++) input.set(xyz.subarray(i * 3, i * 3 + 3), i * 4);
    const src = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, src);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, w, h);
    // Float textures do not filter: with the default (linear) filters the texture is incomplete and reads 0.
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, w, h, gl.RGBA, gl.FLOAT, input);
    const t = target(w, h, 2);
    gl.useProgram(p);
    gl.bindVertexArray(vao);
    set();
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, src);
    gl.uniform1i(loc(p, 'uPoints'), 0);
    gl.viewport(0, 0, w, h);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    const a = new Float32Array(w * h * 4);
    const b = new Float32Array(w * h * 4);
    gl.readBuffer(gl.COLOR_ATTACHMENT0);
    gl.readPixels(0, 0, w, h, gl.RGBA, gl.FLOAT, a);
    gl.readBuffer(gl.COLOR_ATTACHMENT1);
    gl.readPixels(0, 0, w, h, gl.RGBA, gl.FLOAT, b);
    gl.readBuffer(gl.COLOR_ATTACHMENT0);
    const gpuMs = performance.now() - start;
    release(t);
    gl.deleteTexture(src);
    const out = new Float32Array(n * 8);
    for (let i = 0; i < n; i++) {
      out.set(a.subarray(i * 4, i * 4 + 4), i * 8);
      out.set(b.subarray(i * 4, i * 4 + 4), i * 8 + 4);
    }
    return { gpuMs, data: toBase64(out) };
  };

  const dbg = gl.getExtension('WEBGL_debug_renderer_info');
  const renderer = (dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER)) as string;
  return { gl, maxSize, program, loc, voxelize, probe, renderer };
}
