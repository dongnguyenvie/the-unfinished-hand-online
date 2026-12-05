// The hero on the character screens (create and select): the world's own figure, standing in the title's paper
// world and framed beside the card (above it on a phone). The way it is drawn is procedural-rpg src/main.ts
// `session.preview` (MIT, THIRD_PARTY_NOTICES.md): the title's camera comes down to the hero (`portrait`) and is
// shifted so the hero stands in the free part of the screen. No canvas or WebGL context of its own: it adds figures to
// the title scene. Loaded with `import()` when a character screen first opens. A frame allocates nothing.
import { content } from '@repo/contract';
import { GEAR_PIECES, makeEntity, type PencilEntity, type PencilView } from '@repo/renderer-three/pencil';

import { t } from '../../shared/i18n';
import type { CharacterLook, WornItem } from './mmo-api';
import {
  applyHeroLook,
  applyPetLook,
  heroLookWords,
  starterGearWords,
  wornGearWords,
  type HeroLookWords,
} from './mmo-looks';

/** A hero to show: a new one being made, or a saved one. */
export interface PreviewHero {
  cls: string;
  look: CharacterLook;
  name: string;
  level: number;
  /** What a saved hero wears; a new one wears its class's starter gear. */
  worn?: readonly WornItem[];
}

/** Where the hero stands (the reference's preview spot); the camera looks at it from the +z side. */
const SPOT_X = 0;
const SPOT_Z = 4.2;
/** The companion's place beside the hero, and how far the framing moves over to keep both in the stage. */
const PET_DX = 1.05;
const PET_DZ = -0.45;
const PET_FRAME_DX = 0.45;
/**
 * How much of the world the stage holds: a hero with a tall hat and its name plate, and its width (with a pet). The
 * middle of that is drawn at the stage's middle; the portrait camera aims `PORTRAIT_AIM` over the ground (the view's
 * target is 1 up, `camera.js` portrait looks 0.25 below it).
 */
const FRAME_H = 2.4;
const FRAME_MID = 1.15;
const PORTRAIT_AIM = 0.75;
/** The name plate over the head, as in the world (`avatar-plates.ts`). */
const PLATE_UP = 0.25;
const FRAME_W = 1.5;
const FRAME_W_PET = 2.7;
/** The reference's preview camera pitch; a stage high on the screen looks down a little more. */
const PITCH = 0.16;
/** Turning when left alone (rad/s), how a drag turns it (rad per CSS px), and the pause after a drag (s). */
const TURN = 0.35;
const DRAG = 0.012;
const DRAG_REST = 2.5;
/** The swing a hero gives when its class is picked (action 1, s). */
const SWING = 0.7;
/** Outfit row of the preview: the title never runs beside a zone, whose avatars own the rows. */
const OUTFIT_ROW = 1;

const reducedMotion = (): boolean => matchMedia('(prefers-reduced-motion: reduce)').matches;

export class HeroPreview {
  private readonly hero: PencilEntity = makeEntity('player', 'humanoid');
  private pet: PencilEntity | null = null;
  private readonly words = new Uint16Array(GEAR_PIECES);
  private readonly lookWords: HeroLookWords = { look: 0, rank: 0, affixMask: 0 };
  private readonly at = { x: 0, y: 0, w: 0 };
  private readonly focus = { x: SPOT_X, z: SPOT_Z };
  private stage: HTMLElement | null = null;
  private plate: HTMLElement | null = null;
  private plateName: HTMLElement | null = null;
  private plateLevel: HTMLElement | null = null;
  private stageX = 0;
  private stageY = 0;
  private plateX = NaN;
  private plateY = NaN;
  private shownClass = '';
  private last: PreviewHero | null = null;
  private spin = 0;
  private rest = 0;
  private swing = 0;
  private dragId = -1;
  private dragX = 0;
  private open = false;
  private saved = { pitch: 0, distance: 0, yaw: 0 };
  private readonly observer = new ResizeObserver(() => this.layout());

  constructor(
    private readonly view: PencilView,
    /** The title scene's figures: the preview adds its own and takes them out again. */
    private readonly entities: PencilEntity[],
    private readonly setFocus: (f: { x: number; z: number } | null) => void,
  ) {
    const y = view.surfaceAt(SPOT_X, SPOT_Z);
    this.hero.x = SPOT_X;
    this.hero.z = SPOT_Z;
    this.hero.y = y;
  }

