// A small local stand-in for the game rules, so the pencil world has something to draw: a hero, the Hearthmere
// townsfolk and creatures in the fields around it. Movement, walk cadence, camera-relative keys and the spawn layout
// follow procedural-rpg src/game/systems/{player,ai,spawner,controls}.ts (MIT, THIRD_PARTY_NOTICES.md); the numbers
// (damage, health, xp) are simple placeholders. Everything here writes plain data: the PencilScene the renderer
// reads and the hud signals. Server state can replace this file later (docs/specs/look-port.md §4).
import {
  CLASS_LOOKS,
  CREATURES,
  FX_COLORS,
  hourName,
  makeEntity,
  NPC_LOOKS,
  PENCIL_GAME,
  PENCIL_VIEWS,
  type CreatureLook,
  type PencilEntity,
  type PencilScene,
  type PencilView,
  type Site,
  HIT_CRIT,
} from '@repo/renderer-three/pencil';

import { content } from '@repo/contract';

import type { ContentText } from '../../shared/i18n/content-text';
import { t as msg } from '../../shared/i18n';
import { hud, quant, showToast, SLOT_COUNT, type SlotDef } from './hud-store';
import { ELEMENT_PENCIL, glyph } from './icons';
import { HOUR_TEXT, NPC_TITLES, npcName, placeName } from './names';

/** A figure with game state: a creature or a townsperson. */
export interface Actor {
  e: PencilEntity;
  name: string;
  title: string;
  npc: boolean;
  look: CreatureLook | null;
  level: number;
  hp: number;
  maxHp: number;
  elite: boolean;
  aggro: boolean;
  homeX: number;
  homeZ: number;
  goX: number;
  goZ: number;
  wait: number;
  speed: number;
  atk: number;
  cd: number;
  dur: number;
  struck: boolean;
  respawn: number;
}

export type FloatFn = (actor: Actor | null, x: number, y: number, z: number, text: string, cls: string) => void;

export interface DemoOptions {
  /** Start position (default: the reference start, in Hearthmere). */
  at?: [number, number];
  /** Start hour (default 9.5). */
  hour?: number;
  /** Camera after the title: 'above' (isometric-ish, as in the reference pictures) or 'behind'. */
  view?: 'above' | 'behind';
  /** The hero's class look (default warden). `tamer` also brings three companions that follow and fight
   *  (a local preview of the tamer, docs/content/variety.md; the server runs the real ones). */
  heroClass?: string;
}

/** A tamer companion of the preview: its figure, its foe and its attack timers. */
interface Companion {
  e: PencilEntity;
  foe: Actor | null;
  cd: number;
  dur: number;
  struck: boolean;
  speed: number;
  reach: number;
  dmg: number;
  /** Place behind the hero, radians off its back. */
  side: number;
}

/** The preview's companions: `pets.json` keys, walk speed, reach, damage. */
const PREVIEW_PETS: readonly [string, number, number, number][] = [
  ['blotmastiff', 6.2, 1.0, 9],
  ['quillfinch', 8, 5.5, 5],
  ['smudgemoth', 7, 4.5, 3],
];

const EVADED = msg('demo.float.evaded');
const TAU = Math.PI * 2;
const CADENCE = 10.4;
const STRIKE_RANGE = 1.7;
const CLEAVE_REACH = 2.6;
const CLEAVE_COST = 14;
const AGGRO = 7.5;
const LEASH = 22;
const RESPAWN = 14;
const CREATURE_COUNT = 22;

const yawFromDir = (dx: number, dz: number): number => Math.atan2(-dx, dz);
const damp = (a: number, b: number, rate: number, dt: number): number => a + (b - a) * (1 - Math.exp(-rate * dt));
function dampAngle(a: number, b: number, rate: number, dt: number): number {
  let d = (b - a) % TAU;
  if (d > Math.PI) d -= TAU;
  if (d < -Math.PI) d += TAU;
  return a + d * (1 - Math.exp(-rate * dt));
}

