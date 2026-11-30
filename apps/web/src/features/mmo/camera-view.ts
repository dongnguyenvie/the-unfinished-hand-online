// The camera view setting (client.md §9.7): Default, High above and Free, and a north-up lock. Per device and per
// input (mmo-settings.ts `CameraView`): touch mode reads the touch settings, the mouse its own key. The zone turns,
// tilts and zooms through `CameraControl` instead of the vendored camera's `rotate` and `zoom`, so the vendor file
// stays as it came; the camera still damps to its goal, so a change of preset glides there.
import { computed, signal } from '@preact/signals';

import { loadDesktopCamera, saveDesktopCamera, type CameraPreset, type CameraView } from './mmo-settings';
import { setTouchSettings, touchMode, touchSettings } from './touch-mode';

/** What a preset holds the camera to. `tilt`: a vertical drag tilts it (between the vendor's 0.2 and 1.35 rad). */
interface PresetDef {
  pitch: number;
  distance: number;
  near: number;
  far: number;
  tilt: boolean;
  /** The tilt is kept across a reload (Free). */
  keepTilt: boolean;
}

/** The vendored camera's start (camera.js) and its zoom range: 'default' is today's view, unchanged. */
const BASE = { pitch: 0.8, distance: 15.5, near: 7, far: 42 };

export const PRESETS: Readonly<Record<CameraPreset, PresetDef>> = {
  default: { ...BASE, tilt: true, keepTilt: false },
  // Near top-down (the tilt cap is 1.35) and farther back, so a 290 px tall phone still sees the road ahead; the
  // range keeps a monster and its plate readable (near) and a pack in view (far).
  top: { pitch: 1.15, distance: 20, near: 12, far: 32, tilt: false, keepTilt: false },
  free: { ...BASE, tilt: true, keepTilt: true },
};

const TAU = Math.PI * 2;
/** `angle` brought into (-π, π]. */
const wrap = (angle: number): number => angle - TAU * Math.round(angle / TAU);

export const desktopCamera = signal<CameraView>(loadDesktopCamera());

/** The view of the input in use: touch mode's, else the mouse's. */
export const cameraView = computed<CameraView>(() =>
  touchMode.value ? touchSettings.value.camera : desktopCamera.value,
);

/** Stores a new view for the input in use; the zone's camera follows it at once. */
export function setCameraView(next: CameraView): void {
  if (touchMode.peek()) setTouchSettings({ ...touchSettings.peek(), camera: next });
  else {
    desktopCamera.value = next;
    saveDesktopCamera(next);
  }
}

/** The slice of the vendored camera (camera.js) this reads and steers. */
export interface CameraRig {
  yaw: number;
  pitch: number;
  distance: number;
  goal: { yaw: number; pitch: number; distance: number };
}

/** Seconds a zoom or a tilt holds before it is stored: one write a gesture, not one an event. */
const SAVE_AFTER = 0.8;

/**
 * The zone's camera under the setting. `apply` sets the goals of a view (snapping on entry), `turn` and `zoom` take
 * the drag, wheel and pinch, and `frame` stores the zoom once it settles. Allocates nothing per frame.
 */
export class CameraControl {
  private def: PresetDef = PRESETS.default;
  private preset: CameraPreset | '' = '';
  private locked = false;
  private saveIn = 0;

  constructor(private readonly cam: CameraRig) {}

  /** Applies a view: its pitch and the zoom kept for it; north up when locked. `snap` skips the glide. */
  apply(v: CameraView, snap: boolean): void {
    if (v.preset === this.preset && v.lockYaw === this.locked && !snap) return;
    const c = this.cam;
    const g = c.goal;
    const changed = v.preset !== this.preset;
    this.preset = v.preset;
    this.locked = v.lockYaw;
    this.def = PRESETS[v.preset];
    const d = this.def;
    if (changed || snap) {
      const kept = v.zoom[v.preset];
      g.distance = kept > 0 ? clamp(kept, d.near, d.far) : d.distance;
      g.pitch = d.keepTilt && v.tilt > 0 ? v.tilt : d.pitch;
    }
    if (v.lockYaw) {
      // The shortest way round to north (the title's slow turn leaves any angle).
      const w = wrap(c.yaw);
      g.yaw = 0;
      c.yaw = w;
    }
    if (snap) {
      c.yaw = g.yaw;
      c.pitch = g.pitch;
      c.distance = g.distance;
    }
  }

  /** A drag (px): turns the view unless locked, tilts it where the preset tilts. */
  turn(dx: number, dy: number): void {
    const g = this.cam.goal;
    if (!this.locked) g.yaw -= dx * 0.006;
    if (this.def.tilt && dy !== 0) {
      g.pitch = clamp(g.pitch + dy * 0.005, 0.2, 1.35);
      if (this.def.keepTilt) this.saveIn = SAVE_AFTER;
    }
  }

  /** Zooms by a factor within the preset's range. */
  zoom(factor: number): void {
    const g = this.cam.goal;
    const next = clamp(g.distance * factor, this.def.near, this.def.far);
    if (next === g.distance) return;
    g.distance = next;
    this.saveIn = SAVE_AFTER;
  }

  /** Per frame: keeps north up while locked and stores a settled zoom or tilt. */
  frame(dt: number): void {
    if (this.locked) this.cam.goal.yaw = 0;
    if (this.saveIn <= 0) return;
    this.saveIn -= dt;
    if (this.saveIn <= 0) this.store();
  }

  /** Writes the zoom (and Free's tilt) into the setting now; also on leaving the zone. */
  store(): void {
    this.saveIn = 0;
    const p = this.preset;
    if (p === '') return;
    const v = cameraView.peek();
    if (v.preset !== p) return;
    const g = this.cam.goal;
    const tilt = this.def.keepTilt ? g.pitch : v.tilt;
    if (Math.abs(v.zoom[p] - g.distance) < 1e-3 && Math.abs(tilt - v.tilt) < 1e-3) return;
    setCameraView({ ...v, zoom: { ...v.zoom, [p]: round(g.distance) }, tilt: round(tilt) });
  }

  /** Back to the vendored camera's own view (the title screen): its pitch and distance. */
  release(): void {
    this.store();
    const g = this.cam.goal;
    g.pitch = BASE.pitch;
    g.distance = BASE.distance;
    this.preset = '';
    this.locked = false;
  }
}

const clamp = (v: number, lo: number, hi: number): number => (v < lo ? lo : v > hi ? hi : v);
const round = (v: number): number => Math.round(v * 1000) / 1000;
