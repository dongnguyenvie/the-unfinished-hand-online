// Vendored from procedural-rpg src/gfx/gl.js (MIT, Copyright (c) 2026 kevintngo, THIRD_PARTY_NOTICES.md).
import { assemble } from './shaderlib.js';

export function createContext(canvas) {
  const gl = canvas.getContext('webgl2', {
    antialias: false, alpha: false, depth: false, stencil: false,
    powerPreference: 'high-performance', preserveDrawingBuffer: false,
  });
  if (!gl) throw new Error('This game needs WebGL2, which this browser does not provide.');
  const caps = {
    floatTargets: !!gl.getExtension('EXT_color_buffer_float'),
    halfFloatTargets: !!gl.getExtension('EXT_color_buffer_half_float'),
    floatLinear: !!gl.getExtension('OES_texture_float_linear'),
  };
  if (!caps.floatTargets && !caps.halfFloatTargets) throw new Error('This GPU cannot render to float textures.');
  gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
  gl.caps = caps;
  // brushwild-online: programs link in the background where the browser can (Program.poll below, issue 119).
  gl.parallel = gl.getExtension('KHR_parallel_shader_compile');
  // brushwild-online: a `flat` varying takes a triangle's first vertex, not its last, where the browser can. Metal only
  // knows the first: for the last, ANGLE rewrites the indices of every draw with a `flat` varying in a compute pass, the
  // likely cause of figures without bodies on iPhones (docs/decisions.md "Flat varyings take the first vertex").
  const provoking = gl.getExtension('WEBGL_provoking_vertex');
  if (provoking) provoking.provokingVertexWEBGL(provoking.FIRST_VERTEX_CONVENTION_WEBGL);
  gl.firstVertex = !!provoking;
  return { gl, caps };
}

/**
 * brushwild-online: a triangle list's indices for the context's convention: each triangle turned from (a, b, c) to
 * (c, a, b) where a `flat` varying takes the first vertex, so that it still takes c's value. The winding is the same.
 * @template {Uint16Array | Uint32Array} T
 * @param {T} indices
 * @returns {T} a turned copy, or `indices` itself where the last vertex counts
 */
export function flatIndices(gl, indices) {
  if (!gl.firstVertex) return indices;
  const out = indices.slice();
  for (let i = 0; i + 2 < out.length; i += 3) {
    out[i] = indices[i + 2]; out[i + 1] = indices[i]; out[i + 2] = indices[i + 1];
  }
  return out;
}

// brushwild-online: a shader's compile error, read once its program is done (Program.finish), or null.
function compileError(gl, sh, source, label) {
  if (gl.getShaderParameter(sh, gl.COMPILE_STATUS)) return null;
  const log = gl.getShaderInfoLog(sh) || '';
  const lines = source.split('\n');
  const around = [...log.matchAll(/ERROR: \d+:(\d+)/g)].slice(0, 4).map((m) => {
    const n = +m[1];
    return lines.slice(Math.max(0, n - 3), n + 1).map((l, i) => `${Math.max(1, n - 2) + i}: ${l}`).join('\n');
  }).join('\n---\n');
  return new Error(`Shader "${label}" failed to compile:\n${log}\n${around}`);
}

function shader(gl, type, source) {
  const sh = gl.createShader(type);
  gl.shaderSource(sh, source);
  gl.compileShader(sh);
  return sh;
}

const SETTERS = {
  0x1406: (gl, l, v, n) => (n > 1 || v.length ? gl.uniform1fv(l, v) : gl.uniform1f(l, v)),
  0x8b50: (gl, l, v) => gl.uniform2fv(l, v),
  0x8b51: (gl, l, v) => gl.uniform3fv(l, v),
  0x8b52: (gl, l, v) => gl.uniform4fv(l, v),
  0x8b55: (gl, l, v) => gl.uniform4iv(l, v),
  0x1404: (gl, l, v, n) => (n > 1 || v.length ? gl.uniform1iv(l, v) : gl.uniform1i(l, v)),
  0x8b5c: (gl, l, v) => gl.uniformMatrix4fv(l, false, v),
  0x8b5b: (gl, l, v) => gl.uniformMatrix3fv(l, false, v),
};