/** Seeded random, so the demo layout is the same every load (and in screenshots). */
function rng(seed: number): () => number {
  let s = seed >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = s;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** The hotbar, with the skill names of the content bundle. */
function hotbar(content: ContentText): readonly SlotDef[] {
  const skill = (id: string): string => content[`skill.${id}.name`] ?? id;
  const locked = (id: string): string => msg('demo.slot.locked', { skill: skill(id) });
  return [
    { key: '1', title: skill('strike'), icon: glyph('slash', ELEMENT_PENCIL.physical), locked: false },
    {
      key: '2',
      title: msg('demo.slot.cost', { skill: skill('cleave'), cost: CLEAVE_COST }),
      icon: glyph('cleave', ELEMENT_PENCIL.physical),
      locked: false,
    },
    { key: '3', title: locked('bash'), icon: glyph('shield', ELEMENT_PENCIL.physical), locked: true },
    { key: '4', title: locked('charge'), icon: glyph('charge', ELEMENT_PENCIL.physical), locked: true },
    { key: '5', title: locked('ironhide'), icon: glyph('chest', ELEMENT_PENCIL.physical), locked: true },
    { key: '6', title: locked('rally'), icon: glyph('shield', ELEMENT_PENCIL.physical), locked: true },
    { key: 'R', title: msg('demo.slot.healTonic'), icon: glyph('flask', '#c63e3a'), locked: false },
    { key: 'F', title: msg('demo.slot.manaTonic'), icon: glyph('flask', '#4f86b4'), locked: false },
  ];
}
/** Cooldown of each slot in seconds. */
const COOLDOWNS = [0, 4, 0, 0, 0, 0, 1.2, 1.2];

export class DemoGame {
  readonly entities: PencilEntity[] = [];
  readonly actors: Actor[] = [];
  readonly companions: Companion[] = [];
  readonly player: PencilEntity;
  readonly scene: PencilScene;
  /** Movement intent from the keys, -1..1 forward and right. */
  readonly keys = { f: 0, r: 0 };
  started = false;
  target: Actor | null = null;
  hover: Actor | null = null;

  private hp = 134;
  private maxHp = 134;
  private mana = 62;
  private maxMana = 62;
  private gold = 20;
  private level = 1;
  private xp = 0;
  private readonly potions = [3, 1];
  private readonly cooldowns = new Float32Array(SLOT_COUNT);
  private readonly fired = new Float32Array(SLOT_COUNT);
  private moving = false;
  private goX = 0;
  private goZ = 0;
  private pursue = false;
  private dur = 0;
  private struck = false;
  private cleave = false;
  private dashT = 0;
  private dashX = 0;
  private dashZ = 0;
  private evadeCd = 0;
  private calm = 10;
  private deadT = 0;
  /** The shown name of the place, and the generator's name it was made from. */
  private place = '';
  private rawPlace = '';
  private readonly startX: number;
  private readonly startZ: number;
  private readonly out = { x: 0, z: 0 };
  private readonly camView: 'above' | 'behind';

  constructor(
    private readonly view: PencilView,
    private readonly content: ContentText,
    private readonly float: FloatFn,
    opts: DemoOptions = {},
  ) {
    const world = view.world;
    const cls = CLASS_LOOKS[opts.heroClass ?? 'warden'] ?? CLASS_LOOKS['warden'];
    const p = makeEntity('player', 'humanoid');
    this.startX = opts.at?.[0] ?? 3.5;
    this.startZ = opts.at?.[1] ?? 6.5;
    this.camView = opts.view ?? 'above';
    p.x = this.startX;
    p.z = this.startZ;
    p.y = world.surface(p.x, p.z);
    p.yaw = 2.6;
    p.radius = 0.36;
    p.height = 1.6;
    p.ghost = true;
    p.seed = 0.37;
    if (cls) {
      p.extra = cls.kit;
      p.colors = [cls.pencils[0], cls.pencils[1], cls.pencils[2]];
    }
    this.player = p;
    this.entities.push(p);
    this.scene = {
      entities: this.entities,
      player: p,
      target: null,
      hour: opts.hour ?? PENCIL_GAME.START_HOUR,
      time: 0,
      hurt: 0,
      fade: 0,
      paused: true,
    };

    const town = view.nearestSite(0, 0);
    if (town) this.spawnTownsfolk(town);
    this.spawnCreatures(town);
    if (opts.heroClass === 'tamer') this.spawnCompanions();

    hud.name.value = msg('demo.heroName');
    hud.slots.value = hotbar(content);
    view.camera.goal.pitch = 0.3;
    view.camera.goal.distance = 32;
    view.snap(p.x, p.y, p.z);
    this.syncHud();
  }

  /** Leaves the title: the camera comes down behind the hero. */
  begin(): void {
    if (this.started) return;
    this.started = true;
    this.scene.paused = false;
    const cam = this.view.camera;
    const v = PENCIL_VIEWS[this.camView];
    cam.goal.pitch = v[0] as number;
    cam.goal.distance = v[1] as number;
    this.player.yaw = Math.PI - cam.goal.yaw;
    hud.screen.value = 'game';
    const site = this.view.siteAt(this.player.x, this.player.z);
    this.rawPlace = site?.name ?? this.view.biomeAt(this.player.x, this.player.z).name;
    this.place = placeName(this.rawPlace);
    showToast(this.place, msg('demo.toast.begin'), 6);
  }

  /** A left click at a screen point (0..1 from the top left). `held`: the button is still down (walk only). */
  click(sx: number, sy: number, held: boolean): void {
    if (!this.started || this.player.dead) return;
    if (!held) {
      const hit = this.pick(sx, sy);
      if (hit) {
        this.setTarget(hit);
        this.pursue = true;
        this.moving = false;
        return;
      }
    }
    const g = this.view.pickGround(sx, sy);
    if (!g) return;
    this.goX = g.x;
    this.goZ = g.z;
    this.moving = true;
    this.pursue = false;
    if (!held) this.view.fx.click(g.x, g.y, g.z);
  }

  /** The pointer moved over a screen point; null when it left the canvas. */
  point(sx: number, sy: number, inside: boolean): void {
    const h = inside && this.started ? this.pick(sx, sy) : null;
    if (this.hover === h) return;
    if (this.hover) this.hover.e.hover = false;
    this.hover = h;
    if (h) h.e.hover = true;
  }

  useSlot(i: number): void {
    if (!this.started || this.player.dead) return;
    this.fired[i] = 0.12;
    if (i === 0) {
      const t = this.target ?? this.nearestFoe(8);
      if (t) {
        this.setTarget(t);
        this.pursue = true;
        this.moving = false;
      }
    } else if (i === 1) this.startCleave();
    else if (i >= 2 && i <= 5) showToast(msg('demo.toast.notLearned'), msg('demo.toast.spendPoints'), 2.5);
    else if (i === 6 || i === 7) this.drink(i);
  }

  evade(): void {
    if (!this.started || this.player.dead || this.evadeCd > 0) return;
    const p = this.player;
    let dx = 0;
    let dz = 0;
    if (this.keys.f || this.keys.r) {
      this.intent();
      dx = this.out.x;
      dz = this.out.z;
    } else {
      dx = -Math.sin(p.yaw);
      dz = Math.cos(p.yaw);
    }
    const l = Math.hypot(dx, dz) || 1;
    this.dashX = dx / l;
    this.dashZ = dz / l;
    this.dashT = 0.24;
    this.evadeCd = 4;
    p.yaw = yawFromDir(this.dashX, this.dashZ);
    this.view.fx.dust(p.x, p.y, p.z, 5);
  }

  step(dt: number): void {
    const s = this.scene;
    s.time += dt;
    s.hour = (s.hour + (dt * 24) / PENCIL_GAME.DAY_SECONDS) % 24;
    s.fade = damp(s.fade, 1, 3, dt);
    s.hurt = Math.max(this.started && this.hp < this.maxHp * 0.3 ? 0.25 : 0, s.hurt - dt * 2.2);
    if (!this.started) this.view.camera.goal.yaw += dt * 0.06;

    for (let i = 0; i < 6; i++) {
      this.cooldowns[i] = Math.max(0, (this.cooldowns[i] as number) - dt);
      this.fired[i] = Math.max(0, (this.fired[i] as number) - dt);
    }
    this.evadeCd = Math.max(0, this.evadeCd - dt);
    this.calm += dt;

    this.stepPlayer(dt);
    for (let i = 0; i < this.actors.length; i++) this.stepActor(this.actors[i] as Actor, dt);
    for (let i = 0; i < this.companions.length; i++) this.stepCompanion(this.companions[i] as Companion, dt);
    if (this.target && (this.target.e.dead || this.target.e.grow < 0.5)) this.setTarget(null);
    s.target = this.target ? this.target.e : null;
    this.syncHud();
  }

  // --- the hero -------------------------------------------------------------------------------------------------

  private stepPlayer(dt: number): void {
    const p = this.player;
    const world = this.view.world;
    p.flash = Math.max(0, p.flash - dt * 6);
    if (p.dead) {
      this.deadT -= dt;
      p.move = 0;
      if (this.deadT <= 0) this.revive();
      return;
    }
    if (this.calm > 4) this.hp = Math.min(this.maxHp, this.hp + dt * 2);
    this.mana = Math.min(this.maxMana, this.mana + dt * 1.5);

    // The swing or cleave in progress.
    if (p.action) {
      p.actionT += dt / this.dur;
      if (!this.struck && p.actionT >= 0.5) {
        this.struck = true;
        if (this.cleave) this.cleaveHit();
        else if (this.target && !this.target.npc) this.strikeHit(this.target);
      }
      if (p.actionT >= 1) {
        p.action = 0;
        p.actionT = 0;
      }
    }

    let dx = 0;
    let dz = 0;
    let want = false;
    const speed = PENCIL_GAME.PLAYER_SPEED;
    if (this.dashT > 0) {
      this.dashT -= dt;
      dx = this.dashX * 17;
      dz = this.dashZ * 17;
      want = true;
    } else if (this.started && (this.keys.f || this.keys.r)) {
      this.intent();
      dx = this.out.x * speed;
      dz = this.out.z * speed;
      want = true;
      this.moving = false;
      this.pursue = false;
    } else if (this.pursue && this.target) {
      const t = this.target.e;
      const dist = Math.hypot(t.x - p.x, t.z - p.z);
      const stop = this.target.npc ? 2.3 : STRIKE_RANGE + t.radius - 0.2;
      if (dist > stop) {
        dx = ((t.x - p.x) / dist) * speed;
        dz = ((t.z - p.z) / dist) * speed;
        want = true;
      } else if (this.target.npc) {
        this.pursue = false;
        const n = this.target;
        showToast(n.name, msg('demo.toast.npc', { title: n.title }), 3);
        p.yaw = yawFromDir(t.x - p.x, t.z - p.z);
      } else if (!p.action) {
        p.yaw = yawFromDir(t.x - p.x, t.z - p.z);
        this.swing(0.42, false);
      }
    } else if (this.moving) {
      const dist = Math.hypot(this.goX - p.x, this.goZ - p.z);
      if (dist < 0.25) this.moving = false;
      else {
        const s = Math.min(speed, dist / Math.max(dt, 1e-4));
        dx = ((this.goX - p.x) / dist) * s;
        dz = ((this.goZ - p.z) / dist) * s;
        want = true;
      }
    }
    if (p.action && this.dashT <= 0) {
      dx *= 0.2;
      dz *= 0.2;
    }

    const px = p.x;
    const pz = p.z;
    if (want && dt > 0) {
      world.moveCircle(p.x, p.z, dx * dt, dz * dt, p.radius, this.out);
      p.x = this.out.x;
      p.z = this.out.z;
      const moved = Math.hypot(p.x - px, p.z - pz);
      if (moved > 1e-4 && !p.action) p.yaw = dampAngle(p.yaw, yawFromDir(p.x - px, p.z - pz), 16, dt);
      if (this.dashT <= 0) {
        const pace = moved / Math.max(dt, 1e-4);
        p.walk += moved * Math.min(4.5, Math.max(1.9, CADENCE / Math.max(pace, 0.1)));
      }
    }
    const pace = Math.hypot(p.x - px, p.z - pz) / Math.max(dt, 1e-4);
    p.move = damp(p.move, Math.min(1, pace / (speed * 0.8)), 14, dt);
    p.y = damp(p.y, world.surface(p.x, p.z), 22, dt);

    if (this.started) this.checkPlace();
  }

  /** Camera-relative key intent into `out` (procedural-rpg controls.ts). */
  private intent(): void {
    const yaw = this.view.camera.yaw;
    const f = this.keys.f;
    const r = this.keys.r;
    const fx = -Math.sin(yaw);
    const fz = -Math.cos(yaw);
    const x = fx * f - fz * r;
    const z = fz * f + fx * r;
    const l = Math.hypot(x, z) || 1;
    const k = Math.min(1, l) / l;
    this.out.x = x * k;
    this.out.z = z * k;
  }

  private swing(dur: number, cleave: boolean): void {
    const p = this.player;
    p.action = 1;
    p.actionT = 0;
    this.dur = dur;
    this.struck = false;
    this.cleave = cleave;
  }

  private strikeHit(t: Actor): void {
    const p = this.player;
    const e = t.e;
    if (Math.hypot(e.x - p.x, e.z - p.z) > STRIKE_RANGE + e.radius + 0.4) return;
    const crit = Math.random() < 0.12;
    const dmg = Math.round((8 + Math.random() * 5 + this.level * 2) * (crit ? 1.7 : 1));
    this.view.fx.slash(p, 1.4);
    this.damage(t, dmg, crit);
  }

  private startCleave(): void {
    const p = this.player;
    if (p.action || (this.cooldowns[1] as number) > 0) return;
    if (this.mana < CLEAVE_COST) {
      showToast(msg('demo.toast.noMana'), '', 1.6);
      return;
    }
    this.mana -= CLEAVE_COST;
    this.cooldowns[1] = COOLDOWNS[1] as number;
    if (this.target && !this.target.npc) {
      const t = this.target.e;
      p.yaw = yawFromDir(t.x - p.x, t.z - p.z);
    }
    this.swing(0.5, true);
  }

  private cleaveHit(): void {
    const p = this.player;
    const fx = -Math.sin(p.yaw);
    const fz = Math.cos(p.yaw);
    this.view.fx.slash(p, CLEAVE_REACH, FX_COLORS.WHITE);
    for (let i = 0; i < this.actors.length; i++) {
      const a = this.actors[i] as Actor;
      if (a.npc || a.e.dead || a.e.grow < 0.5) continue;
      const dx = a.e.x - p.x;
      const dz = a.e.z - p.z;
      const d = Math.hypot(dx, dz);
      if (d > CLEAVE_REACH + a.e.radius || (d > 0.3 && (dx * fx + dz * fz) / d < -0.2)) continue;
      const crit = Math.random() < 0.12;
      this.damage(a, Math.round((12 + Math.random() * 6 + this.level * 3) * (crit ? 1.7 : 1)), crit);
    }
  }

  private damage(t: Actor, dmg: number, crit: boolean): void {
    const e = t.e;
    t.hp = Math.max(0, t.hp - dmg);
    t.aggro = true;
    e.flash = 1;
    if (e.action !== 1) {
      e.action = 3;
      e.actionT = 0;
      t.dur = 0.22;
    }
    this.calm = 0;
    this.view.fx.hit(e.x, e.y + e.height * 0.5, e.z, -1, FX_COLORS.WHITE, crit ? HIT_CRIT : 0);
    this.float(t, 0, 0, 0, String(dmg), crit ? 'crit' : '');
    if (t.hp <= 0) this.kill(t);
  }

  private kill(t: Actor): void {
    const e = t.e;
    e.dead = true;
    t.aggro = false;
    t.respawn = RESPAWN;
    this.view.fx.poof(e, e.colors[0]);
    const xp = 8 * t.level + (t.elite ? 12 : 0);
    const gold = 1 + Math.floor(Math.random() * 3) + t.level;
    this.gold += gold;
    this.view.fx.sparkle(e.x, e.y + 0.4, e.z);
    this.float(null, this.player.x, this.player.y + 2.5, this.player.z, msg('demo.float.xp', { xp }), 'xp');
    this.xp += xp;
    const need = 60 * this.level;
    if (this.xp >= need) {
      this.xp -= need;
      this.level++;
      this.maxHp += 14;
      this.maxMana += 6;
      this.hp = this.maxHp;
      this.mana = this.maxMana;
      this.view.fx.heal(this.player);
      showToast(msg('demo.toast.level', { level: this.level }), msg('demo.toast.stronger'), 3);
    }
  }

  private drink(i: number): void {
    const k = i - 6;
    if ((this.cooldowns[i] as number) > 0 || (this.potions[k] as number) <= 0) return;
    this.potions[k] = (this.potions[k] as number) - 1;
    this.cooldowns[i] = COOLDOWNS[i] as number;
    const p = this.player;
    if (k === 0) {
      const heal = Math.round(this.maxHp * 0.4);
      this.hp = Math.min(this.maxHp, this.hp + heal);
      this.view.fx.heal(p);
      this.float(null, p.x, p.y + 2.1, p.z, `+${heal}`, 'heal');
    } else {
      this.mana = this.maxMana;
      this.view.fx.heal(p, FX_COLORS.FROST);
    }
  }

  private hurt(dmg: number, from: Actor): void {
    const p = this.player;
    if (p.dead || this.dashT > 0) {
      if (!p.dead) this.float(null, p.x, p.y + 2.1, p.z, EVADED, 'miss');
      return;
    }
    this.hp = Math.max(0, this.hp - dmg);
    this.calm = 0;
    p.flash = 1;
    this.scene.hurt = Math.min(1, this.scene.hurt + 0.35);
    this.view.fx.hit(p.x, p.y + 0.9, p.z, -1, FX_COLORS.WHITE);
    this.float(null, p.x, p.y + 2.1, p.z, String(dmg), 'hurt');
    if (!this.target) this.setTarget(from);
    if (this.hp <= 0) {
      p.dead = true;
      p.action = 0;
      this.deadT = 3;
      this.moving = false;
      this.pursue = false;
      this.setTarget(null);
      showToast(msg('demo.toast.fell'), msg('demo.toast.wake'), 3);
    }
  }

  private revive(): void {
    const p = this.player;
    p.dead = false;
    p.x = this.startX;
    p.z = this.startZ;
    p.y = this.view.world.surface(p.x, p.z);
    this.hp = this.maxHp;
    this.mana = this.maxMana;
    for (let i = 0; i < this.actors.length; i++) {
      const a = this.actors[i] as Actor;
      a.aggro = false;
    }
    this.view.snap(p.x, p.y, p.z);
  }

  private checkPlace(): void {
    const p = this.player;
    const site = this.view.nearestSite(p.x, p.z);
    const reach = (site?.clear ?? 12) + 6;
    const inSite = site && Math.hypot(site.x - p.x, site.z - p.z) < reach;
    const place = inSite ? site.name : this.view.biomeAt(p.x, p.z).name;
    if (place !== this.rawPlace) {
      this.rawPlace = place;
      this.place = placeName(place);
      showToast(this.place, inSite && site.town ? msg('demo.toast.town') : '', 3);
    }
  }

  // --- creatures and townsfolk ----------------------------------------------------------------------------------

  private stepActor(a: Actor, dt: number): void {
    const e = a.e;
    const world = this.view.world;
    e.flash = Math.max(0, e.flash - dt * 6);
    if (a.npc) return;
    if (e.dead) {
      e.grow = Math.max(0, e.grow - dt * 2.5);
      a.respawn -= dt;
      if (a.respawn <= 0) this.respawn(a);
      return;
    }
    if (e.grow < 1) e.grow = Math.min(1, e.grow + dt * 1.6);

    if (e.action) {
      e.actionT += dt / a.dur;
      if (e.action === 1 && !a.struck && e.actionT >= 0.55) {
        a.struck = true;
        const p = this.player;
        if (Math.hypot(p.x - e.x, p.z - e.z) < e.radius + p.radius + 1.3) {
          this.hurt(Math.round(a.atk * (0.8 + Math.random() * 0.4)), a);
        }
      }
      if (e.actionT >= 1) {
        e.action = 0;
        e.actionT = 0;
      }
    }
    a.cd = Math.max(0, a.cd - dt);

    const p = this.player;
    const toP = Math.hypot(p.x - e.x, p.z - e.z);
    const fromHome = Math.hypot(e.x - a.homeX, e.z - a.homeZ);
    const safe = this.view.siteAt(p.x, p.z)?.town === true;
    if (this.started && !p.dead && !safe && toP < AGGRO) a.aggro = true;
    if (a.aggro && (p.dead || safe || fromHome > LEASH)) {
      a.aggro = false;
      a.hp = a.maxHp;
      a.goX = a.homeX;
      a.goZ = a.homeZ;
      a.wait = 0;
    }

    let tx = a.goX;
    let tz = a.goZ;
    let speed = a.speed * 0.4;
    let go = true;
    if (a.aggro) {
      tx = p.x;
      tz = p.z;
      speed = a.speed;
      const reach = e.radius + p.radius + 0.9;
      if (toP <= reach) {
        go = false;
        e.yaw = dampAngle(e.yaw, yawFromDir(p.x - e.x, p.z - e.z), 10, dt);
        if (a.cd <= 0 && e.action !== 1) {
          e.action = 1;
          e.actionT = 0;
          a.dur = 0.62;
          a.struck = false;
          a.cd = 1.7;
        }
      }
    } else if (Math.hypot(tx - e.x, tz - e.z) < 0.4) {
      go = false;
      a.wait -= dt;
      if (a.wait <= 0) {
        const ang = Math.random() * TAU;
        const r = 1 + Math.random() * 4;
        a.goX = a.homeX + Math.cos(ang) * r;
        a.goZ = a.homeZ + Math.sin(ang) * r;
        a.wait = 2 + Math.random() * 4;
      }
    }
    if (e.action === 1) go = false;

    const px = e.x;
    const pz = e.z;
    if (go && dt > 0) {
      const d = Math.hypot(tx - e.x, tz - e.z) || 1;
      world.moveCircle(e.x, e.z, ((tx - e.x) / d) * speed * dt, ((tz - e.z) / d) * speed * dt, e.radius, this.out);
      e.x = this.out.x;
      e.z = this.out.z;
    }
    const moved = Math.hypot(e.x - px, e.z - pz);
    if (moved > 1e-4) {
      e.yaw = dampAngle(e.yaw, yawFromDir(e.x - px, e.z - pz), 10, dt);
      e.walk += moved * (a.look?.stride ?? 2);
    }
    e.move = damp(e.move, Math.min(1, moved / Math.max(dt, 1e-4) / (a.speed * 0.5)), 10, dt);
    e.y = damp(e.y, world.surface(e.x, e.z), 18, dt);
    if (a.look?.archetype === 'wisp') e.lift = 0.35 + Math.sin(this.scene.time * 2 + e.seed * 9) * 0.12;
  }

  private respawn(a: Actor): void {
    const e = a.e;
    e.dead = false;
    e.grow = 0.02;
    e.x = a.homeX;
    e.z = a.homeZ;
    e.y = this.view.world.surface(e.x, e.z);
    e.action = 0;
    a.hp = a.maxHp;
    a.aggro = false;
    a.goX = a.homeX;
    a.goZ = a.homeZ;
  }

  private spawnTownsfolk(site: Site): void {
    const world = this.view.world;
    for (const n of site.npcs) {
      const look = NPC_LOOKS[n.role];
      if (!look) continue;
      const e = makeEntity('npc', 'humanoid');
      e.x = n.x;
      e.z = n.z;
      e.y = world.surface(n.x, n.z);
      e.yaw = Math.atan2(n.x - site.x, -(n.z - site.z));
      e.radius = 0.45;
      e.height = 1.6;
      e.extra = look.extra;
      e.colors = [look.pencils[0], look.pencils[1], look.pencils[2]];
      this.entities.push(e);
      const role = NPC_TITLES[n.role] ?? look.title;
      this.actors.push(this.actor(e, npcName(n.name), role, true, null, 1, n.x, n.z));
    }
  }

  /** Packs of creatures from each spot's biome list, in a ring around the town (spawner.ts). */
  private spawnCreatures(town: Site | null): void {
    const world = this.view.world;
    const rand = rng(PENCIL_GAME.SEED ^ 0x5eed);
    const cx = town?.x ?? 0;
    const cz = town?.z ?? 0;
    const inner = (town?.clear ?? 16) + 8;
    let made = 0;
    for (let tries = 0; tries < 400 && made < CREATURE_COUNT; tries++) {
      const ang = rand() * TAU;
      const r = inner + rand() * 46;
      const x = cx + Math.cos(ang) * r;
      const z = cz + Math.sin(ang) * r;
      if (!world.walkable(x, z) || this.view.siteAt(x, z)) continue;
      const list = this.view.biomeAt(x, z).monsters ?? [];
      let total = 0;
      for (const [id, w] of list) if (CREATURES[id]) total += w;
      if (total <= 0) continue;
      let pickW = rand() * total;
      let look: CreatureLook | null = null;
      for (const [id, w] of list) {
        const c = CREATURES[id];
        if (!c) continue;
        pickW -= w;
        if (pickW <= 0) {
          look = c;
          break;
        }
      }
      if (!look) continue;
      const pack = 1 + Math.floor(rand() * 3);
      const level = Math.max(1, Math.floor(r / 30) + (rand() < 0.3 ? 1 : 0));
      for (let k = 0; k < pack && made < CREATURE_COUNT; k++) {
        const ox = x + (rand() - 0.5) * 4;
        const oz = z + (rand() - 0.5) * 4;
        if (!world.walkable(ox, oz)) continue;
        const elite = k === 0 && level >= 2 && rand() < 0.15;
        this.actors.push(this.creature(look, ox, oz, level, elite, rand));
        made++;
      }
    }
  }

  private creature(look: CreatureLook, x: number, z: number, level: number, elite: boolean, rand: () => number): Actor {
    const e = makeEntity('monster', look.archetype);
    e.x = x;
    e.z = z;
    e.y = this.view.world.surface(x, z);
    e.yaw = rand() * TAU;
    e.seed = rand();
    e.scale = look.scale * (elite ? 1.25 : 1);
    e.radius = look.radius;
    e.height = look.height;
    e.glow = look.glow;
    e.rank = elite ? 1 : 0;
    e.colors = [look.pencils[0], look.pencils[1], look.pencils[2]];
    this.entities.push(e);
    const name = this.content[`monster.${look.id}.name`] ?? look.name;
    const a = this.actor(e, name, '', false, look, level, x, z);
    a.elite = elite;
    a.maxHp = Math.round((22 + 12 * level) * (elite ? 2.2 : 1));
    a.hp = a.maxHp;
    a.atk = 3 + 2 * level + (elite ? 3 : 0);
    a.speed = 3.2 + rand() * 0.6;
    return a;
  }

  private actor(
    e: PencilEntity,
    name: string,
    title: string,
    npc: boolean,
    look: CreatureLook | null,
    level: number,
    x: number,
    z: number,
  ): Actor {
    return {
      e,
      name,
      title,
      npc,
      look,
      level,
      hp: 1,
      maxHp: 1,
      elite: false,
      aggro: false,
      homeX: x,
      homeZ: z,
      goX: x,
      goZ: z,
      wait: Math.random() * 3,
      speed: 3.4,
      atk: 4,
      cd: 0,
      dur: 0.5,
      struck: false,
      respawn: 0,
    };
  }

  // --- picking and the HUD --------------------------------------------------------------------------------------

  private pick(sx: number, sy: number): Actor | null {
    const e = this.view.pickEntity(sx, sy, this.entities, this.player);
    if (!e) return null;
    for (let i = 0; i < this.actors.length; i++) if ((this.actors[i] as Actor).e === e) return this.actors[i] as Actor;
    return null;
  }

  // --- the tamer preview's companions ---------------------------------------------------------------------------

  private spawnCompanions(): void {
    const p = this.player;
    for (let i = 0; i < PREVIEW_PETS.length; i++) {
      const [key, speed, reach, dmg] = PREVIEW_PETS[i] as [string, number, number, number];
      const row = key in content.PET ? content.PET[key as keyof typeof content.PET] : -1;
      const look = row >= 0 ? content.PET_LOOK[row] : undefined;
      const e = makeEntity('monster', key);
      if (look) {
        e.colors = [
          [(look[2] ?? 0) / 255, (look[3] ?? 0) / 255, (look[4] ?? 0) / 255],
          [(look[5] ?? 0) / 255, (look[6] ?? 0) / 255, (look[7] ?? 0) / 255],
          [(look[8] ?? 0) / 255, (look[9] ?? 0) / 255, (look[10] ?? 0) / 255],
        ];
        e.scale = look[0] ?? 1;
      }
      e.x = p.x - 1.5 + i;
      e.z = p.z - 1.5;
      e.y = this.view.world.surface(e.x, e.z);
      e.height = 0.9;
      e.radius = 0.4;
      this.entities.push(e);
      this.companions.push({ e, foe: null, cd: 0, dur: 0.6, struck: false, speed, reach, dmg, side: (i - 1) * 0.8 });
    }
  }

  private stepCompanion(c: Companion, dt: number): void {
    const e = c.e;
    const p = this.player;
    const world = this.view.world;
    e.flash = Math.max(0, e.flash - dt * 6);
    c.cd -= dt;
    if (c.foe && (c.foe.e.dead || c.foe.e.grow < 0.5)) c.foe = null;
    if (!c.foe && this.started) c.foe = this.target ?? this.nearestFoe(9);
    let tx = p.x + Math.sin(p.yaw + c.side) * 1.8;
    let tz = p.z - Math.cos(p.yaw + c.side) * 1.8;
    let stop = 0.4;
    const f = c.foe;
    if (f) {
      tx = f.e.x;
      tz = f.e.z;
      stop = c.reach + f.e.radius;
      const d = Math.hypot(tx - e.x, tz - e.z);
      if (d <= stop + 0.2) {
        e.yaw = dampAngle(e.yaw, yawFromDir(tx - e.x, tz - e.z), 12, dt);
        if (e.action !== 1 && c.cd <= 0) {
          e.action = 1;
          e.actionT = 0;
          c.struck = false;
          c.cd = 1.4;
        }
      }
    }
    if (e.action === 1) {
      e.actionT += dt / c.dur;
      if (!c.struck && e.actionT >= 0.5 && f) {
        c.struck = true;
        this.damage(f, c.dmg, false);
      }
      if (e.actionT >= 1) {
        e.action = 0;
        e.actionT = 0;
      }
    }
    const px = e.x;
    const pz = e.z;
    const d = Math.hypot(tx - e.x, tz - e.z);
    if (e.action !== 1 && d > stop && dt > 0) {
      const step = Math.min(c.speed * (d > 6 ? 1.4 : 1) * dt, d - stop);
      world.moveCircle(e.x, e.z, ((tx - e.x) / d) * step, ((tz - e.z) / d) * step, 0.36, this.out);
      e.x = this.out.x;
      e.z = this.out.z;
    }
    const moved = Math.hypot(e.x - px, e.z - pz);
    if (moved > 1e-4) {
      e.yaw = dampAngle(e.yaw, yawFromDir(e.x - px, e.z - pz), 10, dt);
      e.walk += moved * 2.4;
    }
    e.move = damp(e.move, Math.min(1, moved / Math.max(dt, 1e-4) / (c.speed * 0.5)), 10, dt);
    e.y = damp(e.y, world.surface(e.x, e.z), 18, dt);
  }

  private nearestFoe(range: number): Actor | null {
    const p = this.player;
    let best: Actor | null = null;
    let bd = range;
    for (let i = 0; i < this.actors.length; i++) {
      const a = this.actors[i] as Actor;
      if (a.npc || a.e.dead || a.e.grow < 0.5) continue;
      const d = Math.hypot(a.e.x - p.x, a.e.z - p.z);
      if (d < bd) {
        bd = d;
        best = a;
      }
    }
    return best;
  }

  private setTarget(t: Actor | null): void {
    this.target = t;
    this.scene.target = t ? t.e : null;
  }

  /** Writes the hud signals; a signal only notifies when its value changed. */
  private syncHud(): void {
    hud.level.value = this.level;
    hud.gold.value = this.gold;
    hud.hp.value = Math.ceil(this.hp);
    hud.maxHp.value = this.maxHp;
    hud.mana.value = Math.floor(this.mana);
    hud.maxMana.value = this.maxMana;
    hud.xp.value = quant(this.xp / (60 * this.level), 0.01);
    hud.low.value = this.hp < this.maxHp * 0.3;
    const t = this.target && !this.target.npc ? this.target : null;
    hud.targetName.value = t ? t.name : '';
    hud.targetLevel.value = t ? t.level : 0;
    hud.targetRank.value = t ? t.e.rank : 0;
    hud.targetHp.value = t ? quant(t.hp / t.maxHp, 0.001) : 1;
    hud.place.value = this.started ? this.place : '';
    const hour = hourName(this.scene.hour);
    hud.clock.value = HOUR_TEXT[hour] ?? hour;
    for (let i = 0; i < SLOT_COUNT; i++) {
      const max = COOLDOWNS[i] as number;
      (hud.cool[i] as (typeof hud.cool)[number]).value = max > 0 ? quant((this.cooldowns[i] as number) / max, 0.02) : 0;
      (hud.fired[i] as (typeof hud.fired)[number]).value = (this.fired[i] as number) > 0;
    }
    (hud.count[6] as (typeof hud.count)[number]).value = this.potions[0] as number;
    (hud.count[7] as (typeof hud.count)[number]).value = this.potions[1] as number;
  }
}