  /** Shows the preview in `stage`, with the name plate `plate` (`.np` markup: a span and a small). */
  attach(stage: HTMLElement, plate: HTMLElement): void {
    if (this.stage === stage) return;
    this.detachInput();
    this.stage = stage;
    this.plate = plate;
    this.plateName = plate.querySelector('span');
    this.plateLevel = plate.querySelector('small');
    this.plateX = NaN;
    stage.addEventListener('pointerdown', this.onDown);
    stage.addEventListener('pointermove', this.onMove);
    stage.addEventListener('pointerup', this.onUp);
    stage.addEventListener('pointercancel', this.onUp);
    this.observer.observe(stage);
    addEventListener('resize', this.onResize);
    if (!this.open) {
      this.open = true;
      const g = this.view.camera.goal;
      this.saved = { pitch: g.pitch, distance: g.distance, yaw: g.yaw };
      const c = this.view.camera;
      // From the title's high view down to the hero, as the reference does.
      c.goal.yaw = 0;
      c.yaw = 0;
      c.portrait = true;
      this.entities.push(this.hero);
      if (this.pet) this.entities.push(this.pet);
      this.setFocus(this.focus);
    }
    // The plate is new: write the hero shown last into it.
    if (this.last) this.show(this.last);
    else this.layout();
  }

  /** Dresses the hero (and the companion its class begins with) at once. */
  show(h: PreviewHero): void {
    this.last = h;
    const row = (content.CLASS_KEYS as readonly string[]).indexOf(h.cls);
    const classRow = Math.max(0, row);
    const w = heroLookWords(h.look, this.lookWords);
    const e = this.hero;
    applyHeroLook(e, classRow, w.look, w.rank, w.affixMask);
    if (h.worn) {
      const upgrades = wornGearWords(h.worn, this.words);
      e.outfit = this.view.gear.outfit(OUTFIT_ROW, this.words, upgrades);
    } else e.outfit = this.view.gear.outfit(OUTFIT_ROW, starterGearWords(classRow, this.words));
    e.y = this.view.surfaceAt(e.x, e.z);
    // A new drawing next frame (the pose is otherwise kept for the pencil's twos).
    e.pose[3] = -1;
    if (h.cls !== this.shownClass) {
      if (this.shownClass && !reducedMotion()) this.swing = SWING;
      this.shownClass = h.cls;
    }
    this.setPet(content.CLASS_INFO[classRow]?.pet ?? -1);
    if (this.plateName && this.plateLevel && this.plate) {
      this.plateName.textContent = h.name.trim();
      this.plateLevel.textContent = t('hud.plateLevel', { level: h.level });
      this.plate.hidden = h.name.trim() === '';
    }
    this.layout();
  }

  /** The screen closed: the figures leave the title scene and its camera goes back up. */
  detach(stage: HTMLElement): void {
    if (this.stage !== stage) return;
    this.detachInput();
    this.stage = null;
    this.plate = null;
    this.plateName = null;
    this.plateLevel = null;
    if (!this.open) return;
    this.open = false;
    this.removeFigures();
    this.setFocus(null);
    const c = this.view.camera;
    c.portrait = false;
    c.shift = 0;
    c.lift = 0;
    c.goal.pitch = this.saved.pitch;
    c.goal.distance = this.saved.distance;
    c.goal.yaw = this.saved.yaw;
  }

  /** Whether the title's slow camera turn should stop (the hero turns instead). */
  get showing(): boolean {
    return this.open;
  }

  /** Once per title frame, before the view renders. */
  frame(dt: number): void {
    if (!this.open) return;
    const e = this.hero;
    if (this.dragId < 0) {
      if (this.rest > 0) this.rest -= dt;
      else if (!reducedMotion()) this.spin += dt * TURN;
    }
    e.yaw = this.view.camera.yaw + this.spin;
    if (this.swing > 0) {
      this.swing = Math.max(0, this.swing - dt);
      e.action = this.swing > 0 ? 1 : 0;
      e.actionT = 1 - this.swing / SWING;
    }
    const p = this.pet;
    if (p) p.yaw = this.view.camera.yaw - 0.45;
    this.placePlate();
  }

  dispose(): void {
    if (this.stage) this.detach(this.stage);
    this.observer.disconnect();
  }

