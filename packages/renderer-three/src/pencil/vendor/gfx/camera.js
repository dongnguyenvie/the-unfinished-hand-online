// Vendored from procedural-rpg src/gfx/camera.js (MIT, Copyright (c) 2026 kevintngo, THIRD_PARTY_NOTICES.md).
import { clamp, damp, dampAngle, m4, smoothstep, v3 } from '../core/math.js';
import { RENDER } from '../config.js';

const LOOK_AHEAD = 1.5;

export class Camera {
  constructor() {
    this.target = [0, 0, 0];
    // brushwild-online: the `target` that the last update was given.
    this.was = [NaN, NaN, NaN];
    this.yaw = Math.PI * 0.25;
    this.pitch = 0.8;
    this.distance = 15.5;
    this.goal = { yaw: this.yaw, pitch: this.pitch, distance: this.distance };
    this.fov = RENDER.FOV * Math.PI / 180;
    this.aspect = 1;
    this.pos = [0, 10, 10];
    this.right = [1, 0, 0]; this.up = [0, 1, 0]; this.fwd = [0, 0, -1];
    this.tan = [1, 1];
    this.view = new Float32Array(16); this.proj = new Float32Array(16); this.viewProj = new Float32Array(16);
    this.shake = 0;
    this.still = false;
    this.shift = 0;
    this.portrait = false;
    // brushwild-online: `shift`'s vertical twin (along `up`): a positive lift draws the target above the centre, so
    // the creation preview can stand the hero over the cards on a phone.
    this.lift = 0;
  }

  rotate(dYaw, dPitch) {
    this.goal.yaw += dYaw;
    this.goal.pitch = clamp(this.goal.pitch + dPitch, 0.2, 1.35);
  }
  zoom(factor) {
    this.goal.distance = clamp(this.goal.distance * factor, 7, 42);
  }

  update(dt, target, aspect, groundAt) {
    this.aspect = aspect;
    this.yaw = dampAngle(this.yaw, this.goal.yaw, 12, dt);
    this.pitch = damp(this.pitch, this.goal.pitch, 12, dt);
    this.distance = damp(this.distance, this.goal.distance, 8, dt);
    // brushwild-online: the target moves evenly from where it was to where it is while the camera follows it, instead of
    // being there from the frame's start. A hero that runs is then as far ahead of the camera after a long frame as after
    // a short one; with `damp` uneven frames shook it on the screen (docs/performance.md "Frame pacing on phones").
    const keep = Math.exp(-9 * dt), part = dt > 0 ? (1 - keep) / (9 * dt) : 1;
    for (let i = 0; i < 3; i++) {
      const to = target[i], from = this.was[i] === this.was[i] ? this.was[i] : to;
      this.target[i] = to - (from - this.target[i]) * keep - (to - from) * part;
      this.was[i] = to;
    }

    // brushwild-online: written into the camera's own vectors (the same arithmetic as v3.*), so a frame allocates
    // nothing; `pos`, `fwd`, `right`, `up` and `tan` keep their arrays.
    const cp = Math.cos(this.pitch), sp = Math.sin(this.pitch);
    const dx = Math.sin(this.yaw) * cp, dy = sp, dz = Math.cos(this.yaw) * cp;
    const d = this.distance;
    const ahead = this.portrait ? -0.25 : LOOK_AHEAD * (1 - smoothstep(0.24, 0.62, this.pitch));
    const R = this.right, pos = this.pos, f = this.fwd, U = this.up;
    const L = this.lift;
    const ax = this.target[0] - R[0] * this.shift - U[0] * L, ay = this.target[1] + ahead - U[1] * L, az = this.target[2] - R[2] * this.shift - U[2] * L;
    pos[0] = ax + dx * d; pos[1] = ay + dy * d; pos[2] = az + dz * d;
    if (groundAt) {
      const floor = groundAt(pos[0], pos[2]) + 1.2;
      if (pos[1] < floor) pos[1] = floor;
    }
    if (this.shake > 0 && !this.still) {
      const s = this.shake * this.shake * 0.35;
      pos[0] += (Math.random() - 0.5) * s; pos[1] += (Math.random() - 0.5) * s;
      this.shake = Math.max(0, this.shake - dt * 2.5);
    }
    const fx = ax - pos[0], fy = ay - pos[1], fz = az - pos[2];
    // brushwild-online: sqrt, not Math.hypot (V8's builtin allocates its argument list).
    let l = Math.sqrt(fx * fx + fy * fy + fz * fz) || 1;
    f[0] = fx / l; f[1] = fy / l; f[2] = fz / l;
    // right = norm(cross(fwd, [0, 1, 0])), up = cross(right, fwd)
    const rx = -f[2], ry = 0, rz = f[0];
    l = Math.sqrt(rx * rx + ry * ry + rz * rz) || 1;
    R[0] = rx / l; R[1] = ry / l; R[2] = rz / l;
    U[0] = R[1] * f[2] - R[2] * f[1]; U[1] = R[2] * f[0] - R[0] * f[2]; U[2] = R[0] * f[1] - R[1] * f[0];
    const ty = Math.tan(this.fov / 2);
    this.tan[0] = ty * aspect; this.tan[1] = ty;
    m4.view(this.view, this.pos, this.right, this.up, this.fwd);
    m4.perspective(this.proj, this.fov, aspect, 0.2, 600);
    m4.mul(this.viewProj, this.proj, this.view);
  }

  ray(nx, ny) {
    const r = this.right, u = this.up, f = this.fwd;
    return {
      origin: this.pos,
      dir: v3.norm([
        f[0] + r[0] * nx * this.tan[0] + u[0] * ny * this.tan[1],
        f[1] + r[1] * nx * this.tan[0] + u[1] * ny * this.tan[1],
        f[2] + r[2] * nx * this.tan[0] + u[2] * ny * this.tan[1],
      ]),
    };
  }

  project(x, y, z) {
    const m = this.viewProj;
    const w = m[3] * x + m[7] * y + m[11] * z + m[15];
    if (w <= 0.05) return null;
    return {
      x: ((m[0] * x + m[4] * y + m[8] * z + m[12]) / w) * 0.5 + 0.5,
      y: 0.5 - ((m[1] * x + m[5] * y + m[9] * z + m[13]) / w) * 0.5,
      w,
    };
  }
}