// brushwild-online: a program compiles and links without the page waiting for it (issue 119). The reference read
// COMPILE_STATUS and LINK_STATUS at once, which blocks until the driver is done: on ANGLE D3D11 (Chrome and Edge on
// Windows) FXC took over a minute on the world shader, the page froze, and the GPU watchdog killed the GPU process.
// poll() asks KHR_parallel_shader_compile's COMPLETION_STATUS, which does not wait, and reads the program (its status
// and uniforms) once it is done; without the extension it waits, as the reference did. use() waits if it must. Every
// program made on a context is listed in gl.programList (Renderer.ready).
export class Program {
  constructor(gl, name, vs, fs, defines) {
    this.gl = gl;
    this.name = name;
    const p = (this.handle = gl.createProgram());
    // brushwild-online: the context's pencil strokes (../../strokes.js): one set of them is ever compiled on a page.
    if (gl.formStrokes) defines = { FORM_STROKES: 1, ...defines };
    this.vsSource = assemble(vs, defines);
    this.fsSource = assemble(fs, defines);
    this.vs = shader(gl, gl.VERTEX_SHADER, this.vsSource);
    this.fs = shader(gl, gl.FRAGMENT_SHADER, this.fsSource);
    gl.attachShader(p, this.vs); gl.attachShader(p, this.fs);
    gl.linkProgram(p);
    this.linked = false;
    /** brushwild-online: true once used for a draw (or a warm-up draw: Renderer.warmProgram). */
    this.drawn = false;
    /** brushwild-online: true for a program that has another form to fall back on (Renderer.worldReady asks for it). */
    this.optional = false;
    /**
     * brushwild-online: binds the target the program draws into, for its first draw ahead of time when that is not the
     * entity target (Renderer.warmProgram: the mesh figures' outline, whose targets have other formats). Null: that one.
     * @type {(() => void) | null}
     */
    this.warmInto = null;
    /** The compile or link error, once known (then the program is never drawn). */
    this.failed = null;
    this.uniforms = {};
    this.unit = 0;
    (gl.programList ??= []).push(this);
  }
  /**
   * True once the program is linked. Never waits where the browser has KHR_parallel_shader_compile. A compile or link
   * error is logged once and kept in `failed` (false then).
   */
  poll() {
    if (this.linked) return true;
    if (this.failed || this.gl.isContextLost()) return false;
    const ext = this.gl.parallel;
    if (ext && !this.gl.getProgramParameter(this.handle, ext.COMPLETION_STATUS_KHR)) return false;
    try {
      this.finish();
    } catch (e) {
      console.error(e.message);
    }
    return this.linked;
  }
  /** Waits for the link and reads the program; throws its compile or link error. Nothing on a lost context. */
  finish() {
    if (this.linked) return;
    if (this.failed) throw this.failed;
    const gl = this.gl, p = this.handle;
    if (gl.isContextLost()) return;
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) {
      // brushwild-online: a context lost meanwhile says the same, and is not the program's fault.
      if (gl.isContextLost()) return;
      this.failed = compileError(gl, this.vs, this.vsSource, this.name + ' (vertex)') ||
        compileError(gl, this.fs, this.fsSource, this.name + ' (fragment)') ||
        new Error(`Program "${this.name}" failed to link: ${gl.getProgramInfoLog(p)}`);
      throw this.failed;
    }
    // brushwild-online: detached too, or the driver keeps them (the source, its translation) as long as the program.
    gl.detachShader(p, this.vs); gl.detachShader(p, this.fs);
    gl.deleteShader(this.vs); gl.deleteShader(this.fs);
    this.vs = this.fs = this.vsSource = this.fsSource = null;
    const count = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS);
    for (let i = 0; i < count; i++) {
      const info = gl.getActiveUniform(p, i);
      const key = info.name.replace(/\[0\]$/, '');
      this.uniforms[key] = { loc: gl.getUniformLocation(p, info.name), type: info.type, size: info.size };
    }
    this.linked = true;
  }
  use() {
    if (!this.linked) this.finish();
    // brushwild-online: a program's first draw (ANGLE D3D11 builds its pixel shader again then, issue 168): the debug
    // kit's hitch log names it (`gl.onFirstDraw`, set only there), and the performance report counts it.
    if (!this.drawn) {
      this.drawn = true;
      this.gl.firstDraws = (this.gl.firstDraws || 0) + 1;
      this.gl.onFirstDraw?.(this.name);
    }
    this.gl.useProgram(this.handle);
    this.unit = 0;
    return this;
  }
  set(name, value) {
    const u = this.uniforms[name];
    if (u) SETTERS[u.type](this.gl, u.loc, value, u.size);
    return this;
  }
  tex(name, texture, target = this.gl.TEXTURE_2D) {
    const u = this.uniforms[name];
    if (!u) return this;
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE0 + this.unit);
    gl.bindTexture(target, texture);
    gl.uniform1i(u.loc, this.unit++);
    return this;
  }
}