  private setPet(def: number): void {
    const key = def >= 0 ? content.PET_KEYS[def] : undefined;
    if (this.pet && this.pet.archetype !== key) {
      this.removeFigures();
      this.pet = null;
      if (this.open) this.entities.push(this.hero);
    }
    if (key && !this.pet) {
      const p = makeEntity('monster', key);
      applyPetLook(p, def);
      p.x = SPOT_X + PET_DX;
      p.z = SPOT_Z + PET_DZ;
      p.y = this.view.surfaceAt(p.x, p.z);
      this.pet = p;
      if (this.open) this.entities.push(p);
    }
    this.focus.x = SPOT_X + (this.pet ? PET_FRAME_DX : 0);
  }

  private removeFigures(): void {
    for (let i = this.entities.length - 1; i >= 0; i--) {
      const e = this.entities[i];
      if (e === this.hero || e === this.pet) this.entities.splice(i, 1);
    }
  }

  /**
   * Frames the stage: the distance that fits the hero in it, then `shift` and `lift` (the reference's off-centre
   * framing, `camera.js`) so the hero's middle lands on the stage's centre. Runs when the layout changes.
   */
  private layout(): void {
    const stage = this.stage;
    if (!stage || !this.open) return;
    const canvas = this.view.renderer.size;
    const W = canvas.cssW || innerWidth;
    const H = canvas.cssH || innerHeight;
    const r = stage.getBoundingClientRect();
    if (r.width < 1 || r.height < 1) return;
    this.stageX = r.left;
    this.stageY = r.top;
    const c = this.view.camera;
    const tan = Math.tan(c.fov / 2);
    const aspect = W / H;
    const tall = FRAME_H / (0.82 * (r.height / H) * 2 * tan);
    const wide = (this.pet ? FRAME_W_PET : FRAME_W) / (0.9 * (r.width / W) * 2 * tan * aspect);
    const d = Math.min(18, Math.max(4.5, tall, wide));
    const nx = ((r.left + r.width / 2) / W) * 2 - 1;
    const ny = 1 - ((r.top + r.height / 2) / H) * 2;
    c.shift = nx * d * tan * aspect;
    c.lift = ny * d * tan - (FRAME_MID - PORTRAIT_AIM);
    c.goal.distance = d;
    // The camera stays over the ground (camera.js keeps it 1.2 up): a stage high on the screen looks down more.
    c.goal.pitch = Math.max(PITCH, (0.6 + Math.max(0, c.lift)) / d + 0.05);
    this.plateX = NaN;
  }

  /** The name plate over the hero's head, written only when it moves (the camera settles in a second). */
  private placePlate(): void {
    const plate = this.plate;
    if (!plate || plate.hidden) return;
    const e = this.hero;
    if (!this.view.project(e.x, e.y + e.height * e.scale + PLATE_UP, e.z, this.at)) return;
    const size = this.view.renderer.size;
    const x = Math.round(this.at.x * size.cssW - this.stageX);
    const y = Math.round(this.at.y * size.cssH - this.stageY);
    if (x === this.plateX && y === this.plateY) return;
    this.plateX = x;
    this.plateY = y;
    plate.style.transform = `translate(${x}px, ${y}px) translate(-50%, -100%)`;
  }

  private detachInput(): void {
    const s = this.stage;
    if (!s) return;
    s.removeEventListener('pointerdown', this.onDown);
    s.removeEventListener('pointermove', this.onMove);
    s.removeEventListener('pointerup', this.onUp);
    s.removeEventListener('pointercancel', this.onUp);
    this.observer.unobserve(s);
    removeEventListener('resize', this.onResize);
    this.dragId = -1;
  }

  private readonly onResize = (): void => this.layout();

  private readonly onDown = (ev: PointerEvent): void => {
    if (this.dragId >= 0 || !this.stage) return;
    this.dragId = ev.pointerId;
    this.dragX = ev.clientX;
    this.stage.setPointerCapture(ev.pointerId);
    ev.preventDefault();
  };

  private readonly onMove = (ev: PointerEvent): void => {
    if (ev.pointerId !== this.dragId) return;
    this.spin += (ev.clientX - this.dragX) * DRAG;
    this.dragX = ev.clientX;
  };

  private readonly onUp = (ev: PointerEvent): void => {
    if (ev.pointerId !== this.dragId) return;
    this.dragId = -1;
    this.rest = DRAG_REST;
  };
}