export function createTexture(gl, { width, height, internal, format, type, filter = gl.NEAREST, wrap = gl.CLAMP_TO_EDGE, data = null }) {
  const tex = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.texImage2D(gl.TEXTURE_2D, 0, internal, width, height, 0, format, type, data);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, wrap);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, wrap);
  return tex;
}

/** brushwild-online: what is wrong with the bound framebuffer or the memory its textures asked for, or null. */
export function targetError(gl) {
  const status = gl.checkFramebufferStatus(gl.FRAMEBUFFER);
  if (status !== gl.FRAMEBUFFER_COMPLETE) return 'incomplete: 0x' + status.toString(16);
  return gl.getError() === gl.OUT_OF_MEMORY ? 'out of memory' : null;
}

export class Target {
  constructor(gl, attachments, depth = false) {
    this.gl = gl;
    this.spec = attachments;
    this.useDepth = depth;
    this.width = 0; this.height = 0;
    this.textures = [];
    this.fbo = null;
  }
  resize(width, height) {
    const gl = this.gl;
    width = Math.max(1, width | 0); height = Math.max(1, height | 0);
    if (width === this.width && height === this.height) return false;
    this.dispose();
    this.width = width; this.height = height;
    this.fbo = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
    this.textures = this.spec.map((a, i) => {
      const precise = a.precise && gl.caps && gl.caps.floatTargets;
      // brushwild-online: `byte` is an RGBA8 attachment (the held frame's paper, renderer.js), `rg` has two channels
      // (low-pencil.js).
      const tex = createTexture(gl, {
        width, height, internal: a.byte ? gl.RGBA8 : a.rg ? (precise ? gl.RG32F : gl.RG16F) : precise ? gl.RGBA32F : gl.RGBA16F,
        format: a.rg ? gl.RG : gl.RGBA,
        type: a.byte ? gl.UNSIGNED_BYTE : precise ? gl.FLOAT : gl.HALF_FLOAT,
        filter: a.filter === 'nearest' || precise ? gl.NEAREST : gl.LINEAR,
      });
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_2D, tex, 0);
      return tex;
    });
    if (this.useDepth) {
      this.depth = gl.createRenderbuffer();
      gl.bindRenderbuffer(gl.RENDERBUFFER, this.depth);
      gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, width, height);
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, this.depth);
    }
    const error = targetError(gl);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    if (error) {
      // brushwild-online: the next resize tries again, at the same size too (Renderer.noTargets).
      this.dispose();
      this.width = this.height = 0;
      throw new Error('Render target ' + error);
    }
    return true;
  }
  /** brushwild-online: other attachments from the next resize on. */
  reset(attachments) {
    this.dispose();
    this.spec = attachments;
    this.width = this.height = 0;
  }
  bind(count = this.textures.length) {
    const gl = this.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
    gl.viewport(0, 0, this.width, this.height);
    // brushwild-online: one draw-buffer list per count, made once (bind runs several times a frame). It lists only the
    // `count` buffers drawn (the rest are NONE, as with the reference's padded list): ANGLE D3D11 builds a program's
    // pixel shader for the list it is drawn with, and the one it builds at link has a single output, which a list
    // padded with NONE never matched. The fx pass (bind(1)) then compiled again on its first draw (issue 119).
    const lists = this.drawLists || (this.drawLists = []);
    let list = lists[count];
    if (!list || this.drawListsFor !== this.textures.length) {
      if (this.drawListsFor !== this.textures.length) lists.length = 0;
      this.drawListsFor = this.textures.length;
      list = lists[count] = this.textures.slice(0, count).map((_, i) => gl.COLOR_ATTACHMENT0 + i);
    }
    gl.drawBuffers(list);
  }
  dispose() {
    const gl = this.gl;
    this.textures.forEach((t) => gl.deleteTexture(t));
    if (this.depth) gl.deleteRenderbuffer(this.depth);
    if (this.fbo) gl.deleteFramebuffer(this.fbo);
    this.textures = []; this.depth = null; this.fbo = null;
  }
}

export function bindScreen(gl, width, height) {
  gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  gl.viewport(0, 0, width, height);
}

export function drawFullscreen(gl) {
  gl.drawArrays(gl.TRIANGLES, 0, 3);
}
