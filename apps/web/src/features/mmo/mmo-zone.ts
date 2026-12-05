// MMO zone session: wires P10 Engine zone mode (ZoneSim in worker/inline) to PencilView and the pencil HUD.
// Zero per-frame allocation in `onFrame` and `PencilRendererAdapter.draw`.
import { C, Meta, Pose, ZoneMeta, content, story } from '@repo/contract';
import { effect } from '@preact/signals';
import {
  NetState,
  ZONE_EVENT_WORDS,
  ZONE_OWNER,
  createEngine,
  type Engine,
  type EngineFatal,
  type FrameContext,
  type NetFaultOp,
  type NetInfo,
  type RenderStats,
  type RendererAdapter,
  type ViewRect,
  type ZoneAction,
  type ZoneChatLine,
  type ZoneTransferInfo,
} from '@repo/engine';
import {
  strideCadence,
  LINE_FOE,
  LINE_OTHER,
  LINE_OWN,
  turnBetween,
  wayOfStep,
  CREATURES,
  FX_COLORS,
  ELEMENT_FX,
  castSkillFx,
  checkSkillFxBudget,
  newSkillCastFx,
  petFellFx,
  petMendFx,
  petSummonedFx,
  skillFxBlast,
  skillFxHit,
  skillFxIndex,
  GEAR_PIECES,
  DISGUISED,
  MonsterMoves,
  creatureFromRow,
  hourName,
  makeEntity,
  type CreatureLook,
  type MonsterLookRow,
  rarityClass,
  tierOf,
  type PencilEntity,
  type PencilScene,
  type PencilView,
} from '@repo/renderer-three/pencil';

import { t } from '../../shared/i18n';
import { zonePrefix } from '../../shared/audio';
import { zoneLabel, type ContentText } from '../../shared/i18n/content-text';
import { ticketBytes, ZONE_MODE_HZ } from './zone-ticket';
import { hud, quant, showToast, SLOT_COUNT, SLOT_TAG_NONE, type SlotDef, type SlotTag } from '../world/hud-store';
import { ELEMENT_PENCIL, glyph } from '../world/icons';
import { HOUR_TEXT } from '../world/names';
import { Plates } from '../world/plates';
import { AvatarPlates } from './avatar-plates';
import { Scrapers } from './scrapers';
import { ScraperHud } from './scrapers-ui';
import {
  barIcon,
  barName,
  fanDrain,
  fanTag,
  GREAT_SCALE,
  isFanSkill,
  isRamSkill,
  isSketchSkill,
  ramLane,
  sketchTag,
} from './companion-orders';
import { PET_ENTRIES, PET_STANCE } from './pets';
import { DropLabels } from './drop-labels';
import { CameraControl, cameraView } from './camera-view';
import { askDoll, dollDue, dollPainted, dollPaper, dollTurn } from './doll-portrait';
import { ChatBubbles } from './chat-bubbles';
import { FOLLOW_NEAR, REACH_NPC, type AutoWalk } from './auto-walk';
import type { Economy } from './economy';
import type { HitchCauses } from './hitch-causes';
import { applyHeroLook, applyNpcLook, applyPetLook, CONTENT_NPC } from './mmo-looks';
import { PetSightings } from './pet-sightings';
import type { Pets } from './pets';
import type { Companion } from './companion';
import { QUEST_CODE, type Endgame } from './endgame';
import { QuestGlow, storyZone } from './quest-glow';
import { QuestMarks } from './quest-marks';
import { ResourceBar } from './resource-bar';
import { OpeningSigns } from './opening-signs';
import { ResourceFx } from './resource-fx';
import { TALK_RANGE, type NpcSeen, type QuestUse, type Quests } from './quests';
import { DuelGrounds } from './duel-grounds';
import { Mending, STORY_ZONE, StoryProps } from './story-props';
import { ZEV, type PlayerPick, type Social } from './social';
import { TRADE_OPENED, ZEV_TRADE } from './trade';
import { opRejectLine, ZEV_OP_RESULT } from './op-reject';
import { learnedNeeds } from './skill-change';
import { BranchFx } from './branch-fx';
import { EmberFx } from './classes/ember/ember-fx';
import { GlossFx } from './classes/gloss/gloss-fx';
import { TamerFx } from './classes/tamer/tamer-fx';
import { StriderFx } from './classes/strider/strider-fx';
import { SlotCooldowns } from './slot-cooldowns';
import {
  cycleFoe,
  Foes,
  keepOrPick,
  nearestFoe,
  pickRange,
  PICK_RANGE_DEFAULT,
  PICK_RANGE_MIN,
  pvpLevels,
  TAB_RANGE,
} from './target-pick';
import { stick, touchMode, touchSettings } from './touch-mode';
import {
  HUNT_AWAY_MS,
  HUNT_BACK_NEAR,
  HUNT_CAST_GAP_S,
  HUNT_HOME,
  HUNT_LOOT_GIVE_UP_S,
  HUNT_LOOT_SAFE,
  HUNT_PURSUE_S,
  HUNT_RETURNS,
  HUNT_SELF_REACH,
  HUNT_THINK_S,
  HUNT_WORN_LOW,
  HuntLoot,
  huntKeeps,
  huntOn,
  huntPick,
  huntReturning,
  huntStats,
  huntTimeUp,
  resetHuntStats,
} from './auto-hunt';
import { LOOT_MAGNET } from './drop-groups';
import { huntAvoids, huntSettings, RANGE_U } from './hunt-settings';
import { isMountItem } from './item-compare';
import { lootSettings, minRarity } from './loot-filter';
import { ZoneAudio } from './zone-audio';
import { damageText } from './damage-label';
import { TETHER_SAME, ZEV_TETHER, ZoneTethers } from './tethers';
import { absorbedText, ZoneImpact } from './zone-impact';
import { ZoneGround } from './zone-ground';
import { versionClose } from './version-watch';
import { refusedLine, type ZoneTicket } from './zone-travel';

const TAU = Math.PI * 2;
/** The speeds (m/s) that are steps a figure's legs follow (gait.ts), and how fast they turn towards a new way. */
const WAY_FROM = 0.6;
const WAY_TO = 20;
const WAY_TURN = 14;
const HOLD_EVERY = 0.14;
/** A right click moves at most this many px, or it is a camera drag. */
const CLICK_SLOP = 4;
/** A finger held this long (ms) on a player opens the menu, and may stray this many px. */
/** How long a slot's ready flash and proc highlight last, seconds (their CSS animations). */
const READY_FLASH_S = 0.5;
const PROC_S = 1.6;
/** The hero counts as fighting this long (s) after a hit given or taken, and while a live monster near is targeted. */
const FIGHT_S = 4;
/** A targeted monster farther than this (u) is no fight at hand. */
const FIGHT_NEAR = 16;
const LONG_PRESS_MS = 500;
const PRESS_SLOP = 10;
/** A click on a player this close swings without walking up first. */
const STRIKE_REACH = 4;
const SLOT_KEYS: Record<string, number> = {
  Digit1: 0,
  Digit2: 1,
  Digit3: 2,
  Digit4: 3,
  Digit5: 4,
  Digit6: 5,
  KeyR: 6,
  KeyF: 7,
};

/** `Meta.kind` of a tamer companion (`Kind::ZonePet`). */
const KIND_PET = 12;
/** Bodies kept past the sim's time at once; one more is gone as soon as the sim says. */
const BODIES = 8;
/** An NPC info's rank when it is a content NPC (`NpcSlot.role`); a generated site's NPC carries its role there. */
const NO_SITE_ROLE = 0xff;
/** A story companion's `EntityInfo` def is this plus its role (`companion::COMPANION_KIND`): a person, not a pet. */
const STORY_COMPANION = 0x100;
/** One world day in ms (`stakes::DAY_SECONDS`, mmo.md M15). */
const WORLD_DAY_MS = 7_200_000;
/** The hour the whole realm shares, which night rules and night-only quests go by (mmo.md M15). */
const worldHour = (ms: number): number => ((ms % WORLD_DAY_MS) * 24) / WORLD_DAY_MS;

/** `ZEntity.flags` bits (rb_sim_netcode::zone::zflags). */
const ZFLAG_DEAD = 1 << 0;
const ZFLAG_INVULN = 1 << 2;
const ZFLAG_ELITE = 1 << 3;
/** `zflags::GREAT`: a companion that is a great beast (bit 3 is `ELITE`, which only monsters set). */
const ZFLAG_GREAT = ZFLAG_ELITE;
/** A ram's lane is told at least this long before the charge (s): a quick cast must still be seen. */
const RAM_TELL_S = 0.15;
const ZFLAG_BOSS = 1 << 4;
const ZFLAG_GUARD = 1 << 12;
const ZFLAG_DASHING = 1 << 11;
const ZFLAG_HELD = 1 << 13;
/** On a drop, GUARD's bit: a minute or less left (`zflags::EXPIRING`). */
const ZFLAG_EXPIRING = ZFLAG_GUARD;
const ZFLAG_PERSONAL = 1 << 10;
const ZFLAG_PARTY = 1 << 8;
/** `zflags::RED_NAME`. */
const ZFLAG_RED_NAME = 1 << 5;
const ZFLAG_AGGRESSOR = 1 << 6;
/** No avatar slot. */
const NO_AVATAR = 0xffff;
const ZFLAG_SAFE = 1 << 7;
/** On a monster the same bit: behind a barrier, its life stands still (`zflags::WARDED`). */
const ZFLAG_WARDED = ZFLAG_SAFE;
/** `PkMode::FreeKill`: anyone outside the party is fair game (mmo.md §15.1). */
const PK_FREE_KILL = 4;
/** The wire's "no target" (`u16::MAX`): a target command with it drops the server's target. */
const NO_TARGET = 0xffff;

/** `ZoneEventKind::Meditation`: `value` 1 sat down, 0 got up. */
const ZEV_MEDITATION = 27;

/** How far from the hero a cutscene's camera goes: beyond it the world around may not be built. */
const FOCUS_RANGE = 30;

/** `ZoneEventKind` codes (rb_sim_world::zone::ZoneEventKind). */
const ZEV_TELEGRAPH = 0;
const ZEV_DAMAGE = 1;
const ZEV_MISS = 2;
/** A Miss event's `value` with `EFLAG_TO_MONSTER`: `other`, a charger, ended its run winded. */
const MISS_WINDED = 2;
const ZEV_MONSTER_DIED = 3;
const ZEV_XP = 5;
const ZEV_LEVEL_UP = 6;
const ZEV_AVATAR_DIED = 7;
const ZEV_AVATAR_RESPAWNED = 8;
const ZEV_SPECIAL = 11;
const ZEV_QUEST = 29;
const ZEV_TRANSFER_REFUSED = 30;
const ZEV_SKILL_CAST = 32;
const ZEV_EVADE = 33;
const ZEV_TONIC = 34;
/** The hero took a drop, and a drop was refused for a full bag (`ZoneEventKind::{Pickup, BagFull}`). */
const ZEV_PICKUP = 17;
const ZEV_BAG_FULL = 18;
/** A drop's payload kinds (its action word): gold and a piece of gear. */
const DROP_GOLD = 0;
const DROP_ITEM = 1;
const ZEV_BLAST = 35;
/** A Blast's `flags` bit for a written Word going off (`blast_flags::WORD`). */
const BLAST_WORD = 1;
const ZEV_CHAIN = 36;
/** Tamer companions (`ZoneEventKind::Pet*`); `other` (`actor` for a mend) is the companion's wire id. */
const ZEV_PET_SUMMONED = 42;
const ZEV_PET_HURT = 43;
const ZEV_PET_FELL = 44;
const ZEV_PET_MEND = 45;
const ZEV_TYPING = 47;
/** A paid waystone jump of our hero: `flags` its step (`zones::recall`: 0 cancelled, 1 started, 2 done). */
const ZEV_RECALL = 48;
/**
 * Our hero stands still in a dungeon door or an event's gate (`zones::door_wait`): `flags` 1 (door) or 2 (event) it
 * goes in after `value` ms, 0 (door) or 3 (event) cancelled.
 */
const ZEV_DOOR_WAIT = 49;
/** A mark of an avatar lies on the ground, or is gone (`placed`, branch-fx.ts). */
const ZEV_PLACED = 50;
/** A returning missile turned (`ZoneEventKind::TurnedBack`): from the event's place to `a, b` in `value` ms. */
const ZEV_TURNED_BACK = 52;
/** What the companions' drawing needs (`ZoneEventKind::PackSign`): tamer-fx.ts. */
const ZEV_PACK_SIGN = 53;
/** A step of a Scraper's hunt (`ZoneEventKind::Hunt`; mmo.md §11.9): `scrapers.ts`. */
const ZEV_HUNT = 54;
/** The half length of the drawn missile on its way back (m), and its height over the ground, an event's own. */
const BACK_HALF = 0.65;
const BACK_UP = 1.1;

/**
 * `ZoneStats.close` codes after which a reconnect would not help (mmo.md §9.5): a protocol error, a client
 * the server no longer speaks to (reject `ProtoMismatch`, `FingerprintMismatch`), and the kicks `Replaced`
 * (the hero went into the world from another tab), `Protocol` and `Banned`. Every other close is the network.
 */
const FINAL_CLOSES: readonly number[] = [1, 100, 101, 201, 203, 208];
function finalClose(code: number): boolean {
  return FINAL_CLOSES.includes(code);
}

/** `event_flags` bits. */
const EFLAG_FROM_MONSTER = 1 << 0;
const EFLAG_TO_MONSTER = 1 << 1;
const EFLAG_CRIT = 1 << 2;
const EFLAG_DOT = 1 << 3;
const EFLAG_QUIET = 1 << 5;
const EFLAG_BY_COMPANION = 1 << 6;

/** The effect recipe of every skill and fork, by number (`skill * 3 + fork`). */
const SKILL_FX_TABLE = skillFxIndex(content.SKILL_KEYS, content.SKILL_INFO);
if (import.meta.env.VITE_DEBUG_TOOLS === '1') {
  checkSkillFxBudget(content.SKILL_KEYS, SKILL_FX_TABLE, (i) => story.SKILLS[i]?.category ?? '');
}

/** A click on a quest prop reaches this far past its spot's range; one on the ground this far from the spot. */
const PROP_REACH = 1.2;
const SPOT_REACH = 1.5;
/** A walk to a quest object stops this far inside its range, so the server's check passes. */
const USE_MARGIN = 0.3;
/** Metres from a click-to-move goal at which the hero counts as arrived. */
const GOAL_REACHED = 0.5;
const SLOT_KEY_LABELS = ['1', '2', '3', '4', '5', '6', 'R', 'F'] as const;
/** Town folk tracked at once for talking, plates and the guide arrow. */
const NPCS_SEEN = 64;
type PanelKey = 'bag' | 'character' | 'skills' | 'journal';
/** Where Tab keeps its browser meaning (moving the focus): the sheets, dialogues and menus. */
const TAB_KEEPS = '.panel, .mmo-panel, .scrim, #panels, #menu-sheet, [role=dialog]';
const PANEL_KEYS: Record<string, PanelKey> = { KeyI: 'bag', KeyC: 'character', KeyK: 'skills', KeyJ: 'journal' };

/** A key pressed while writing (chat, a name, a price): the game's shortcuts leave it alone. */
export function typingIn(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLInputElement ||
    target instanceof HTMLTextAreaElement ||
    target instanceof HTMLSelectElement ||
    (target instanceof HTMLElement && target.isContentEditable)
  );
}
const f32Scratch = new Float32Array(1);
const u32Scratch = new Uint32Array(f32Scratch.buffer);

function bitsToF32(bits: number): number {
  u32Scratch[0] = bits >>> 0;
  return f32Scratch[0] as number;
}

function damp(a: number, b: number, rate: number, dt: number): number {
  return a + (b - a) * (1 - Math.exp(-rate * dt));
}

function dampAngle(a: number, b: number, rate: number, dt: number): number {
  let d = (b - a) % TAU;
  if (d > Math.PI) d -= TAU;
  if (d < -Math.PI) d += TAU;
  return a + d * (1 - Math.exp(-rate * dt));
}

/** Wraps `PencilView` as an `@repo/engine` `RendererAdapter`. */
class PencilRendererAdapter implements RendererAdapter {
  private readonly view: PencilView;
  private readonly scene: PencilScene;
  private dtSec = 1 / 60;
  /** Runs just before each frame is drawn, in the same task (the paper doll's picture, `PencilView.portrait`). */
  beforeDraw: (() => void) | null = null;

  constructor(view: PencilView, scene: PencilScene) {
    this.view = view;
    this.scene = scene;
  }

  setFrameDt(dtSec: number): void {
    this.dtSec = dtSec;
  }

  async init(): Promise<void> {}

  applyStatic(): void {}

  draw(): void {
    this.beforeDraw?.();
    this.view.render(this.scene, this.dtSec);
  }

  resize(w: number, h: number, dpr: number): void {
    this.view.resize(w, h, dpr);
  }

  setCamera(): void {}

  viewRect(out: ViewRect): void {
    const p = this.scene.player;
    out.cx = p.x;
    out.cy = -p.z;
    out.halfW = 54;
    out.halfH = 54;
  }

  screenToWorld(sx: number, sy: number, out: Float32Array): boolean {
    const hit = this.view.pickGround(sx, sy);
    if (!hit) return false;
    out[0] = hit.x;
    out[1] = -hit.z;
    return true;
  }

  stats(out: RenderStats): void {
    out.drawCalls = 0;
    out.triangles = 0;
    out.uploadMs = 0;
    out.backend = 'webgl2';
  }

  dispose(): void {}
}

export interface MmoZoneOptions {
  canvas: HTMLCanvasElement;
  view: PencilView;
  plates: Plates;
  plateRoot: HTMLElement;
  social: Social;
  economy: Economy;
  endgame: Endgame;
  quests: Quests;
  /** Auto-walk to quests and the map pin (client spec §9.6). */
  walk: AutoWalk;
  pets: Pets;
  companion: Companion;
  content: ContentText;
  ticket: ZoneTicket;
  heroName: string;
  heroClass: string;
  /** The frame-rate cap to start at (`frame-rate.ts`); `MmoZoneHandle.setFrameRate` changes it. */
  frameRate: number;
  /** Health bars over heroes, own included (`MmoZoneHandle.setHealthBars` changes it). */
  healthBars: boolean;
  /** The Settings switch "Screen shake and hit pause" (`MmoZoneHandle.setImpactMotion` changes it). */
  impactMotion: boolean;
  /** Our own hero's health bar whatever `healthBars` says (`MmoZoneHandle.setOwnBar` changes it). */
  ownBar: boolean;
  /** Settings > Hide Scrapers' taunts (mmo.md §11.9; `MmoZoneHandle.setHideScraperTaunts` changes it). */
  hideScraperTaunts: boolean;
  onDeadChange(dead: boolean): void;
  onTransfer(tr: ZoneTransferInfo): void;
  /**
   * The zone socket is gone with no transfer (mmo.md §9.5), once per loss. `final`: the server meant it
   * (another tab took the hero, a ban, a client too old), so a reconnect would not help.
   */
  /** `version`: the node refused this client for a version reason (`versionClose`). */
  onLost(final: boolean, version: boolean): void;
  /** The zone runs: at the start and again after each `reconnect`. */
  onBack(): void;
  onToggleMenu(): void;
  /** M: opens or closes the zone map. */
  onToggleMap(): void;
  /** Escape: closes the zone map when it is open (true), before anything else. */
  onCloseMap(): boolean;
  onFatal(err: EngineFatal): void;
  /** Each frame's time since the last one (ms), for the performance report (`perf-report.ts`). Allocates nothing. */
  onFrameTime?(ms: number): void;
  /** Counts what a player feels as a hitch, for the same report. */
  hitches: HitchCauses;
}

/** Party members the zone map shows (`zone-map.tsx`). */
export const MAP_PARTY = 8;

/** What the zone map reads each frame, written in place by the zone loop (no allocation). */
export interface MapFrame {
  x: number;
  z: number;
  /** The hero's facing, `PencilEntity.yaw`: 0 faces +z. */
  yaw: number;
  /** Party members in view: world x, z pairs and names, `partyN` of them. */
  party: Float32Array;
  partyNames: string[];
  partyN: number;
  /** Bumped by every frame that wrote it. */
  frame: number;
  /** A dungeon's way out (`ZoneGround`), or `null`. */
  exit: { x: number; z: number } | null;
  /** This zone is in an ink flood (mmo.md §14.11), and the chests not opened yet. */
  flooded: boolean;
  chests: readonly { x: number; z: number }[];
}

export interface MmoZoneHandle {
  respawn(): void;
  /** The zone map's teleport to the attuned waystone of zone `ow:<zx>:<zz>` (§7.1); stops an auto-walk, which
   *  would break the channel. */
  travel(zx: number, zz: number): void;
  /** Caps the frames drawn a second (0: every display refresh), `Engine.setFrameRate`. */
  setFrameRate(fps: number): void;
  /** Settings > Health bars over heroes (issue 110). */
  setHealthBars(on: boolean): void;
  /** Camera shake and hit pause, on or off. */
  setImpactMotion(on: boolean): void;
  /** The touch HUD without its player frame: our own health bar always shows over the hero (client.md §9.5). */
  setOwnBar(on: boolean): void;
  /** Settings > Hide Scrapers' taunts: what a Scraper says nearby (mmo.md §11.9). */
  setHideScraperTaunts(on: boolean): void;
  useSlot(i: number): void;
  /** Points at bar slot `i` for a moment: the hook for a combo or upgrade proc. The server sends no proc event yet,
   *  so nothing calls it. */
  procSlot(i: number): void;
  /** The touch Attack button: the target or the nearest foe, never a talk (client.md §9.5). */
  attack(): boolean;
  /** Tab (1) and Shift+Tab (-1), and the touch "next target" button: the next foe on the screen. */
  cycleTarget(dir: 1 | -1): boolean;
  /** Drops the target (the touch target frame's ✕). */
  clearTarget(): void;
  /** Space and the touch Evade button. */
  evade(): void;
  /** A finger's tap at a page point (the stick passes on a quick tap on the ground under it). */
  tapAt(clientX: number, clientY: number): void;
  layout(): void;
  dispose(): void;
  /** What E does: talks to the NPC in reach or uses what a quest asks for. True when there was one. */
  interact(): boolean;
  /** Where the hero stands (world x, z). */
  where(): { x: number; z: number };
  /**
   * The new zone is in view: the hero has been in a frame, on the zone's own ground (outside the overworld that ground
   * comes after the welcome; until then the overworld's would be drawn).
   */
  inView(): boolean;
  /** In view, with the ground around the hero built. */
  onScreen(): boolean;
  /** The hero and the party, for the zone map; updated in place each frame. */
  readonly mapFrame: MapFrame;
  /**
   * Joins the same zone instance again on a new socket with a fresh ticket after `onLost` (mmo.md §9.5).
   * False when `next` is for another instance or server: the caller starts the zone afresh.
   */
  reconnect(next: ZoneTicket): boolean;
  /** The debug kit's view into the zone (`docs/debug-kit.md`). Only set in a `VITE_DEBUG_TOOLS=1` build. */
  debug?: ZoneDebugHooks;
}

/** One entity in view, for the debug overlay and headless runs. */
export interface DebugEntity {
  /** The wire id (slot). */
  slot: number;
  gen: number;
  kind: string;
  name: string;
  /** NPC def id, or -1. */
  def: number;
  /** NPC or monster content key (`bram`, `inkblot`), or ''. NPCs carry no wire name. */
  key: string;
  /** NPC role, or -1. */
  role: number;
  /** The figure it is drawn as (a monster row's `archetype`: `inkwell` is the world boss of the spill basin). */
  archetype: string;
  /** Its action (`zaction`, or a pose the client gave it) and how far along it is (0 to 1). */
  action: number;
  actionT: number;
  x: number;
  z: number;
  /** Where the figure is drawn, in CSS pixels (-1 behind the camera): a headless run clicks it there. */
  sx: number;
  sy: number;
}

/** What a debug-kit build adds to a zone handle. */
export interface ZoneDebugHooks {
  probe(): Record<string, unknown>;
  /** Sends a raw zone action. */
  send(action: ZoneAction): void;
  /** The same as clicking the town folk in `slot`. */
  touch(slot: number): void;
  /** The same as pressing E. */
  interact(): boolean;
  /** What the quest panels hold now: slots, journal, dialogue, marks, prompt. */
  quests(): object;
  moveTo(x: number, z: number): void;
  where(): { x: number; z: number };
  /** Writes the drawn hero's x and z, the camera's x and z (what it looks at), the corrections and the tick (`__debug.pose`). */
  pose(out: Float64Array): void;
  /** A world point `y` above the ground at (x, z) in client pixels; -1 when it is off screen (flows tap with it). */
  screenAt(x: number, z: number, y: number): { sx: number; sy: number };
  /** Targets the entity in `slot`; false when it is not in view. */
  target(slot: number, pursue: boolean): boolean;
  entities(): DebugEntity[];
  tick(): number;
  targetSlot(): number;
  /** Plays zone events as if the server had sent them (`__debug.zoneEvents`): `ZONE_EVENT_WORDS` words each. */
  events(words: Uint32Array, count: number): void;
  /** Draws a tally without the server (`__debug.tally`): the words after `ZONE_OWNER.TALLY`; null gives it back. */
  tally(words: Uint32Array | null): void;
  /**
   * Draws `n` extra figures walking around (x, z), client only: avatars of every class with tamer pets beside
   * every third one; `geared` dresses the avatars in the hero's worn gear. A render-performance tool
   * (`__debug.crowd`); 0 removes them.
   */
  crowd(n: number, x: number, z: number, geared: boolean): number;
  /** Holds the drawn hour of the day at `hour` (0 to 24) for pictures; a negative hour follows the clock again. */
  pinHour(hour: number): void;
  /** A network fault on the zone socket for `ms` (`__debug.net`, docs/debug-kit.md). */
  netFault(op: NetFaultOp, ms: number): void;
}

export async function startMmoZone(opts: MmoZoneOptions): Promise<MmoZoneHandle> {
  const { canvas, view, plates, content: contentText, ticket, social, economy, endgame, quests, walk } = opts;
  const avatarPlates = new AvatarPlates(view, opts.plateRoot, contentText['tag.scraper.name'] ?? '');
  avatarPlates.bars = opts.healthBars;
  avatarPlates.ownBar = opts.ownBar;
  view.impactMotion = opts.impactMotion;
  const bubbles = new ChatBubbles(view, opts.plateRoot);
  const mapFrame: MapFrame = {
    x: 0,
    z: 0,
    yaw: 0,
    party: new Float32Array(MAP_PARTY * 2),
    partyNames: Array.from({ length: MAP_PARTY }, () => ''),
    partyN: 0,
    frame: 0,
    exit: null,
    flooded: false,
    chests: endgame.flood.blips,
  };
  const ui = document.getElementById('ui') ?? opts.plateRoot;
  // The guide arrow walks the hero to the goal it points at.
  const questMarks = new QuestMarks(
    view,
    opts.plateRoot,
    ui,
    quests,
    contentText,
    () => {
      if (quests.goal && !dead) opts.walk.goMark(quests.goal);
    },
    t('walk.arrow'),
  );
  const npcs: NpcSeen[] = Array.from({ length: NPCS_SEEN }, () => ({ slot: 0, def: -1, x: 0, z: 0 }));
  /** The point a cutscene beat looks at (rewritten in place). */
  const focus = { x: 0, z: 0 };
  let watching = false;
  /** Places the minimap again; set once the layout exists. */
  let mapLayout = (): void => {};
  let npcCount = 0;
  const ground = (x: number, z: number): number => view.world.surface(x, z);
  const questGlow = new QuestGlow(view.fx, quests, storyZone(ticket.zone.key), ground);
  // The look of every monster row, built once: a monster draws from the generated `MONSTER_LOOK` (variety.md).
  const monsterLooks: CreatureLook[] = content.MONSTER_LOOK.map((row, i) =>
    creatureFromRow(content.MONSTER_KEYS[i] ?? 'sproutling', row as MonsterLookRow),
  );
  const monsterLookOf = (def: number): CreatureLook => monsterLooks[def] ?? CREATURES.sproutling!;
  // Every monster row's name, built once (a new language reloads the page). The wire names no monster, and several
  // rows share one look, so the name goes by row.
  const monsterNames: string[] = content.MONSTER_KEYS.map((key) => contentText[`monster.${key}.name`] ?? key);
  const petNames: string[] = content.PET_KEYS.map((key) => contentText[`pet.${key}.name`] ?? key);
  endgame.useText(contentText);
  const N = C.ZONE_INSTANCE_CAP;
  const slots: (PencilEntity | null)[] = new Array(N).fill(null);
  const slotGen = new Int16Array(N).fill(-1);
  const infoReqGen = new Int16Array(N).fill(-1);
  const slotNames: string[] = new Array(N).fill('');
  const slotValues = new Uint32Array(N);
  const slotDefs = new Int32Array(N).fill(-1);
  // A generated site's NPC (no content row, `def` 0 on the wire): its `SiteNpcRole` index from the info's rank,
  // else -1. Its def stays -1, so no quest, mark or dialogue of content NPC 0 attaches to it.
  const slotSite = new Int8Array(N).fill(-1);
  const slotLevels = new Uint8Array(N);
  // Worn gear and item drops (docs/content/variety.md): the appearance word last seen of each slot, the outfit
  // outfit row of an avatar, and the look row and rarity class of an item drop (-1: not an item).
  const slotKind = new Uint8Array(N);
  // The figure each slot was last dressed as: a new one is dressed again.
  const slotEntity: (PencilEntity | null)[] = new Array(N).fill(null);
  const slotLook = new Uint32Array(N);
  /** The class of the avatar in each slot, from its figure's def. */
  const slotClass = new Int8Array(N).fill(-1);
  const slotOutfit = new Uint8Array(N);
  // An avatar's face and hair style (`EntityInfo.affix_mask`): only the info carries it, not the frame.
  const slotAffix = new Uint8Array(N);
  const slotDropRow = new Int16Array(N).fill(-1);
  const slotDropClass = new Uint8Array(N);
  const gearWords = new Uint16Array(GEAR_PIECES);
  const infoAskedAt = new Float64Array(N);
  const impact = new ZoneImpact(view, plates, slots, slotKind);
  // The lines of tethers (mmo.md §15.14): told by events, drawn from the slots' figures each frame.
  const tethers = new ZoneTethers(slots, slotGen, view.tethers);
  const moves = new MonsterMoves(view.fx, view.world, N);
  moves.hornedWarden.onInkBurn = (x, z, seconds) => sound.hazard(x, z, seconds);
  const dropLabels = new DropLabels(view, opts.plateRoot, contentText, N, opts.heroClass);
  const activeEntities: PencilEntity[] = [];
  /** Bodies the sim has let go of before their end was over (strike-moves.ts): nobody's slot, drawn and nothing else. */
  const bodies: (PencilEntity | null)[] = new Array(BODIES).fill(null);
  const bodyDead = new Float32Array(BODIES);
  /** The live, hittable monsters in view this frame: what a skill key, Tab and the touch Attack pick from. */
  const foes = new Foes(N);
  /** The other live players in view this frame and not in the party, with their zone flags (`hostile` reads them). */
  const rivals = new Foes(N);
  /** Scratch lists the pickers fill at input rate: the hostile players, and Tab's monsters and hostile players. */
  const hostiles = new Foes(N);
  const tabList = new Foes(N * 2);
  /** The Scrapers (mmo.md §11.9): which avatars are ones, and which of them hunt the hero (`scrapers.ts`). */
  const scrapers = new Scrapers(N);
  scrapers.hideTalk = opts.hideScraperTaunts;
  /** What they put on the screen: the words of a hunt and its blips on the minimap (`scrapers-ui.tsx`). */
  const scraperHud = new ScraperHud(scrapers, {
    content: contentText,
    line: (text) => social.announce(text),
    toast: showToast,
  });
  /** The statuses of each slot's figure this frame (`ZEntity.status`, the first 16 status rows). */
  const slotStatus = new Uint16Array(N);
  /** The own avatar's zone flags this frame. */
  let ownZFlags = 0;
  const entityToSlot = new Map<PencilEntity, number>();
  // Debug-kit figures (`crowd()`): only a VITE_DEBUG_TOOLS build ever fills it.
  const debugCrowd: PencilEntity[] = [];
  let fakeTally: Uint32Array | null = null;
  let lastOwner: Uint32Array | null = null;
  let crowdX = 0;
  let crowdZ = 0;
  // Debug kit (`pinHour()`): a fixed hour of the day, or -1 for the world clock.
  let pinnedHour = -1;

  const ownFallback = makeEntity('player', 'humanoid');
  const scene: PencilScene = {
    entities: activeEntities,
    player: ownFallback,
    target: null,
    hour: worldHour(Date.now()),
    time: 0,
    hurt: 0,
    fade: 0,
    paused: false,
    marks: quests.minimap,
  };

  let fadeGoal = 1;
  // Filled for every cast, so drawing one allocates nothing.
  const castFx = newSkillCastFx();
  let ownId = 0;
  let targetSlot = -1;
  /** The scene time until which a hit given or taken keeps the hero in a fight (`FIGHT_S`). */
  let fightUntil = 0;
  let targetGen = 0;
  let dead = false;
  let currentTick = 0;
  let serverTickHz: number = ZONE_MODE_HZ[ticket.zone.key] ?? 20;
  let welcomeDayMs = 0;
  // The dungeon zones draw their own ground, not the overworld's.
  const zoneGround = new ZoneGround(view, (at) => {
    scene.exit = at;
    mapFrame.exit = at;
  });
  // Added to `performance.now()` it gives ms into the world day.
  let dayOffset = (Date.now() % WORLD_DAY_MS) - performance.now() + WORLD_DAY_MS;
  let netState: NetInfo['state'] = NetState.Idle;
  let netClose = 0;
  // Remote entities' render delay, snapshot jitter and samples past the newest snapshot (debug overlay).
  let interpUs = 0;
  let snapJitterUs = 0;
  let lateSamples = 0;
  let heldSamples = 0;
  /** The own hero's prediction, for the debug probe. */
  let corrections = 0;
  let rttUs = 0;
  let leadUs = 0;
  let moveSpeed = 0;
  let transferHandled = false;
  // The reconnect (mmo.md §9.5): `lostTold` once `onLost` went out for this socket; `fresh` from a
  // `reconnect` until the first word of the new socket (the old one's last words still arrive); `backDue` until the
  // zone runs again.
  let lostTold = false;
  let fresh = false;
  let backDue = true;
  /** The hero has been in a frame of this zone (the mark a trace of a zone change ends at). */
  let heroSeen = false;
  const barSkills = new Int32Array(SLOT_COUNT).fill(-1);
  const barReady = new Uint32Array(SLOT_COUNT);
  const barCd = new SlotCooldowns();
  let costsOf: readonly number[] | null = null;
  let costsBar = '';
  const costly = new Uint8Array(6);
  const firedUntil = new Float32Array(SLOT_COUNT);
  const readyUntil = new Float32Array(SLOT_COUNT);
  const procUntil = new Float32Array(SLOT_COUNT);
  let lastSlotsBuilt = '';
  const decoder = new TextDecoder();
  const nameBytes = new Uint8Array(24);
  const plateActors: never[] = [];

  const sound = new ZoneAudio({ view, zoneKey: ticket.zone.key, slots, heroClass: opts.heroClass });
  const resourceBar = new ResourceBar(opts.heroClass, contentText);
  const resourceFx = new ResourceFx(opts.heroClass);
  /**
   * A player the hero may be hurt by, as far as the client can tell. A Scraper hunting the hero is one in Peace too
   * (`hostile`), so the class marks draw its lines as a foe's.
   */
  const rivalFoe = (slot: number): boolean => {
    const at = rivals.indexOf(slot);
    if (at < 0) return false;
    // Orange and red names hurt whoever is in the open, in Peace too.
    const named = ((rivals.flags[at] as number) & (ZFLAG_AGGRESSOR | ZFLAG_RED_NAME)) !== 0;
    return (named && ((rivals.flags[at] as number) & ZFLAG_SAFE) === 0) || hostile(at);
  };
  const branchFx = new BranchFx({
    view,
    slots,
    enemy: rivalFoe,
    name: (slot) => slotNames[slot] ?? '',
    collected: (x, y, z, n) =>
      plates.float(null, x, y, z, t('zone.float.collected', { n }), n >= 5 ? 'crit debt' : 'debt'),
    get doses() {
      return striderFx.doses;
    },
    cue: (name, x, z, mine, weight) => sound.branch(name, x, z, mine, weight),
  });
  const striderRow = content.CLASS_KEYS.indexOf('strider');
  const striderFx: StriderFx = new StriderFx({
    view,
    slots,
    whose: (slot) => (slot === ownId ? LINE_OWN : branchFx.isFoe(slot) ? LINE_FOE : LINE_OTHER),
    strider: (slot) => (slot === ownId ? opts.heroClass === 'strider' : slotClass[slot] === striderRow),
    target: () => targetSlot,
    foes,
    rivals,
    cue: (name, x, z, mine, weight) => sound.branch(name, x, z, mine, weight),
  });
  /** Each avatar's life, 0 to 1, as last seen in a frame. */
  const avatarLife = new Float32Array(N).fill(1);
  const glossFx = new GlossFx(
    {
      view,
      slots,
      page: resourceFx,
      enemy: (slot) => branchFx.isFoe(slot),
      party: (slot) => partySlots[slot] === true,
      life: (slot) => avatarLife[slot] ?? 1,
      name: (slot) => slotNames[slot] ?? '',
      venom: (slot) => striderFx.doses.writtenBy(slot),
      float: (x, y, z, text, cls) => plates.float(null, x, y, z, text, cls),
      cue: (name, x, z, mine, weight) => sound.branch(name, x, z, mine, weight),
    },
    opts.heroClass,
  );
  const tamerFx = new TamerFx({
    view,
    slots,
    gens: slotGen,
    tethers,
    enemy: (slot) => branchFx.isFoe(slot),
    party: (slot) => partySlots[slot] === true,
    float: (x, y, z, text, cls) => plates.float(null, x, y, z, text, cls),
    cue: (name, x, z, mine, weight) => sound.branch(name, x, z, mine, weight),
  });
  const emberFx = new EmberFx(
    {
      view,
      slots,
      foes,
      bar: barSkills,
      enemy: rivalFoe,
      status: (slot) => slotStatus[slot] ?? 0,
      cue: (name, x, z, mine, weight) => sound.branch(name, x, z, mine, weight),
    },
    opts.heroClass,
  );
  const openings = new OpeningSigns(view, slots, {
    draw: (fx, hero, time) => {
      resourceFx.draw(fx, hero, time);
      branchFx.draw(hero, time);
      emberFx.draw(hero, time);
      glossFx.draw(hero, time);
      tamerFx.draw(hero, time);
      striderFx.draw(hero, time);
    },
  });
  view.heldMarks = openings;
  const petsSeen = new PetSightings(slots, slotValues);
  view.fx.casts.companions = petsSeen.collect;
  const rammer: PencilEntity[] = [];
  /** A ram (mmo.md §15.17): the lane of the first companion of `actor`, told before it charges and run with it. */
  const ramTell = (
    actor: number,
    skill: number,
    aimAt: PencilEntity | null,
    x: number,
    z: number,
    windup: number,
  ): void => {
    rammer.length = 0;
    if (petsSeen.collect(actor, rammer, 1) === 0) return;
    const lane = ramLane(skill);
    view.fx.warns.rush(
      view.fx,
      actor,
      rammer[0] as PencilEntity,
      aimAt,
      x,
      z,
      lane.length,
      lane.half,
      Math.max(windup, RAM_TELL_S),
      lane.length / lane.speed,
      // A rival's ram that may hurt is a warning like any other.
      actor === ownId || !canHurt(actor),
    );
  };
  /** Which avatar slots are the player's party: their casts are drawn in full however far (skill-effects.md §6.3). */
  const partySlots: boolean[] = [];
  const adapter = new PencilRendererAdapter(view, scene);
  // The bag's paper doll: a picture of the own hero, standing still, when the doll asks (doll-portrait.ts).
  const dollFigure = makeEntity('player', 'humanoid');
  adapter.beforeDraw = () => {
    const out = dollDue();
    const p = scene.player;
    if (!out || p === ownFallback) return;
    const d = dollFigure;
    d.x = p.x;
    d.y = p.y;
    d.z = p.z;
    d.yaw = p.yaw;
    d.scale = p.scale;
    d.height = p.height;
    d.seed = p.seed;
    d.colors = p.colors;
    d.extra = p.extra;
    d.face = p.face;
    d.gear = p.gear;
    d.outfit = p.outfit;
    d.hairStyle = p.hairStyle;
    d.cloak = p.cloak;
    d.tint = p.tint;
    d.shade = p.shade;
    d.meshLevel = p.meshLevel;
    d.pose[3] = -1;
    if (view.portrait(scene, d, out, dollTurn(), dollPaper())) dollPainted();
  };
  const zoneMode = ticket.zone.key.split(':')[0] ?? 'zone';
  const tickHz = ZONE_MODE_HZ[zoneMode] ?? 20;

  let engine: Engine | null = null;

  const ensureSlotEntity = (slot: number, kind: number, archDef: number): PencilEntity => {
    let e = slots[slot];
    let pKind: PencilEntity['kind'] = 'monster';
    let archetype = 'sproutling';
    if (kind === 6) {
      pKind = 'player';
      archetype = 'humanoid';
    } else if (kind === 8) {
      pKind = 'npc';
      archetype = 'humanoid';
    } else if (kind === 9) {
      pKind = 'drop';
      archetype = (slotDropRow[slot] as number) >= 0 ? 'gear_item' : 'drop';
    } else if (kind === 10 || kind === 11) {
      pKind = 'missile';
      archetype = 'arrow';
    } else if (kind === KIND_PET && archDef >= STORY_COMPANION) {
      pKind = 'npc';
      archetype = 'humanoid';
    } else if (kind === KIND_PET) {
      // A tamer companion: its archetype is its `pets.json` key (pet-archetypes.js).
      archetype = content.PET_KEYS[archDef] ?? 'blotmastiff';
    } else {
      archetype = monsterLookOf(archDef).archetype;
    }
    if (!e || e.kind !== pKind || e.archetype !== archetype) {
      if (e) entityToSlot.delete(e);
      e = makeEntity(pKind, archetype);
      slots[slot] = e;
      entityToSlot.set(e, slot);
    }
    return e;
  };

  /** Slot `slot` goes to somebody else or out of view: the figure in it, if it is in the middle of its end, is kept. */
  const keepBody = (slot: number): void => {
    const e = slots[slot];
    const since = moves.deadFor(slot);
    if (!e || since < 0) return;
    const free = bodies.indexOf(null);
    if (free >= 0) {
      bodies[free] = e;
      bodyDead[free] = since;
      entityToSlot.delete(e);
      slots[slot] = null;
      slotEntity[slot] = null;
    }
    moves.forget(slot);
  };

  const applyLookAndColors = (
    e: PencilEntity,
    kind: number,
    def: number,
    rank: number,
    look: number,
    affix: number,
  ): void => {
    if (kind === 6) {
      applyHeroLook(e, def, look, rank, affix);
    } else if (kind === 7) {
      const cr = monsterLookOf(def);
      e.colors = cr.pencils;
      e.scale = cr.scale * (rank === 2 ? 1.55 : rank === 1 ? 1.28 : 1);
      e.height = cr.height;
      e.radius = cr.radius;
      e.glow = cr.glow;
      e.rank = rank;
    } else if (kind === 8) {
      applyNpcLook(e, def, rank);
    } else if (kind === KIND_PET && def >= STORY_COMPANION) {
      applyNpcLook(e, content.NPC.corvin, CONTENT_NPC);
    } else if (kind === KIND_PET) {
      applyPetLook(e, def);
    } else if (kind === 10 || kind === 11) {
      const elemCol = ELEMENT_FX[def % ELEMENT_FX.length] ?? FX_COLORS.WHITE;
      e.colors[0] = elemCol;
      e.colors[1] = elemCol;
      e.colors[2] = elemCol;
      e.scale = kind === 11 ? 1.5 : 1.1;
      e.lift = 0.65;
    }
  };

  const buildHotbar = (): void => {
    const key = `${barSkills[0]},${barSkills[1]},${barSkills[2]},${barSkills[3]},${barSkills[4]},${barSkills[5]}`;
    if (key === lastSlotsBuilt) return;
    lastSlotsBuilt = key;
    const defs: SlotDef[] = [];
    for (let i = 0; i < 6; i++) {
      const sid = barSkills[i] ?? -1;
      if (sid >= 0 && sid < content.SKILL_KEYS.length) {
        const sk = content.SKILL_KEYS[sid]!;
        const title = barName(sid, contentText[`skill.${sk}.name`] ?? sk);
        defs.push({
          key: SLOT_KEY_LABELS[i] ?? String(i + 1),
          title,
          icon: barIcon(sid),
          locked: false,
        });
      } else {
        defs.push({
          key: SLOT_KEY_LABELS[i] ?? String(i + 1),
          title: t('demo.toast.notLearned'),
          icon: glyph('slash', ELEMENT_PENCIL.physical),
          locked: true,
        });
      }
    }
    defs.push({
      key: 'R',
      title: t('mmo.slot.healTonic'),
      icon: glyph('flask', '#c63e3a'),
      locked: false,
    });
    defs.push({
      key: 'F',
      title: t('mmo.slot.manaTonic'),
      icon: glyph('flask', '#4f86b4'),
      locked: false,
    });
    hud.slots.value = defs;
  };

  /** What a closed-in pack drains a second, worked out with the costs. */
  let fanPerSecond = 0;
  /** Per roster entry the `PET_KEYS` row of its live companion, -1 for none. */
  const petsOut = new Int32Array(PET_ENTRIES);

  /** The badges of the companion orders on the bar (mmo.md §15.17): read every frame, written when they change. */
  const slotTags = (): void => {
    const pets = opts.pets;
    for (let i = 0; i < PET_ENTRIES; i++) {
      const f = pets.frames[i];
      petsOut[i] = f && f.hp.peek() > 0 && f.back.peek() === 0 ? f.pet.peek() : -1;
    }
    const roster = economy.roster.peek();
    for (let i = 0; i < 6; i++) {
      const skill = barSkills[i] ?? -1;
      let tag: SlotTag = SLOT_TAG_NONE;
      if (skill >= 0 && isFanSkill(skill)) tag = fanTag(pets.stance.peek());
      else if (skill >= 0 && isSketchSkill(skill)) {
        tag = sketchTag(skill, roster, petsOut, pets.slots.peek(), pets.great.peek());
      }
      (hud.tag[i] as (typeof hud.tag)[number]).value = tag;
    }
  };

  /** What each skill slot asks of the resource (its cost, or a spender's least) and whether it is there. The costs are worked out again only when the bar or
   *  the tree changes; gear that changes a cost is not counted (the server decides). */
  const slotCosts = (res: number): void => {
    const ranks = economy.tree.peek();
    if (ranks !== costsOf || costsBar !== lastSlotsBuilt) {
      costsOf = ranks;
      costsBar = lastSlotsBuilt;
      const tree = story.SKILL_TREES[economy.classRow] ?? [];
      for (let i = 0; i < 6; i++) {
        const skill = barSkills[i] ?? -1;
        const needs = skill < 0 ? null : learnedNeeds(tree, ranks, skill);
        (hud.cost[i] as (typeof hud.cost)[number]).value = needs ? Math.max(needs.cost, needs.min) : 0;
      }
      fanPerSecond = fanDrain(tree, ranks, barSkills);
    }
    for (let i = 0; i < 6; i++) {
      // The shown resource is rounded: within half a point the server decides.
      costly[i] = (hud.cost[i]?.peek() ?? 0) > res + 0.5 ? 1 : 0;
      dim(i);
    }
  };

  /** A slot is dimmed when its skill costs more than there is, or would do nothing now. */
  const dim = (i: number): void => {
    (hud.dry[i] as (typeof hud.dry)[number]).value = costly[i] === 1 || emberFx.blocked(barSkills[i] ?? -1);
  };

  const onZoneOwner = (w: Uint32Array): void => {
    currentTick = w[ZONE_OWNER.TICK] ?? 0;
    social.onOwner(w);
    economy.setGold(w[ZONE_OWNER.GOLD] ?? 0);
    endgame.onOwner(w, serverTickHz);
    opts.pets.onOwner(w, currentTick, serverTickHz);
    opts.companion.onOwner(w, currentTick, serverTickHz);
    moveSpeed = bitsToF32(w[ZONE_OWNER.MOVE_SPEED_F] ?? 0);
    const hp = Math.max(0, Math.round(bitsToF32(w[ZONE_OWNER.HP_F] ?? 0)));
    const maxHp = Math.max(1, Math.round(bitsToF32(w[ZONE_OWNER.MAX_HP_F] ?? 1)));
    const res = Math.max(0, Math.round(bitsToF32(w[ZONE_OWNER.RESOURCE_F] ?? 0)));
    const maxRes = Math.max(1, Math.round(bitsToF32(w[ZONE_OWNER.MAX_RESOURCE_F] ?? 1)));
    const gold = w[ZONE_OWNER.GOLD] ?? 0;
    const xp = w[ZONE_OWNER.XP] ?? 0;
    const level = Math.max(1, w[ZONE_OWNER.LEVEL] ?? 1);
    const potions = w[ZONE_OWNER.POTIONS] ?? 0;

    hud.hp.value = hp;
    hud.maxHp.value = maxHp;
    hud.mana.value = res;
    hud.maxMana.value = maxRes;
    resourceBar.update(res, maxRes);
    resourceFx.owner(
      bitsToF32(w[ZONE_OWNER.RESOURCE_F] ?? 0),
      bitsToF32(w[ZONE_OWNER.MAX_RESOURCE_F] ?? 0),
      bitsToF32(w[ZONE_OWNER.BARRIER_F] ?? 0),
      maxHp,
    );
    resourceFx.build(economy.tree.peek(), economy.worn.peek());
    branchFx.own(ownId);
    striderFx.own(ownId);
    let words = w;
    if (import.meta.env.VITE_DEBUG_TOOLS === '1') lastOwner = w;
    if (import.meta.env.VITE_DEBUG_TOOLS === '1' && fakeTally) {
      words = w.slice();
      words.set(fakeTally, ZONE_OWNER.TALLY);
    }
    branchFx.owner(
      words,
      maxHp,
      bitsToF32(w[ZONE_OWNER.RESOURCE_F] ?? 0),
      bitsToF32(w[ZONE_OWNER.MAX_RESOURCE_F] ?? 0),
    );
    glossFx.own(ownId);
    glossFx.owner(
      words,
      bitsToF32(w[ZONE_OWNER.RESOURCE_F] ?? 0),
      bitsToF32(w[ZONE_OWNER.MAX_RESOURCE_F] ?? 0),
      bitsToF32(w[ZONE_OWNER.BARRIER_F] ?? 0),
      ((w[ZONE_OWNER.PETS] ?? 0) >>> 16) & 0xff,
    );
    tamerFx.own(ownId);
    tamerFx.owner(words, bitsToF32(w[ZONE_OWNER.RESOURCE_F] ?? 0));
    sound.owner(w, res, maxRes);
    hud.gold.value = gold;
    hud.level.value = level;
    hud.low.value = hp > 0 && hp < maxHp * 0.3;
    (hud.count[6] as (typeof hud.count)[number]).value = potions;
    (hud.count[7] as (typeof hud.count)[number]).value = potions;

    for (let i = 0; i < 6; i++) {
      const sk = w[ZONE_OWNER.BAR + i * 2] ?? 0xffff;
      const readyOn = w[ZONE_OWNER.BAR + i * 2 + 1] ?? 0;
      // A skill that collected enough is back at once (`cashBack`): its slot says so, as for a proc.
      if (barSkills[i] === sk && (barReady[i] as number) > currentTick + serverTickHz && readyOn <= currentTick) {
        if ((story.SKILLS[sk]?.params['cashBack'] ?? 0) > 0) {
          procUntil[i] = scene.time + PROC_S;
          sound.branch('debt:back', 0, 0, true, 0);
        }
      }
      barSkills[i] = sk === 0xffff ? -1 : sk;
      barReady[i] = readyOn;
    }
    barReady[6] = w[ZONE_OWNER.TONIC_READY_TICK] ?? 0;
    barReady[7] = w[ZONE_OWNER.TONIC_READY_TICK] ?? 0;
    barCd.owner(barSkills, barReady, currentTick, serverTickHz);
    buildHotbar();
    economy.setOwner(level, xp, barSkills);
    slotCosts(res);
    opts.pets.hold.value =
      opts.pets.stance.peek() === PET_STANCE.close && fanPerSecond > 0 ? Math.ceil(res / fanPerSecond) : 0;
    hud.xp.value = quant(Math.min(1, xp / Math.max(1, economy.xpToNext())), 0.01);
    quests.onOwner(w);
    openings.owner(w);
    emberFx.own(ownId, economy.branches.peek().main, economy.tree.peek(), economy.worn.peek());
    emberFx.owner(
      words,
      bitsToF32(w[ZONE_OWNER.HP_F] ?? 0),
      maxHp,
      bitsToF32(w[ZONE_OWNER.RESOURCE_F] ?? 0),
      bitsToF32(w[ZONE_OWNER.MAX_RESOURCE_F] ?? 0),
      bitsToF32(w[ZONE_OWNER.BARRIER_F] ?? 0),
      currentTick,
      serverTickHz,
    );
    striderFx.owner(w);
  };

  const onZoneEvents = (words: Uint32Array, count: number): void => {
    impact.begin(ownId, ownZFlags, targetSlot, scene.player, scene.time);
    for (let i = 0; i < count; i++) {
      const at = i * ZONE_EVENT_WORDS;
      const head = words[at] ?? 0;
      const kind = head & 0xff;
      const flags = (head >>> 8) & 0xff;
      const actors = words[at + 1] ?? 0;
      const actor = actors & 0xffff;
      const other = (actors >>> 16) & 0xffff;
      const x = bitsToF32(words[at + 2] ?? 0);
      const z = bitsToF32(words[at + 3] ?? 0);
      const a = bitsToF32(words[at + 4] ?? 0);
      const b = bitsToF32(words[at + 5] ?? 0);
      const value = words[at + 6] ?? 0;
      const y = view.world.surface(x, z) + 1.1;
      sound.event(kind, flags, actor, other, x, z, a, b, value, ownId);
      if (kind === ZEV_MONSTER_DIED || kind === ZEV_AVATAR_DIED) tethers.ended(actor);
      else if (kind === ZEV_PET_FELL) tethers.ended(other);
      else if (kind === ZEV_TETHER) {
        const change = tethers.event(actor, other, a, value, serverTickHz, performance.now() / 1000, ownId);
        // `value` bits 19–20: the rule, 1 a line to a companion.
        if (change !== TETHER_SAME) tamerFx.tether(change, actor, other, ((value >>> 19) & 3) === 1);
      }

      if (kind === ZEV_DAMAGE && (flags & EFLAG_QUIET) === 0) {
        impact.damage(flags, actor, other, x, y - 1.1, z, a, value, b);
        tamerFx.damage(flags, actor, other, a, value);
        branchFx.struck(
          (flags & EFLAG_FROM_MONSTER) !== 0 ? NO_AVATAR : actor,
          other,
          a,
          (flags & EFLAG_DOT) !== 0,
          value,
          b,
        );
        emberFx.struck(
          (flags & EFLAG_FROM_MONSTER) !== 0 ? NO_AVATAR : actor,
          other,
          a,
          (flags & EFLAG_DOT) !== 0,
          value,
        );
        striderFx.struck(
          (flags & EFLAG_FROM_MONSTER) !== 0 ? NO_AVATAR : actor,
          other,
          a,
          (flags & EFLAG_DOT) !== 0,
          value,
        );
        if (actor === ownId || other === ownId) fightUntil = scene.time + FIGHT_S;
        // A monster the hunt leaves alone that strikes the hero first is fought back (hunt-settings.ts).
        if (huntLive && other === ownId && (flags & EFLAG_FROM_MONSTER) !== 0 && huntAvoid[actor] === 1)
          huntProvoked(actor);
        const ent = slots[other];
        if (ent) ent.flash = 1;
        // A skill's mark on each monster it strikes: a hit from an avatar itself, not damage over time.
        if (
          ent &&
          (flags & (EFLAG_FROM_MONSTER | EFLAG_TO_MONSTER | EFLAG_DOT | EFLAG_BY_COMPANION)) === EFLAG_TO_MONSTER
        ) {
          skillFxHit(view.fx, actor, ent, (flags & EFLAG_CRIT) !== 0);
        }
      } else if (kind === ZEV_TELEGRAPH) {
        // Telegraph `flags`: a lane's half-width in decimetres, a sector's half-angle in degrees.
        impact.telegraph(actor, other, x, y - 1.1, z, a, b, value, flags);
        moves.telegraph(actor, x, z, value === 1 ? flags / 10 : a, b, a);
      } else if (kind === ZEV_SPECIAL) {
        moves.special(actor, slots[actor] ?? null, value);
      } else if (kind === ZEV_MONSTER_DIED) {
        impact.monsterDied(actor, other, x, y - 1.1, z);
        if (huntLive && other === ownId) huntStats.kills.value++;
      } else if (kind === ZEV_PICKUP && actor === ownId) {
        // The auto hunt's count: `a` is the amount, `flags` the payload kind.
        if (huntLive && flags === DROP_GOLD) huntStats.gold.value += a;
        else if (huntLive && flags === DROP_ITEM) huntStats.items.value++;
        if (value === lootGoing) lootGoing = 0;
      } else if (kind === ZEV_BAG_FULL && actor === ownId && huntLive && !huntLoot.bagFull) {
        if (huntSettings.peek().stopBagFull) {
          stopHunt();
          showToast(t('hunt.stopped.bagFull'), t('hunt.stopped.bagFullSub'), 5);
        } else {
          // Gear waits for room in the bag; gold, materials and tonics are still picked up.
          huntLoot.bagFull = true;
          if (value === lootGoing) lootGoing = 0;
          showToast(t('hunt.bagFull'), t('hunt.bagFullSub'), 4);
        }
      } else if (kind === ZEV_MISS) {
        if (value === MISS_WINDED && (flags & EFLAG_TO_MONSTER) !== 0) moves.winded(other, slots[other] ?? null);
        plates.float(null, x, y, z, t('demo.float.evaded'), 'miss');
      } else if (kind === ZEV_XP && actor === ownId) {
        plates.float(null, x, y + 0.3, z, t('demo.float.xp', { xp: value }), 'xp');
        if (huntLive) huntStats.xp.value += value;
      } else if (kind === ZEV_LEVEL_UP && actor === ownId) {
        showToast(t('demo.toast.level', { level: value }), t('demo.toast.stronger'), 3.5);
        view.fx.spawn('ring', x, y - 0.8, z, { size: 2.2, life: 0.45, color: FX_COLORS.GOLD, ground: true });
      } else if (kind === ZEV_AVATAR_DIED && actor === ownId) {
        walk.stop();
        if (!dead) {
          dead = true;
          scene.paused = true;
          opts.onDeadChange(true);
        }
      } else if (kind === ZEV_AVATAR_RESPAWNED && actor === ownId) {
        if (dead) {
          dead = false;
          scene.paused = false;
          opts.onDeadChange(false);
        }
        scene.fade = 0.2;
        fadeGoal = 1;
      } else if (kind === ZEV_QUEST) {
        // Quest events carry their code in `value`; `a` and `b` depend on it, `other` is a quest or event id.
        if (value === QUEST_CODE.bossWarn) endgame.onBossWarning(a, b);
        else if (value === QUEST_CODE.inkWarn) endgame.flood.onWarn(other, b);
        // The flood's start and end are the zone's (no avatar); a chest's answer is the asker's.
        else if (value === QUEST_CODE.ink) endgame.flood.onNote(other, actor === ownId, b);
        else if (value === QUEST_CODE.goldenHour) endgame.golden.onNote(other, a, b);
        else if (value === QUEST_CODE.rift && actor === ownId) endgame.onRiftCleared(other, a, b);
        else if (value === QUEST_CODE.nemesis && actor === ownId) endgame.onNemesis(other, a, b);
        else if (actor === ownId) quests.onEvent(value, other, a, b, flags, economy.xpRule());
      } else if (kind === ZEV_TRANSFER_REFUSED && actor === ownId) {
        showToast(refusedLine(flags, value), '', 3.5);
      } else if (kind === ZEV_RECALL && actor === ownId) {
        if (flags === 1) {
          const seconds = story.WAYSTONE_CAST_S;
          showToast(t('zone.recall.start', { seconds }), '', seconds);
        } else if (flags === 2) {
          // As after a respawn: the camera crosses to the new spot under a short fade.
          scene.fade = 0.2;
          fadeGoal = 1;
          showToast(t('zone.recall.done', { gold: value }), '', 2.5);
        } else {
          showToast(t('zone.recall.cancelled'), '', 2.5);
        }
      } else if (kind === ZEV_DOOR_WAIT && actor === ownId) {
        // A dungeon door or an event's gate takes an avatar in only after it stands still in it
        // (`zones::DOOR_STILL_S`, `GATE_STILL_S`).
        const seconds = Math.max(1, Math.round(value / 1000));
        if (flags === 1) {
          showToast(t('zone.door.enter', { seconds }), '', value / 1000);
        } else if (flags === 2) {
          showToast(t('zone.gate.enter', { seconds }), t('zone.gate.hint'), value / 1000);
        } else if (flags === 3) {
          showToast(t('zone.gate.cancelled'), '', 1.5);
        } else {
          showToast(t('zone.door.cancelled'), '', 1.5);
        }
      } else if (kind === ZEV_MEDITATION && actor === ownId) {
        showToast(t(value === 1 ? 'toast.meditation.start' : 'toast.meditation.stop'), '', 2.5);
      } else if (kind === ZEV_OP_RESULT && actor === ownId && flags !== 0) {
        const line = opRejectLine(flags);
        if (line) showToast(line, '', 3);
      } else if (kind === ZEV_OP_RESULT && actor === ownId) {
        economy.onOpDone(value, b);
      } else if (kind === ZEV_EVADE) {
        if (actor === ownId) resourceFx.cutShort();
        emberFx.evade(actor);
        view.fx.dust(x, y - 0.9, z, 5);
      } else if (kind === ZEV_SKILL_CAST) {
        const info = content.SKILL_INFO[value];
        if (info) {
          // SkillCast `flags`: the fork in bits 0–1, the hit delay in 10 ms steps in bits 2–7.
          const fork = flags & 3;
          castFx.recipe = SKILL_FX_TABLE[value * 3 + (fork < 3 ? fork : 0)] ?? 0;
          castFx.delay = (flags >>> 2) / 100;
          castFx.behavior = info[2];
          castFx.element = info[1];
          castFx.radius = info[5];
          castFx.actor = actor;
          castFx.own = actor === ownId;
          castFx.party = partySlots[actor] === true;
          castFx.dist = Math.hypot(x - scene.player.x, z - scene.player.z);
          castFx.caster = slots[actor] ?? null;
          castFx.target = slots[other] ?? null;
          castFx.x = x;
          castFx.z = z;
          castFx.ax = a;
          castFx.az = b;
          emberFx.aim(castFx, value, fork);
          castSkillFx(view.fx, view.world, castFx);
          branchFx.cast(castFx, value);
          emberFx.cast(castFx, value, fork);
          glossFx.cast(castFx, value, fork < 3 ? fork : 0);
          tamerFx.cast(castFx, value, fork < 3 ? fork : 0);
          striderFx.cast(castFx, value, fork < 3 ? fork : 0);
          if (castFx.own) resourceFx.cast(content.SKILL_KEYS[value], fork, castFx, view.world);
          if (isRamSkill(value)) ramTell(actor, value, castFx.target, a, b, castFx.delay);
        }
      } else if (kind === ZEV_PLACED) {
        // Nibs and cold lines are the Emberwright's, the written marks the Glossator's, cords the Strider's; every other
        // mark is a fire line.
        if (
          !emberFx.placed(actor, other, x, z, a, b, value, serverTickHz) &&
          !glossFx.placed(actor, other, x, z, a, b, value, serverTickHz) &&
          !striderFx.placed(actor, other, x, z, a, b, value, serverTickHz)
        )
          branchFx.placed(actor, other, x, z, a, b, value, serverTickHz);
      } else if (
        kind === ZEV_BLAST &&
        (branchFx.blast(actor, x, z, a, value) || emberFx.blast(actor, x, z, a, value))
      ) {
        // A shove, a wave or a branch's own burst: drawn whole by branch-fx.ts or ember-fx.ts.
      } else if (kind === ZEV_BLAST && (flags & BLAST_WORD) === 0 && glossFx.blast(actor, x, z, a)) {
        // A last strike or an erasing: drawn whole by gloss-fx.ts.
      } else if (kind === ZEV_BLAST) {
        striderFx.blast(actor, x, z, a, value);
        const col = ELEMENT_FX[value % ELEMENT_FX.length] ?? FX_COLORS.FLAME;
        view.fx.spawn('ring', x, y - 0.8, z, { size: Math.max(1.2, a), life: 0.35, color: col, ground: true });
        skillFxBlast(view.fx, view.world, actor, x, z, value);
        // Before the own page lets the Word go.
        if ((flags & BLAST_WORD) !== 0) glossFx.word(actor, x, z, value);
        if (actor === ownId && (flags & BLAST_WORD) !== 0) resourceFx.blast(view.fx, x, z, value);
      } else if (kind === ZEV_TURNED_BACK) {
        if (!striderFx.turnedBack(actor, other, x, z, a, b, value / 1000)) {
          // Drawn as an arrow that points the way it flies and is gone as it arrives.
          const to = view.world.surface(a, b) + BACK_UP;
          view.fx.quills.homeward(x, y - 1.1 + BACK_UP, z, a, to, b, value / 1000, BACK_HALF, FX_COLORS.INK);
        }
      } else if (kind === ZEV_CHAIN) {
        if (!emberFx.chain(actor, x, z, a, b, other)) impact.chain(actor, x, z, a, b);
      } else if (kind >= ZEV.pkMode && kind <= ZEV.vendetta) {
        social.onPvpEvent(kind, flags, actor, other, value);
      } else if (kind === ZEV_TRADE) {
        // A table opening ends the auto hunt: walking after a monster would close it again.
        if (value === TRADE_OPENED && actor === ownId) stopHunt();
        social.trade.onEvent(flags, actor, other, value, a, b);
      } else if (kind === ZEV_PET_SUMMONED) {
        if (!petSummonedFx(view.fx, view.world, content.PET_KEYS[value] ?? '', x, z)) {
          view.fx.spawn('ring', x, y - 0.8, z, { size: 1.4, life: 0.5, color: FX_COLORS.LEAFY, ground: true });
          view.fx.sparkle(x, y - 0.4, z, FX_COLORS.LEAFY, 6);
        }
      } else if (kind === ZEV_PET_HURT && (flags & EFLAG_QUIET) === 0) {
        tamerFx.petHurt(other, actor, value);
        const text = damageText(value, b, absorbedText);
        if (text !== null) plates.float(null, x, y - 0.3, z, text, value > 0 ? '' : 'miss');
        const ent = slots[other];
        if (ent) ent.flash = 1;
      } else if (kind === ZEV_PACK_SIGN) {
        tamerFx.sign(actor, other, x, z, a, value);
      } else if (kind === ZEV_PET_FELL) {
        tamerFx.petFell(actor, other, x, z);
        view.fx.dust(x, y - 0.9, z, 8);
        petFellFx(view.fx, view.world, content.PET_KEYS[value] ?? '', x, z);
      } else if (kind === ZEV_PET_MEND) {
        petMendFx(view.fx, view.world, x, z);
      } else if (kind === ZEV_TYPING) {
        // A muted player's dots stay hidden, like their lines; a Scraper's while its taunts are hidden (mmo.md §11.9).
        const speaker = slotNames[actor] ?? '';
        if (actor !== ownId)
          bubbles.typing(actor, value === 1 && !social.isMuted(speaker) && !scrapers.hides(speaker), scene.time);
      } else if (kind === ZEV_HUNT) {
        // A Scraper's hunt (mmo.md §11.9): the warning and the ends of a hunt are `scrapers-ui.tsx`'s.
        scraperHud.hunt(actor, other, value, ownId, scene.time);
      } else if (kind === ZEV_TONIC) {
        const ent = slots[actor];
        if (ent) view.fx.heal(ent, value === 0 ? FX_COLORS.LEAFY : FX_COLORS.SKY);
      }
    }
  };

  const onZoneInfo = (id: number, w: Uint32Array): void => {
    slotValues[id] = w[5] ?? 0;
    const rank = w[2] ?? NO_SITE_ROLE;
    const site = slotKind[id] === 8 && rank !== NO_SITE_ROLE ? rank : -1;
    slotSite[id] = site;
    slotDefs[id] = site >= 0 ? -1 : (w[0] ?? -1);
    const len = Math.min(24, w[7] ?? 0);
    for (let i = 0; i < len; i++) {
      const word = w[8 + (i >>> 2)] ?? 0;
      nameBytes[i] = (word >>> ((i & 3) * 8)) & 0xff;
    }
    slotNames[id] = len > 0 ? decoder.decode(nameBytes.subarray(0, len)) : '';
    const kind = slotKind[id] ?? 0;
    if (kind === 6) {
      for (let i = 0; i < GEAR_PIECES; i++)
        gearWords[i] = ((w[14 + (i >>> 1)] ?? 0xffffffff) >>> ((i & 1) * 16)) & 0xffff;
      // Avatar slots are the first wire ids; outfit row 0 means "the class kit".
      // Word 18: the upgrade level of each drawn piece (`GearUpgrades`), its glow.
      slotOutfit[id] = view.gear.outfit(id + 1, gearWords, w[18] ?? 0);
      if (id === ownId) askDoll();
      if (slotAffix[id] !== w[3]) {
        slotAffix[id] = w[3] ?? 0;
        // Dressed again on the next frame.
        slotEntity[id] = null;
      }
    } else if (kind === 9) {
      // Only an item drop has a level; its look word names a unique (row + 1).
      const level = w[1] ?? 0;
      const unique = (w[4] ?? 0) - 1;
      slotDropRow[id] = level > 0 ? view.gear.look({ base: w[0] ?? 0, unique, tier: tierOf(level) }) : -1;
      slotDropClass[id] = rarityClass(w[2] ?? 0, unique);
      dropLabels.info(id, w[0] ?? 0, level, w[2] ?? 0, w[4] ?? 0);
    }
  };

  /** The ground point a click asked the hero to walk to; null when none (keys, death or arrival cancel it). */
  let goalX = 0;
  let goalZ = 0;
  let goalOn = false;
  let goalT = 0;
  let goalLastD = 0;
  /** The wire slot of the person a click walks up to; the hero talks on arrival. -1 when none. */
  let goalTalk = -1;
  /** The quest object a click walks up to; the hero uses it on arrival. Null when none. */
  let goalUse: QuestUse | null = null;
  const walkTo = (x: number, z: number): void => {
    goalTalk = -1;
    goalUse = null;
    goalX = x;
    goalZ = z;
    goalOn = true;
    goalT = 0;
    goalLastD = Infinity;
  };

  const sendAction = (action: ZoneAction): void => {
    engine?.sendZoneAction(action);
  };
  economy.bind({
    send: sendAction,
    npcDef: (slot) => slotDefs[slot] ?? -1,
    siteRole: (slot) => slotSite[slot] ?? -1,
    npcName: (slot) => slotNames[slot] ?? '',
  });
  endgame.bind(sendAction);
  quests.bind(
    {
      send: sendAction,
      openNpc: (slot) => economy.openNpc(slot),
      closePanels: () => economy.close(),
    },
    opts.heroClass,
    ticket.zone.key,
  );
  economy.classKey = opts.heroClass;
  walk.bind(
    { send: sendAction, guide: view.guide, onStart: () => quests.closeTalk(), level: () => quests.level.peek() },
    ticket.zone.key,
    contentText,
  );

  /** Talks to the folk in wire slot `slot`, within reach. A generated site's NPC has no lines: its counter opens. */
  const talkNow = (slot: number, distance: number): void => {
    if ((slotSite[slot] ?? -1) >= 0) {
      quests.closeTalk();
      economy.openNpc(slot);
    } else quests.talkAt(slot, slotDefs[slot] ?? -1, distance);
  };

  /** Talks to the town folk in wire slot `slot`; one too far off is walked towards. */
  const talkTo = (slot: number): void => {
    const e = slots[slot];
    if (!e) return;
    const distance = Math.hypot(e.x - scene.player.x, e.z - scene.player.z);
    if (distance > TALK_RANGE) {
      // Too far: walk up, and talk once there (a click on a person is the whole action).
      walkTo(e.x, e.z);
      goalTalk = slot;
      return;
    }
    goalOn = false;
    talkNow(slot, distance);
  };
  opts.pets.bind(sendAction);
  social.bind(
    { send: sendAction, nameOf: (slot) => slotNames[slot] ?? '', ownId: () => ownId },
    serverTickHz,
    ticket.zone.key,
  );
  // The player menu's Follow: the same walk as the online list's "Go to", from where the avatar stands.
  social.onFollow = (p) => {
    const e = slotEntity[p.slot];
    if (!e || dead || p.slot === ownId) return;
    social.pick.value = null;
    walk.goTo(p.name, e.x, e.z, '');
  };
  // Shared locations (issue 305): the point a share sends, and a chip's Go there / Show the way.
  social.heroAt = () => (mapFrame.frame > 0 ? { x: Math.round(mapFrame.x), z: Math.round(mapFrame.z) } : null);
  social.onShareWalk = (loc, name, mode) => {
    if (dead) return;
    const label = t('social.share.label', { name });
    walk.go({ x: loc.x, z: loc.z, reach: REACH_NPC, label, zone: -1, quest: -1, pin: false, zoneKey: loc.key }, mode);
  };
  // A say line puts a bubble over its speaker, found by name among the avatars in view (one scan per line).
  social.onSay = (name, text) => {
    for (let s = 0; s < N; s++) {
      if (slotKind[s] === 6 && slotNames[s] === name) {
        bubbles.say(s, text, scene.time);
        return;
      }
    }
  };
  // A Scraper's say lines are hidden with the setting (mmo.md §11.9): the chat asks the zone's Scrapers by name.
  social.hidesSay = (name) => scrapers.hides(name);

  /** Makes the monster in wire slot `s` the target; `pursue` walks up and attacks it (a click on it). */
  const targetFoe = (s: number, pursue: boolean): void => {
    const e = slots[s];
    if (!e) return;
    targetSlot = s;
    targetGen = Math.max(0, slotGen[s] ?? 0);
    scene.target = e;
    social.noteTarget(null, touchDown);
    sendAction({ kind: 'target', entity: s, generation: targetGen, pursue });
  };

  /**
   * Makes the player in wire slot `s` the target. The server takes monsters only, so it is told "no target": its
   * last monster target must not take a cast meant for this player (a cast falls back to it, `skills::request`).
   */
  const targetPlayer = (s: number): void => {
    const e = slots[s];
    if (!e) return;
    if (targetSlot !== s) {
      targetSlot = s;
      targetGen = Math.max(0, slotGen[s] ?? 0);
      scene.target = e;
      sendAction({ kind: 'target', entity: NO_TARGET, generation: 0, pursue: false });
    }
    social.noteTarget(playerPick(s), touchDown);
  };

  /** Drops the target (the touch target frame's ✕), on the server too. */
  const clearTarget = (): void => {
    if (targetSlot < 0) return;
    targetSlot = -1;
    scene.target = null;
    social.pick.value = null;
    sendAction({ kind: 'target', entity: NO_TARGET, generation: 0, pursue: false });
  };

  /**
   * The hero is in a PK fight (mmo.md §15): a duel on, a combat mode, or a vendetta it declared. Only then, or while
   * a Scraper hunts the hero (mmo.md §11.9), does auto-target pick players.
   */
  const inPk = (): boolean => social.duelFoe() >= 0 || social.pk.mode.peek() !== 0 || social.hunting(performance.now());

  /**
   * Entry `i` of `rivals` is a player the hero may hurt, as far as the client can tell (mmo.md §15.1; the server's
   * `pvp::can_damage` decides every hit). In a duel only the opponent; never in a safe area; a Scraper that is HOSTILE
   * and hunts the hero, in Peace too (mmo.md §11.9: only such a one is picked by Attack, Tab or a skill by itself; a calm
   * one is a click's); nobody while one of the two is below level 20; a vendetta's target; in Free-kill anyone outside
   * the party; in any other combat mode an orange name (an aggressor, or in Free-kill). A player of another mode the client cannot see is left out: a tap on
   * them and Attack still swing (`canHurt`).
   */
  const hostile = (i: number): boolean => {
    const s = rivals.slot[i] as number;
    const duel = social.duelFoe();
    if (duel >= 0) return s === duel;
    if (((rivals.flags[i] as number) & ZFLAG_SAFE) !== 0 || (ownZFlags & ZFLAG_SAFE) !== 0) return false;
    if (scrapers.is(s)) return scrapers.mayPick(s, rivals.flags[i] as number);
    if (!pvpLevels(hud.level.peek(), slotLevels[s] as number)) return false;
    if (social.hunts(slotNames[s] ?? '', performance.now())) return true;
    const mode = social.pk.mode.peek();
    if (mode === PK_FREE_KILL) return true;
    return mode !== 0 && ((rivals.flags[i] as number) & ZFLAG_AGGRESSOR) !== 0;
  };

  /** Fills `hostiles` with the hostile players in view. */
  const fillHostiles = (): void => {
    hostiles.clear();
    // A Scraper hunting the hero is one in Peace too (mmo.md §11.9).
    if (!inPk() && scrapers.engagedCount === 0) return;
    for (let i = 0; i < rivals.n; i++) if (hostile(i)) hostiles.copy(rivals, i);
  };

  /**
   * The targeted player while the hero may hurt them (a duel on, or a hostile player in PK), else false. A Scraper the
   * hero picked by hand is one in every mode, Peace too (mmo.md §11.9): Attack names it, and that is how a fight starts.
   */
  const hurtableTarget = (): boolean => {
    if (targetSlot < 0 || slots[targetSlot]?.kind !== 'player' || targetSlot === ownId) return false;
    if (scrapers.is(targetSlot)) return true;
    fillHostiles();
    return hostiles.indexOf(targetSlot) >= 0 || canHurt(targetSlot);
  };

  const screenAt = { x: 0, y: 0, w: 0 };
  const onScreen = (x: number, z: number): boolean =>
    view.project(x, ground(x, z) + 1, z, screenAt) &&
    screenAt.x >= 0 &&
    screenAt.x <= 1 &&
    screenAt.y >= 0 &&
    screenAt.y <= 1;

  /**
   * The player auto-target picks in PK, or -1: the duel opponent while a duel is on (before any monster, the
   * targeted one too, within Tab's reach), else the nearest hostile player within `range` (on touch within the
   * shorter pick range, and on the screen).
   */
  const pickRival = (range: number): number => {
    fillHostiles();
    if (hostiles.n === 0) return -1;
    const duel = social.duelFoe();
    const px = scene.player.x;
    const pz = scene.player.z;
    // In a duel the opponent is the only hostile.
    if (duel >= 0) return nearestFoe(hostiles, px, pz, TAB_RANGE);
    const touch = touchMode.peek();
    if (touch) hostiles.markSeen(onScreen);
    return nearestFoe(hostiles, px, pz, pickRange(range, touch), touch);
  };

  /**
   * The monster an action with `skill` (an id, or -1) fights: the targeted one or another (`keepOrPick`), picking
   * within `range` on desktop. Read at input rate.
   */
  const pickMonster = (range: number, skill: number): number => {
    const touch = touchMode.peek();
    if (touch) foes.markSeen(onScreen);
    const reach = skill >= 0 ? (content.SKILL_RANGE[skill] ?? 0) : 0;
    return keepOrPick(foes, scene.player.x, scene.player.z, range, reach, targetSlot, touch);
  };

  /**
   * A skill key picks a foe when no target holds (client.md §9.5): none, or a monster that `keepOrPick` gives up for
   * a nearer one. The same picker as the touch Attack. In PK a hostile player comes first (the duel opponent before
   * all), then the nearest monster; with no PK a player is never picked. A targeted player keeps the aim while the hero
   * may hurt them, or is in their party (an ally's skill); another one only while there is nothing to fight.
   */
  const pickForSkill = (skill: number): void => {
    const cur = targetSlot >= 0 ? slots[targetSlot] : null;
    if (cur && cur.kind === 'player' && (targetSlot === ownId || partySlots[targetSlot] || hurtableTarget())) return;
    const reach = skill >= 0 ? (content.SKILL_RANGE[skill] ?? 0) : 0;
    const range = reach > 0 ? Math.max(reach, PICK_RANGE_MIN) : PICK_RANGE_DEFAULT;
    const duel = social.duelFoe() >= 0;
    const s = pickMonster(range, skill);
    const holds = targetSlot >= 0 && s === targetSlot;
    if (!duel && holds) return;
    const r = pickRival(range);
    if (r >= 0) {
      targetPlayer(r);
      return;
    }
    if (s >= 0 && !holds) targetFoe(s, false);
  };

  /** Uses bar slot `i`. `pick`: a skill key picks its foe (`pickForSkill`); the auto hunt keeps its own. */
  const useSlot = (i: number, pick = true): void => {
    if (dead || !engine) return;
    firedUntil[i] = scene.time + 0.12;
    if (i === 6 || i === 7) {
      sendAction({ kind: 'potion', tonic: i === 6 ? 0 : 1 });
      return;
    }
    // A skill takes the hero over from auto-walk; a tonic does not.
    walk.interrupt();
    const skill = barSkills[i] ?? -1;
    if (skill >= 0) sound.press(skill, (barReady[i] ?? 0) <= currentTick);
    if (skill >= 0 && pick) pickForSkill(skill);
    const p = scene.player;
    if (skill >= 0) noteTooLow(targetSlot);
    const hasTgt = targetSlot >= 0;
    const tgt = hasTgt ? slots[targetSlot] : null;
    const tx = tgt ? tgt.x : p.x - Math.sin(p.yaw) * 4;
    const tz = tgt ? tgt.z : p.z + Math.cos(p.yaw) * 4;
    // A cast names a monster, or a Scraper the hero picked (mmo.md §11.9: naming it is how a fight with it starts);
    // another player is aimed at by the point.
    const named = hasTgt && (tgt?.kind !== 'player' || scrapers.is(targetSlot));
    sendAction({
      kind: 'cast',
      slot: i,
      target: named ? targetSlot : 0xffff,
      generation: named ? targetGen : 0,
      hasPoint: true,
      x: tx,
      z: tz,
    });
  };

  // Auto hunt (auto-hunt.ts, client.md §9.9): the spot it was turned on at, and when it looks, names and casts again.
  let huntLive = false;
  let huntX = 0;
  let huntZ = 0;
  let huntThink = 0;
  let huntPursue = 0;
  const huntCast = new Float64Array(SLOT_COUNT);
  /** The hero's own drops near the spot (auto-hunt.ts): seen by the entity loop, gone for between two monsters. */
  const huntLoot = new HuntLoot();
  /** By wire slot, refreshed by the entity loop while the hunt runs: 1 for a monster the settings leave alone. */
  const huntAvoid = new Uint8Array(N);
  /** The last such monster the player was told about, so a fight says it once. */
  let huntWarned = -1;

  /** A monster the hunt leaves alone struck the hero: the hunt turns on it, and says so once. */
  const huntProvoked = (s: number): void => {
    if (targetSlot !== s) {
      goalOn = false;
      targetFoe(s, true);
      huntPursue = scene.time + HUNT_PURSUE_S;
    }
    if (huntWarned !== s) {
      huntWarned = s;
      showToast(t('hunt.provoked'), t('hunt.provokedSub'), 4);
    }
  };
  /** The drop id the hunt walks to (0: none), when it gives up on it, and when it asks the server for gear again. */
  let lootGoing = 0;
  let lootUntil = 0;
  let lootAsk = 0;

  /** A live monster this near the hero: no time to go for a drop. */
  const foeNear = (hx: number, hz: number, r: number): boolean => {
    for (let i = 0; i < foes.n; i++) {
      if (((foes.x[i] as number) - hx) ** 2 + ((foes.z[i] as number) - hz) ** 2 <= r * r) return true;
    }
    return false;
  };

  /** Goes for the hunt's drop, if there is one and no monster is near. `true` while it does. */
  const huntLootStep = (now: number, hx: number, hz: number): boolean => {
    if (huntLoot.slot < 0 || foeNear(hx, hz, HUNT_LOOT_SAFE)) {
      lootGoing = 0;
      return false;
    }
    if (huntLoot.id !== lootGoing) {
      lootGoing = huntLoot.id;
      lootUntil = now + HUNT_LOOT_GIVE_UP_S;
      lootAsk = 0;
      walkTo(huntLoot.x, huntLoot.z);
    } else if (now > lootUntil) {
      // Never taken (a full belt, someone else's pick): left for the rest of the hunt.
      huntLoot.skip(lootGoing);
      lootGoing = 0;
      return false;
    } else if (!goalOn) walkTo(huntLoot.x, huntLoot.z);
    // Gear is taken only when asked for, at the item; the server forgets the ask on a step, so it is asked again.
    if (huntLoot.item && now >= lootAsk) {
      lootAsk = now + 1;
      sendAction({ kind: 'pickUp', drop: huntLoot.id });
    }
    return true;
  };

  /**
   * After a death with `afterDeath: 'return'` (client.md §9.9): 1 while the hero lies dead, 2 while it walks back to
   * the spot; 0 otherwise. `huntDeaths` counts the returns of this hunt.
   */
  let huntBack = 0;
  let huntDeaths = 0;

  const stopHunt = (): void => {
    if (huntOn.peek()) huntOn.value = false;
    huntLive = false;
    if (huntBack !== 0) {
      // Stopped on the way back: the walk ends with it.
      if (huntBack === 2) walk.stop();
      huntBack = 0;
      huntReturning.value = false;
    }
  };

  /** The hero fell on the hunt: it ends, or it waits to rise and walks back (`afterDeath`), at most `HUNT_RETURNS` times. */
  const huntDied = (): void => {
    if ((!huntLive && huntBack !== 2) || huntSettings.peek().afterDeath !== 'return') {
      stopHunt();
      return;
    }
    if (huntDeaths >= HUNT_RETURNS) {
      stopHunt();
      showToast(t('hunt.stopped.deaths'), t('hunt.stopped.deathsSub'), 6);
      return;
    }
    huntDeaths++;
    huntLive = false;
    if (huntBack === 2) walk.stop();
    huntBack = 1;
    huntReturning.value = true;
    goalOn = false;
    showToast(t('hunt.back.wait'), t('hunt.back.waitSub', { n: huntDeaths, max: HUNT_RETURNS }), 4);
  };

  /** One frame of the way back: waits for the respawn, walks to the spot by path, and hunts on there. */
  const huntReturnFrame = (): void => {
    if (dead) {
      // Fell again on the way back: another return, or the end.
      if (huntBack === 2) huntDied();
      return;
    }
    if (huntBack === 1) {
      huntBack = 2;
      walk.go(
        { x: huntX, z: huntZ, reach: HUNT_HOME, label: t('hunt.back.label'), zone: -1, quest: -1, pin: false },
        'walk',
      );
      return;
    }
    // Still on the way.
    if (walk.state.peek() !== null) return;
    huntBack = 0;
    huntReturning.value = false;
    if (Math.hypot(scene.player.x - huntX, scene.player.z - huntZ) > HUNT_BACK_NEAR) {
      stopHunt();
      showToast(t('hunt.stopped.lost'), '', 5);
      return;
    }
    // The same spot, settings and counts: only the looks start again.
    huntLive = true;
    huntThink = 0;
    huntPursue = 0;
    huntCast.fill(0);
    lootGoing = 0;
    huntWarned = -1;
    showToast(t('hunt.back.resumed'), '', 3);
  };

  /** When the tab was hidden while the hunt ran (`performance.now()`), or 0: nothing runs in a hidden tab. */
  let huntHiddenAt = 0;
  const onVisibility = (): void => {
    if (document.hidden) {
      huntHiddenAt = huntOn.peek() ? performance.now() : 0;
      return;
    }
    if (huntHiddenAt > 0 && huntOn.peek() && performance.now() - huntHiddenAt >= HUNT_AWAY_MS)
      showToast(t('hunt.paused'), t('hunt.pausedSub'), 5);
    huntHiddenAt = 0;
  };
  document.addEventListener('visibilitychange', onVisibility);

  /** Z: the hunt on where the hero stands, or off. */
  const toggleHunt = (): void => {
    if (huntOn.peek()) {
      stopHunt();
      showToast(t('hunt.off'));
      return;
    }
    if (dead || social.duelFoe() >= 0) return;
    walk.stop();
    huntOn.value = true;
    // Gear near breaking is named: a death on the hunt wears it further.
    const worn = economy.worn.peek().some((w) => w !== null && !isMountItem(w) && w.durability <= HUNT_WORN_LOW);
    showToast(t('hunt.on'), t(worn ? 'hunt.wornLow' : 'hunt.onSub'), worn ? 5 : 4);
  };

  /** One look of the hunt, at most every `HUNT_THINK_S`: a tonic, the target, then one skill. */
  const huntFrame = (dt: number): void => {
    const hx = scene.player.x;
    const hz = scene.player.z;
    const now = scene.time;
    if (!huntLive) {
      // Turned on from the touch menu while an auto-walk ran: the hunt takes over.
      walk.stop();
      huntLive = true;
      huntX = hx;
      huntZ = hz;
      huntThink = 0;
      huntPursue = 0;
      huntCast.fill(0);
      huntLoot.reset();
      lootGoing = 0;
      huntWarned = -1;
      huntDeaths = 0;
      resetHuntStats(performance.now());
    }
    huntThink -= dt;
    if (huntThink > 0) return;
    huntThink = HUNT_THINK_S;
    const set = huntSettings.peek();
    if (huntTimeUp(set.timer, huntStats.since.peek(), performance.now())) {
      stopHunt();
      showToast(t('hunt.stopped.timer'), t('hunt.stopped.timerSub'), 5);
      return;
    }
    const radius = RANGE_U[set.range];
    // No health at all is a death the HUD heard of first: not a reason to stop for tonics.
    const low = hud.hp.peek() > 0 && hud.hp.peek() < hud.maxHp.peek() * set.hpAt;
    const tonics = (hud.count[6] as (typeof hud.count)[number]).peek() ?? 0;
    if (low && tonics === 0 && set.stopNoTonic) {
      // Low with nothing to drink: the player takes over before the next blow.
      stopHunt();
      showToast(t('hunt.stopped.noTonic'), t('hunt.stopped.noTonicSub'), 5);
      return;
    }
    if (low && tonics > 0 && (barReady[6] ?? 0) <= currentTick && now >= (huntCast[6] ?? 0)) {
      huntCast[6] = now + 1;
      useSlot(6);
    }
    // A mana tonic, for a class whose pool is spent (one that fills from empty has no use for it).
    if (
      !hud.resFill.peek() &&
      hud.mana.peek() < hud.maxMana.peek() * set.manaAt &&
      ((hud.count[7] as (typeof hud.count)[number]).peek() ?? 0) > 0 &&
      (barReady[7] ?? 0) <= currentTick &&
      now >= (huntCast[7] ?? 0)
    ) {
      huntCast[7] = now + 1;
      useSlot(7);
    }
    let s = targetSlot;
    if (!huntKeeps(foes, s, huntX, huntZ, radius)) {
      // Between two monsters: the hero's own drops first.
      if (set.loot && huntLootStep(now, hx, hz)) return;
      s = huntPick(foes, hx, hz, huntX, huntZ, radius, huntAvoid);
      if (s < 0) {
        // Nothing near: back to the spot, where the next pack comes.
        if (!goalOn && Math.hypot(huntX - hx, huntZ - hz) > HUNT_HOME) walkTo(huntX, huntZ);
        return;
      }
      goalOn = false;
      targetFoe(s, true);
      huntPursue = now + HUNT_PURSUE_S;
      return;
    }
    // The server drops a pursuit on a step; naming the same target again keeps what is queued.
    if (now >= huntPursue) {
      goalOn = false;
      targetFoe(s, true);
      huntPursue = now + HUNT_PURSUE_S;
    }
    const tgt = slots[s];
    if (!tgt) return;
    const d = Math.hypot(tgt.x - hx, tgt.z - hz);
    // Slots 2-6 (slot 1 is the swing the pursuit throws); on touch only those with a button.
    const last = touchMode.peek() ? Math.min(5, touchSettings.peek().skillButtons) : 5;
    for (let i = 1; i <= last; i++) {
      const sk = barSkills[i] ?? -1;
      if ((set.skills & (1 << i)) === 0) continue;
      if (sk < 0 || (barReady[i] ?? 0) > currentTick || now < (huntCast[i] ?? 0)) continue;
      if ((hud.dry[i] as (typeof hud.dry)[number]).peek()) continue;
      const range = content.SKILL_RANGE[sk] ?? 0;
      if (d > (range > 0 ? range : HUNT_SELF_REACH)) continue;
      huntCast[i] = now + HUNT_CAST_GAP_S;
      // At the hunted monster: a skill key's own pick would take a hostile player first in PK.
      useSlot(i, false);
      return;
    }
  };

  // Input state (zero per-frame allocation)
  /** The camera under the camera view setting: a drag, the wheel and a pinch go through it. */
  const cam = new CameraControl(view.camera);
  const held = { w: false, a: false, s: false, d: false, up: false, down: false, left: false, right: false };
  let dragX = 0;
  let dragY = 0;
  let wheel = 0;
  let leftDown = false;
  let rightDown = false;
  /** How far (px) the pointer moved since the right button went down: a click opens the menu, a drag orbits. */
  let rightTravel = 0;
  /** The last press was a finger: the menu hint says "press and hold". */
  let touchDown = false;
  /** The player the left press began on, or -1: holding on one does not walk the hero to the cursor. */
  let pressSlot = -1;
  let pressTimer = 0;
  let holdT = 0;
  let mx = 0.5;
  let my = 0.5;
  /** The drop under the mouse (wire slot), or -1: its group's label shows (client.md §10.4). */
  let hoverDrop = -1;
  /** The Alt key, held: every label in view shows (the touch menu's row is `touchLabels`). */
  let altHeld = false;
  // Fingers on the canvas (two at most): a tap clicks, a drag turns the view, two fingers turn and pinch.
  const fingerId = new Int32Array(2).fill(-1);
  const fingerX = new Float32Array(2);
  const fingerY = new Float32Array(2);
  let fingers = 0;
  /** The one finger down has not strayed nor been held long: lifting it is a tap. */
  let tapLive = false;
  let tapX = 0;
  let tapY = 0;
  let pinchFrom = 0;
  /** The zoom the pinch asked for since the last frame (1: none). */
  let pinch = 1;

  const normPointer = (e: PointerEvent): void => {
    const r = canvas.getBoundingClientRect();
    mx = (e.clientX - r.left) / Math.max(1, r.width);
    my = (e.clientY - r.top) / Math.max(1, r.height);
  };

  /** The card of the player in wire slot `s`, or null while their name has not arrived. */
  const playerPick = (s: number): PlayerPick | null =>
    slotNames[s] ? { slot: s, name: slotNames[s] as string, level: slotLevels[s] ?? 1 } : null;
  // The Details card (client.md §11.2): the hero `name` among the avatars drawn last frame. One scan, on a click.
  social.findAvatar = (name) => {
    if (!name) return null;
    for (let s = 0; s < N; s++) {
      if (s === ownId || slotKind[s] !== 6 || slotNames[s] !== name) continue;
      const e = slotEntity[s];
      return e && activeEntities.includes(e) ? playerPick(s) : null;
    }
    return null;
  };
  // Its "Go to" on a hero in view: walk to where they stand, and stop there (a follow is "Follow").
  social.onWalkToAvatar = (p) => {
    const e = slotEntity[p.slot];
    if (!e || dead || p.slot === ownId) return;
    walk.go({ x: e.x, z: e.z, reach: FOLLOW_NEAR, label: p.name, zone: -1, quest: -1, pin: false }, 'walk');
  };

  /** A click on this player means a blow: their duel is on, or we are in a PK mode and they are not in our party. */
  const canHurt = (s: number): boolean =>
    social.duelFoe() === s ||
    (social.pk.mode.value !== 0 &&
      !social.inParty(slotNames[s] ?? '') &&
      pvpLevels(hud.level.peek(), slotLevels[s] as number));

  /** A blow at the player in slot `s` in PK that the level floor stops: a line says so, not at every blow. */
  let tooLowAt = -Infinity;
  const noteTooLow = (s: number): void => {
    if (s < 0 || s === ownId || slots[s]?.kind !== 'player' || partySlots[s] || scrapers.is(s)) return;
    if (social.pk.mode.peek() === 0 || social.duelFoe() >= 0) return;
    const now = performance.now();
    const level = slotLevels[s] as number;
    if (now < tooLowAt + 6000 || level === 0 || pvpLevels(hud.level.peek(), level)) return;
    tooLowAt = now;
    social.tooLow(slotNames[s] ?? '');
  };

  // The party frame's tap on a member in sight targets them as a click on their avatar does (client.md §9.5).
  social.onTargetMember = (s) => {
    const e = slotEntity[s];
    if (!e || dead || s === ownId || slotKind[s] !== 6) return;
    targetSlot = s;
    targetGen = Math.max(0, slotGen[s] ?? 0);
    scene.target = e;
    social.noteTarget(playerPick(s), touchDown);
    sendAction({ kind: 'target', entity: NO_TARGET, generation: 0, pursue: false });
  };

  /**
   * Attacks the player in slot `s` the way a click on a monster does. The server pursues monsters only, so the
   * hero walks up when the player is out of reach and the basic attack goes at their point.
   */
  const strike = (s: number): void => {
    const e = slots[s];
    if (!e) return;
    // A blow the player aims at someone takes the hero back from the auto hunt.
    stopHunt();
    if (Math.hypot(e.x - scene.player.x, e.z - scene.player.z) > STRIKE_REACH) walkTo(e.x, e.z);
    else goalOn = false;
    useSlot(0);
  };

  /** Targets the player in wire slot `s` and opens their menu; false when they are gone or have no name yet. */
  const openMenuOf = (s: number): boolean => {
    const card = dead || s < 0 || s === ownId ? null : playerPick(s);
    const e = slots[s];
    if (!card || !e) return false;
    targetPlayer(s);
    social.openMenu(card);
    return true;
  };

  /** The player under the pointer, or -1. */
  const playerAt = (): number => {
    const picked = view.pickEntity(mx, my, activeEntities, scene.player);
    return picked && picked.kind === 'player' ? (entityToSlot.get(picked) ?? -1) : -1;
  };

  /**
   * A click or a tap on a quest object (a board, a book, a plate) or on its spot walks up and uses it, the way a click
   * on a person walks up and talks (issue 122). True when it was one.
   */
  const useQuestAt = (): boolean => {
    const props = scene.props;
    const prop = props && props.length ? view.pickEntity(mx, my, props, null) : null;
    let u = prop ? quests.useAt(prop.x, prop.z, PROP_REACH, true) : null;
    if (!u) {
      const g = view.pickGround(mx, my);
      if (g) u = quests.useAt(g.x, g.z, SPOT_REACH, false);
    }
    if (!u) return false;
    const p = scene.player;
    if (Math.hypot(u.x - p.x, u.z - p.z) <= u.r - USE_MARGIN) {
      goalOn = false;
      quests.useNow(u);
    } else {
      walkTo(u.x, u.z);
      goalUse = u;
    }
    return true;
  };

  /**
   * Tab (`dir` 1) and Shift+Tab (-1): the next hostile monster on the screen by distance (client.md §9.5), and in PK
   * the hostile players with them (`hostile`; in a duel the opponent). With no PK never a player. False when none is
   * in sight.
   */
  const cycleTarget = (dir: 1 | -1): boolean => {
    if (dead) return false;
    tabList.clear();
    for (let i = 0; i < foes.n; i++) tabList.copy(foes, i);
    fillHostiles();
    for (let i = 0; i < hostiles.n; i++) tabList.copy(hostiles, i);
    tabList.markSeen(onScreen);
    const cur = targetSlot >= 0 && tabList.indexOf(targetSlot) >= 0 ? targetSlot : -1;
    const s = cycleFoe(tabList, scene.player.x, scene.player.z, TAB_RANGE, cur, dir);
    if (s < 0) return false;
    if (s !== targetSlot) {
      if (slots[s]?.kind === 'player') targetPlayer(s);
      else targetFoe(s, false);
    }
    return true;
  };

  /**
   * The touch Attack button (client.md §9.5), which only ever fights and never talks or uses, near a person or a quest
   * object too (that is the Talk button, `interact`): the targeted player while the hero may hurt them, else in PK a
   * hostile player (the duel opponent before any monster, and before a monster other than the one that holds), else the
   * monster `keepOrPick` gives: the current one or a nearer one; then the hero walks up and attacks (a click on it).
   * False when there was nothing to do.
   */
  const attack = (): boolean => {
    // An open dialogue is the player's to close: Attack neither closes it nor starts a fight behind it.
    if (dead || quests.talk.peek()) return false;
    walk.interrupt();
    const duel = social.duelFoe() >= 0;
    if (hurtableTarget() && (!duel || targetSlot === social.duelFoe())) {
      strike(targetSlot);
      return true;
    }
    const s = pickMonster(PICK_RANGE_DEFAULT, barSkills[0] ?? -1);
    const keep = targetSlot >= 0 && s === targetSlot;
    const r = duel || !keep ? pickRival(PICK_RANGE_DEFAULT) : -1;
    if (r >= 0) {
      targetPlayer(r);
      strike(r);
      return true;
    }
    if (s < 0) return false;
    goalOn = false;
    targetFoe(s, true);
    return true;
  };

  const handleClick = (repeatHold: boolean): void => {
    if (dead) return;
    // Any click into the world (a target, an NPC, the ground) ends an auto-walk.
    if (!repeatHold) walk.interrupt();
    if (!repeatHold) {
      const picked = view.pickEntity(mx, my, activeEntities, scene.player);
      if (picked) {
        const s = entityToSlot.get(picked) ?? -1;
        // A companion is not a target: the click walks there instead.
        if (s >= 0 && slotKind[s] !== KIND_PET) {
          const gen = Math.max(0, slotGen[s] ?? 0);
          if (picked.kind === 'drop') {
            sendAction({ kind: 'pickUp', drop: slotValues[s] ?? 0 });
            return;
          }
          if (picked.kind === 'npc') {
            talkTo(s);
            return;
          }
          targetSlot = s;
          targetGen = gen;
          scene.target = picked;
          // A player is targeted, not chased and not opened: the menu is the right click, the long press or the
          // target frame's button. Attacking one takes a duel or a PK mode, and then the click swings (below).
          const player = picked.kind === 'player' && s !== ownId;
          social.noteTarget(player ? playerPick(s) : null, touchDown);
          // The server takes monsters only: a player clears its target (`targetPlayer`).
          sendAction({ kind: 'target', entity: player ? NO_TARGET : s, generation: player ? 0 : gen, pursue: !player });
          if (player) {
            pressSlot = s;
            // A Scraper is picked, not struck (mmo.md §11.9): Attack or a skill names it, in Peace too.
            if (!scrapers.is(s) && canHurt(s)) strike(s);
            else noteTooLow(s);
          }
          return;
        }
      }
    }
    if (!repeatHold && useQuestAt()) return;
    if (!repeatHold) {
      // The town's tier statue and rift obelisk open their sheets.
      const mark = view.pickLandmark(mx, my, scene.player.x, scene.player.z);
      if (mark) {
        endgame.open(mark === 'tier_statue' ? 'tier' : 'rift');
        return;
      }
    }
    const ground = view.pickGround(mx, my);
    if (ground) {
      if (!repeatHold) view.fx.click(ground.x, ground.y, ground.z);
      // The server has no move-to command: the client walks there by steering the stick (bug 9 of the playtest).
      // A walk the player asks for ends the auto hunt.
      stopHunt();
      walkTo(ground.x, ground.z);
    }
  };

  const fingerAt = (id: number): number => (fingerId[0] === id ? 0 : fingerId[1] === id ? 1 : -1);
  const fingerSpan = (): number =>
    Math.hypot((fingerX[0] as number) - (fingerX[1] as number), (fingerY[0] as number) - (fingerY[1] as number));

  /**
   * A finger on the world (client.md §9.5): a tap does what a click does, a long press on a player opens the menu, a
   * drag turns the view, and two fingers turn it and pinch to zoom.
   */
  const onFingerDown = (e: PointerEvent): void => {
    if (fingers >= 2) return;
    const i = fingerId[0] === -1 ? 0 : 1;
    fingerId[i] = e.pointerId;
    fingerX[i] = e.clientX;
    fingerY[i] = e.clientY;
    fingers++;
    canvas.setPointerCapture(e.pointerId);
    window.clearTimeout(pressTimer);
    pressTimer = 0;
    if (fingers === 1) {
      normPointer(e);
      tapLive = true;
      tapX = e.clientX;
      tapY = e.clientY;
      const s = playerAt();
      if (s >= 0 && s !== ownId) {
        pressTimer = window.setTimeout(() => {
          pressTimer = 0;
          if (tapLive && fingers === 1) {
            tapLive = false;
            openMenuOf(s);
          }
        }, LONG_PRESS_MS);
      }
    } else {
      tapLive = false;
      pinchFrom = fingerSpan();
    }
  };

  const onFingerMove = (e: PointerEvent): void => {
    const i = fingerAt(e.pointerId);
    if (i < 0) return;
    const dx = e.clientX - (fingerX[i] as number);
    const dy = e.clientY - (fingerY[i] as number);
    fingerX[i] = e.clientX;
    fingerY[i] = e.clientY;
    if (fingers === 1) {
      if (tapLive && Math.hypot(e.clientX - tapX, e.clientY - tapY) > PRESS_SLOP) {
        tapLive = false;
        window.clearTimeout(pressTimer);
        pressTimer = 0;
      }
      if (!tapLive) {
        dragX += dx;
        dragY += dy;
      }
      return;
    }
    // Two fingers: each adds half its move to the turn, and their spread zooms.
    dragX += dx * 0.5;
    dragY += dy * 0.5;
    const span = fingerSpan();
    if (pinchFrom > 8 && span > 8) pinch *= pinchFrom / span;
    pinchFrom = span;
  };

  const onFingerUp = (e: PointerEvent): void => {
    const i = fingerAt(e.pointerId);
    if (i < 0) return;
    fingerId[i] = -1;
    fingers--;
    if (canvas.hasPointerCapture(e.pointerId)) canvas.releasePointerCapture(e.pointerId);
    const tap = tapLive && fingers === 0 && e.type === 'pointerup';
    if (fingers === 0) {
      tapLive = false;
      window.clearTimeout(pressTimer);
      pressTimer = 0;
    }
    if (tap) {
      normPointer(e);
      handleClick(false);
    }
  };

  const onDown = (e: PointerEvent): void => {
    touchDown = e.pointerType === 'touch';
    if (touchDown) {
      onFingerDown(e);
      return;
    }
    normPointer(e);
    if (e.button === 0) {
      leftDown = true;
      holdT = HOLD_EVERY * 2;
      pressSlot = -1;
      handleClick(false);
    } else if (e.button === 2) {
      rightDown = true;
      rightTravel = 0;
    }
    canvas.setPointerCapture(e.pointerId);
  };

  const onUp = (e: PointerEvent): void => {
    if (e.pointerType === 'touch') {
      onFingerUp(e);
      return;
    }
    if (e.button === 0) {
      leftDown = false;
    } else if (e.button === 2) {
      rightDown = false;
      // A right click that did not drag opens the menu; past a few pixels it was the camera.
      if (e.type === 'pointerup' && rightTravel <= CLICK_SLOP) {
        normPointer(e);
        openMenuOf(playerAt());
      }
    }
    if (!leftDown && !rightDown && canvas.hasPointerCapture(e.pointerId)) canvas.releasePointerCapture(e.pointerId);
  };

  const onMove = (e: PointerEvent): void => {
    if (e.pointerType === 'touch') {
      onFingerMove(e);
      return;
    }
    if (rightDown) {
      dragX += e.movementX;
      dragY += e.movementY;
      rightTravel += Math.abs(e.movementX) + Math.abs(e.movementY);
    }
    normPointer(e);
    hoverUnder();
  };

  /** The drop under the mouse, found at input rate (a move or a click), for its label. */
  const hoverUnder = (): void => {
    const picked = view.pickEntity(mx, my, activeEntities, scene.player);
    hoverDrop = picked && picked.kind === 'drop' ? (entityToSlot.get(picked) ?? -1) : -1;
  };

  const onLeave = (): void => {
    hoverDrop = -1;
  };

  const syncLabels = (): void => {
    dropLabels.held = altHeld;
  };

  const onWheel = (e: WheelEvent): void => {
    e.preventDefault();
    wheel += e.deltaY;
  };

  const setKey = (code: string, on: boolean): boolean => {
    switch (code) {
      case 'KeyW':
        held.w = on;
        return true;
      case 'KeyA':
        held.a = on;
        return true;
      case 'KeyS':
        held.s = on;
        return true;
      case 'KeyD':
        held.d = on;
        return true;
      case 'ArrowUp':
        held.up = on;
        return true;
      case 'ArrowDown':
        held.down = on;
        return true;
      case 'ArrowLeft':
        held.left = on;
        return true;
      case 'ArrowRight':
        held.right = on;
        return true;
      case 'AltLeft':
      case 'AltRight':
        // Held: the drop labels show (client.md §10.4). Prevented on both events: Windows would focus its menu bar.
        altHeld = on;
        syncLabels();
        return true;
    }
    return false;
  };

  /** Space and the touch Evade: a roll the way the stick points, else the way the hero faces. */
  const evade = (): void => {
    if (dead) return;
    walk.interrupt();
    const p = scene.player;
    let dx = -Math.sin(p.yaw);
    let dz = Math.cos(p.yaw);
    if (stick.f !== 0 || stick.r !== 0) {
      const cyaw = view.camera.yaw;
      const wx = -stick.f * Math.sin(cyaw) + stick.r * Math.cos(cyaw);
      const wz = -stick.f * Math.cos(cyaw) - stick.r * Math.sin(cyaw);
      const len = Math.hypot(wx, wz) || 1;
      dx = wx / len;
      dz = wz / len;
    }
    sendAction({ kind: 'evade', dirX: dx, dirZ: dz });
  };

  const onKeyDown = (e: KeyboardEvent): void => {
    if (typingIn(e.target)) return;
    if (setKey(e.code, true)) {
      e.preventDefault();
      return;
    }
    if (e.repeat) return;
    // A cutscene takes the keys: Space, Enter or E for the next beat, Escape to skip it.
    if (quests.cutscene.now.peek()) {
      e.preventDefault();
      if (e.code === 'Escape') quests.cutscene.skip();
      else if (e.code === 'Space' || e.code === 'Enter' || e.code === 'KeyE') quests.cutscene.next();
      return;
    }
    // An open dialogue takes the number keys: they pick the n-th choice it offers.
    const talk = quests.talk.value;
    if (talk?.node && /^Digit[1-9]$/.test(e.code)) {
      let n = Number(e.code.slice(5));
      for (let i = 0; i < 32; i++) {
        if (((talk.node.choices >>> i) & 1) === 1 && --n === 0) {
          quests.choose(i);
          return;
        }
      }
      return;
    }
    // Ctrl+C, Cmd+R and the like belong to the browser, not to the sheets and slots.
    if ((e.ctrlKey || e.metaKey || e.altKey) && e.code !== 'Escape') return;
    // Tab cycles the monsters on the screen; inside a sheet or a dialogue it still moves the focus.
    if (e.code === 'Tab' && !(e.target instanceof Element && e.target.closest(TAB_KEEPS))) {
      e.preventDefault();
      cycleTarget(e.shiftKey ? -1 : 1);
      return;
    }
    const slot = SLOT_KEYS[e.code];
    if (slot !== undefined) {
      useSlot(slot);
    } else if (e.code === 'Space') {
      e.preventDefault();
      evade();
    } else if (e.code === 'KeyE') {
      if (!dead) quests.interact(scene.player.x, scene.player.z);
    } else if (PANEL_KEYS[e.code]) {
      quests.closeTalk();
      economy.toggle(PANEL_KEYS[e.code] as PanelKey);
    } else if (e.code === 'KeyM') {
      opts.onToggleMap();
    } else if (e.code === 'KeyZ') {
      toggleHunt();
    } else if (e.code === 'Escape') {
      if (opts.onCloseMap()) {
        e.preventDefault();
        return;
      }
      if (quests.talk.value) {
        quests.closeTalk();
        return;
      }
      if (economy.panel.value !== '') {
        economy.close();
        return;
      }
      if (social.person.peek()) {
        // The Details card closes first, back to the list that opened it.
        social.person.value = null;
        e.preventDefault();
        return;
      }
      if (walk.following) {
        // Esc stops a walk to a hero or a follow before it opens the menu.
        walk.stop();
        e.preventDefault();
        return;
      }
      e.preventDefault();
      opts.onToggleMenu();
    }
  };

  const onKeyUp = (e: KeyboardEvent): void => {
    if (setKey(e.code, false)) e.preventDefault();
  };

  const onContextMenu = (e: Event): void => e.preventDefault();

  canvas.addEventListener('pointerdown', onDown);
  canvas.addEventListener('pointerup', onUp);
  canvas.addEventListener('pointercancel', onUp);
  canvas.addEventListener('pointermove', onMove);
  canvas.addEventListener('pointerleave', onLeave);
  canvas.addEventListener('wheel', onWheel, { passive: false });
  canvas.addEventListener('contextmenu', onContextMenu);
  window.addEventListener('keydown', onKeyDown);
  window.addEventListener('keyup', onKeyUp);

  hud.name.value = opts.heroName;
  hud.place.value = zoneLabel(contentText, ticket.zone.key, ticket.zone.name);
  buildHotbar();

  const onFrame = (ctx: FrameContext): void => {
    opts.onFrameTime?.(ctx.frameMs);
    const dt = Math.min(0.1, Math.max(0.001, ctx.frameMs / 1000));
    adapter.setFrameDt(dt);
    scene.time += dt;
    scene.hour = pinnedHour >= 0 ? pinnedHour : worldHour(performance.now() + dayOffset);
    scene.fade = damp(scene.fade, fadeGoal, 3.5, dt);
    scene.hurt = Math.max(hud.low.value ? 0.25 : 0, scene.hurt - dt * 2.2);

    if (dragX || dragY) {
      cam.turn(dragX, dragY);
      dragX = 0;
      dragY = 0;
    }
    if (wheel) {
      cam.zoom(wheel > 0 ? 1.12 : 0.89);
      wheel = 0;
    }
    if (pinch !== 1) {
      cam.zoom(Math.min(1.25, Math.max(0.8, pinch)));
      pinch = 1;
    }
    cam.frame(dt);
    if (leftDown && pressSlot < 0) {
      holdT -= dt;
      if (holdT <= 0) {
        holdT = HOLD_EVERY;
        handleClick(true);
      }
    }

    // Replicate FrameView -> PencilEntity[] (zero per-frame allocation).
    const { prev, curr, alpha } = ctx.pair;
    const zCurr = curr.zone;
    activeEntities.length = 0;
    let ownEntity = scene.player;
    // The hero's walk this frame, for the footsteps.
    let walkedFrom = 0;
    let ownMoved = 0;
    const cap = curr.instanceCap;
    avatarPlates.begin();
    dropLabels.begin(scene.time);
    huntLoot.begin();
    const lootMin = huntLive ? minRarity(lootSettings.peek().show) : 0;
    const huntSet = huntSettings.peek();
    const huntRadius = RANGE_U[huntSet.range];
    const heroLevel = hud.level.peek();
    bubbles.begin(scene.time);
    mapFrame.partyN = 0;
    questMarks.begin();
    questGlow.begin(scene.time, scene.player.x, scene.player.z);
    npcCount = 0;
    petsSeen.reset();
    glossFx.frame();
    tamerFx.frame();
    foes.clear();
    rivals.clear();
    for (let slot = 0; slot < cap; slot++) {
      const mAt = slot * Meta.WORDS;
      const flagsCurr = curr.meta[mAt + Meta.FLAGS] as number;
      if ((flagsCurr & C.META_VISIBLE) === 0 && slot !== ownId) {
        slotStatus[slot] = 0;
        keepBody(slot);
        continue;
      }
      const flagsPrev = prev.meta[mAt + Meta.FLAGS] as number;
      const gen = flagsCurr >>> C.META_GEN_SHIFT;
      const same = flagsPrev >>> C.META_GEN_SHIFT === gen && (flagsCurr & C.META_TELEPORT) === 0;
      const a = same ? alpha : 1;

      const pAt = slot * Pose.WORDS;
      const px = prev.pose[pAt + Pose.X] as number;
      const py = prev.pose[pAt + Pose.Y] as number;
      const pz = prev.pose[pAt + Pose.Z] as number;
      const pr = prev.pose[pAt + Pose.ROT] as number;
      const cx = curr.pose[pAt + Pose.X] as number;
      const cy = curr.pose[pAt + Pose.Y] as number;
      const cz = curr.pose[pAt + Pose.Z] as number;
      const cr = curr.pose[pAt + Pose.ROT] as number;

      const x = px + (cx - px) * a;
      const z = -(py + (cy - py) * a);
      const y = pz + (cz - pz) * a;
      const yaw = dampAngle(-pr - Math.PI * 0.5, -cr - Math.PI * 0.5, 24, dt);

      const kind = curr.meta[mAt + Meta.KIND] as number;
      let archDef = 0;
      let level = 1;
      let rank = 0;
      let look = 0;
      let actionId = 0;
      let actionT = 0;
      let hpFrac = 1;
      let zflags = 0;
      let statuses = 0;
      if (zCurr) {
        const zAt = slot * ZoneMeta.WORDS;
        const arch = zCurr[zAt + ZoneMeta.ARCHETYPE] as number;
        archDef = arch & 0xffff;
        level = (arch >>> 16) & 0xff;
        rank = (arch >>> 24) & 0xff;
        look = zCurr[zAt + ZoneMeta.LOOK] as number;
        const act = zCurr[zAt + ZoneMeta.ACTION] as number;
        actionId = act & 0xff;
        actionT = ((act >>> 8) & 0xff) / 255;
        statuses = act >>> 16;
        const st = zCurr[zAt + ZoneMeta.STATE] as number;
        hpFrac = (st & 0xff) / 255;
        zflags = (st >>> 16) & 0xffff;
      }

      slotKind[slot] = kind;
      slotStatus[slot] = statuses;
      if (slotGen[slot] !== gen) {
        slotGen[slot] = gen;
        slotNames[slot] = '';
        slotDefs[slot] = -1;
        slotSite[slot] = -1;
        slotLook[slot] = 0;
        slotOutfit[slot] = 0;
        slotAffix[slot] = 0;
        slotDropRow[slot] = -1;
        dropLabels.forget(slot);
        scrapers.forget(slot);
        keepBody(slot);
        moves.forget(slot);
        if (hoverDrop === slot) hoverDrop = -1;
        slotEntity[slot] = null;
        bubbles.forget(slot);
      }
      const e = ensureSlotEntity(slot, kind, archDef);
      if (slotEntity[slot] !== e) {
        slotEntity[slot] = e;
        applyLookAndColors(e, kind, archDef, rank, look, slotAffix[slot] as number);
        e.x = x;
        e.y = y;
        e.z = z;
        e.yaw = yaw;
        e.way = 0;
        // A cloud drawn on the ground by its monster's move needs no mark in the air.
        e.grow = kind === 11 && moves.strikes.drawsCloud(x, z) ? 0 : 1;
        e.flash = 0;
      }
      // The info can arrive after the entity does: a player still without a name, or anyone else still without a
      // def (an NPC then has no name and cannot be talked to), is asked for again.
      const told = kind === 6 ? !!slotNames[slot] : (slotDefs[slot] ?? -1) >= 0 || (slotSite[slot] ?? -1) >= 0;
      if (
        (kind === 6 || kind === 7 || kind === 8 || kind === 9 || kind === KIND_PET) &&
        (infoReqGen[slot] !== gen || (!told && scene.time - (infoAskedAt[slot] ?? 0) > 1))
      ) {
        infoReqGen[slot] = gen;
        infoAskedAt[slot] = scene.time;
        sendAction({ kind: 'info', id: slot });
      }

      // A new appearance word: the avatar's info came or its gear changed, so ask for it again.
      if (kind === 6 && look !== slotLook[slot]) {
        slotLook[slot] = look;
        applyLookAndColors(e, kind, archDef, rank, look, slotAffix[slot] as number);
        infoReqGen[slot] = -1;
      }

      const stepX = x - e.x;
      const stepZ = z - e.z;
      const distMoved = Math.hypot(stepX, stepZ);
      e.x = x;
      e.y = y;
      e.z = z;
      e.yaw = yaw;
      if (kind === 6) {
        e.outfit = slotOutfit[slot] as number;
      } else if (e.archetype === 'gear_item') {
        // A dropped item turns slowly, its own silhouette and rarity.
        e.extra = slotDropRow[slot] as number;
        e.gear = slotDropClass[slot] as number;
        e.scale = 0.66;
        e.yaw = scene.time * 1.4 + e.seed * TAU;
      }
      const speed = distMoved / dt;
      e.move = damp(e.move, speed > 0.25 ? 1 : 0, 12, dt);
      if (slot === ownId) {
        walkedFrom = e.walk;
        ownMoved = distMoved;
      }
      // A person's legs follow the way they move, whatever they face (a cast on the run, a step back): turned towards
      // it over a few frames, and left alone by a jump (a blink, a new place), which is no step.
      if (e.archetype === 'humanoid' && speed > WAY_FROM && speed < WAY_TO)
        e.way += turnBetween(e.way, wayOfStep(stepX, stepZ, yaw)) * Math.min(1, dt * WAY_TURN);
      e.walk += distMoved * 2.2 * (e.archetype === 'humanoid' ? strideCadence(e.way) : 1);
      e.action = actionId;
      e.actionT = actionT;
      if (kind === KIND_PET) sound.pet(slot, e, actionId, actionT);
      e.flash = Math.max(0, e.flash - dt * 5);
      e.dead = (zflags & ZFLAG_DEAD) !== 0;
      e.ghost = slot === ownId;
      if (kind === KIND_PET && archDef >= 0 && archDef < STORY_COMPANION) {
        // A great beast is drawn as large as it stands, with its name and life over it (mmo.md §15.17).
        const great = (zflags & ZFLAG_GREAT) !== 0;
        e.scale = (content.PET_LOOK[archDef]?.[0] ?? 1) * (great ? (GREAT_SCALE[archDef] ?? 1) : 1);
        if (great) avatarPlates.showBeast(slot, e, petNames[archDef] ?? '', hpFrac, scene.player.x, scene.player.z);
      }
      if (kind === 7) {
        e.rank = (zflags & ZFLAG_BOSS) !== 0 ? 2 : (zflags & ZFLAG_ELITE) !== 0 ? 1 : rank;
        // Only the owner knows its nemesis (§14.10): the owner words name its wire id, the minimap rings it.
        e.nemesis = endgame.nemesisAt(slot) >= 0;
        // Bit 1 shield or guard up, bit 2 burrowed: the monster figures read it from `extra` (variety-archetypes.js).
        e.extra = ((zflags & ZFLAG_GUARD) !== 0 ? 1 : 0) | ((zflags & ZFLAG_INVULN) !== 0 ? 2 : 0);
        moves.frame(slot, e, dt, hpFrac);
        // A burrowed, disguised or dying one is no pick for a skill key, Tab or the touch Attack.
        if ((zflags & (ZFLAG_DEAD | ZFLAG_INVULN)) === 0 && (e.extra & DISGUISED) === 0) foes.add(slot, e.x, e.z);
        // `huntOn`, not `huntLive`: the hunt's first look, later this frame, already needs the mark.
        huntAvoid[slot] = huntOn.peek() && huntAvoids(huntSet, e.rank, level, heroLevel) ? 1 : 0;
      }
      if (slot === ownId) {
        ownEntity = e;
        if (zCurr) sound.ownFlags(zflags);
        if (e.dead !== dead) {
          dead = e.dead;
          scene.paused = dead;
          opts.onDeadChange(dead);
        }
      }
      if (slot === targetSlot) {
        if (e.dead || (kind === 7 && (e.extra & DISGUISED) !== 0)) {
          targetSlot = -1;
          scene.target = null;
        } else {
          // A player whose name has not arrived has an empty one, and the frame waits for it.
          const nemesis = kind === 7 ? endgame.nemesisAt(slot) : -1;
          hud.targetName.value =
            nemesis >= 0
              ? endgame.nemesisName(nemesis)
              : kind === 7
                ? (monsterNames[archDef] ?? '')
                : (slotNames[slot] as string);
          hud.targetPlayer.value = kind === 6 && slot !== ownId;
          hud.targetRank.value = kind === 7 ? e.rank : 0;
          hud.targetWarded.value = kind === 7 && (zflags & ZFLAG_WARDED) !== 0;
          hud.targetLevel.value = level;
          hud.targetHp.value = quant(hpFrac, 0.001);
        }
      }
      // A story companion is a person, not part of a pack.
      if (kind === KIND_PET && archDef >= 0 && archDef < STORY_COMPANION) {
        petsSeen.see(slot);
        glossFx.companion(slot, e, archDef, slotValues[slot] as number, hpFrac, actionId);
        tamerFx.companion(slot, e, slotValues[slot] as number, hpFrac, (zflags & ZFLAG_GREAT) !== 0);
      }
      if (kind === 6) {
        avatarLife[slot] = e.dead ? 0 : hpFrac;
        slotLevels[slot] = level;
        partySlots[slot] = (zflags & ZFLAG_PARTY) !== 0;
        slotClass[slot] = archDef;
        impact.avatar(slot, archDef, zflags);
        const name = slotNames[slot] as string;
        const own = slot === ownId;
        if (!own) social.seeMember(name, e.dead ? 0 : hpFrac, slot, (zflags & ZFLAG_PARTY) !== 0);
        if (own) ownZFlags = zflags;
        else {
          // Every other avatar, a dead or protected Scraper too: its name and its flags are the Scrapers' (§11.9).
          scrapers.see(slot, e.x, e.z, zflags, name, level, archDef);
          if ((zflags & (ZFLAG_DEAD | ZFLAG_INVULN | ZFLAG_PARTY)) === 0) rivals.add(slot, e.x, e.z, zflags);
        }
        // The hero a "Go to" or Follow walks after, in view: their position this frame (mmo.md §11.6).
        if (!own && name !== '' && name === walk.following) walk.see(e.x, e.z);
        avatarPlates.show(slot, e, name, level, hpFrac, zflags, own, scene.player.x, scene.player.z);
        bubbles.show(slot, e, scene.player.x, scene.player.z);
        if (!own && (zflags & ZFLAG_PARTY) !== 0 && !e.dead && mapFrame.partyN < MAP_PARTY) {
          const k = mapFrame.partyN++;
          mapFrame.party[k * 2] = e.x;
          mapFrame.party[k * 2 + 1] = e.z;
          mapFrame.partyNames[k] = name;
        }
      } else if (kind === 8) {
        const def = slotDefs[slot] ?? -1;
        if (npcCount < NPCS_SEEN) {
          const n = npcs[npcCount++] as NpcSeen;
          n.slot = slot;
          n.def = def;
          n.x = e.x;
          n.z = e.z;
        }
        questMarks.show(slot, e, def, scene.player.x, scene.player.z);
      } else if (kind === 7 || kind === 9) {
        if (kind === 9 || (e.extra & DISGUISED) === 0)
          questGlow.see(slot, e, kind, kind === 7 ? archDef : (slotDefs[slot] ?? -1), actionId);
        // A drop's action word is its payload kind.
        if (kind === 9) {
          dropLabels.show(
            slot,
            e,
            actionId,
            (zflags & ZFLAG_EXPIRING) !== 0,
            (zflags & ZFLAG_PERSONAL) !== 0,
            scene.player.x,
            scene.player.z,
          );
          // The auto hunt picks up the hero's own drops only.
          if (huntLive && huntSet.loot && (zflags & ZFLAG_PERSONAL) !== 0)
            huntLoot.see(
              slot,
              slotValues[slot] ?? 0,
              e.x,
              e.z,
              actionId,
              slotDropClass[slot] as number,
              scene.player.x,
              scene.player.z,
              huntX,
              huntZ,
              huntRadius,
              lootMin,
              LOOT_MAGNET,
            );
        }
      }
      activeEntities.push(e);
    }
    for (let i = 0; i < BODIES; i++) {
      const e = bodies[i];
      if (!e) continue;
      bodyDead[i] = (bodyDead[i] as number) + dt;
      if (moves.strikes.linger(e, bodyDead[i] as number)) activeEntities.push(e);
      else bodies[i] = null;
    }
    if (import.meta.env.VITE_DEBUG_TOOLS === '1' && debugCrowd.length) {
      // Each figure walks its own circle; a pet follows the avatar before it.
      for (let i = 0; i < debugCrowd.length; i++) {
        const e = debugCrowd[i] as PencilEntity;
        const k = e.seed * TAU;
        const rad = 3 + (i % 7) * 1.6;
        const ang = k + scene.time * (0.25 + (i % 5) * 0.05) * (i & 1 ? 1 : -1) - (e.kind === 'monster' ? 0.25 : 0);
        const nx = crowdX + Math.cos(ang) * rad;
        const nz = crowdZ + Math.sin(ang) * rad;
        const moved = Math.hypot(nx - e.x, nz - e.z);
        e.yaw = Math.atan2(nx - e.x, nz - e.z);
        e.x = nx;
        e.z = nz;
        e.y = view.world.surface(nx, nz);
        e.move = 1;
        e.walk += moved * 2.2;
        activeEntities.push(e);
      }
    }
    tethers.frame(performance.now() / 1000, dt, ownId);
    avatarPlates.end();
    // North up, the disc is turned as a camera of yaw 0 turns it.
    const mapYaw = view.renderer.minimap.north > 0 ? 0 : view.camera.yaw;
    scraperHud.frame(scene.time, ownEntity.x, ownEntity.z, mapYaw);
    dropLabels.hover(hoverDrop);
    dropLabels.end();
    bubbles.end();
    social.endFrame(performance.now());
    social.frame(performance.now());
    const picked = social.pick.value;
    if (picked && picked.slot !== targetSlot) social.pick.value = null;
    if (!heroSeen && ownEntity !== ownFallback) {
      heroSeen = true;
      performance.mark('zone-change:hero');
    }
    scene.player = ownEntity;
    mapFrame.x = ownEntity.x;
    mapFrame.z = ownEntity.z;
    mapFrame.yaw = ownEntity.yaw;
    mapFrame.flooded = endgame.flood.active.peek();
    endgame.flood.nearAt(ownEntity.x, ownEntity.z);
    mapFrame.frame++;
    quests.frame(ownEntity.x, ownEntity.z, npcs, npcCount);
    const foe = targetSlot >= 0 ? slots[targetSlot] : null;
    // A signal, written only when it flips: nothing allocates here.
    const fighting =
      scene.time < fightUntil ||
      (foe != null &&
        foe.kind === 'monster' &&
        (foe.x - ownEntity.x) ** 2 + (foe.z - ownEntity.z) ** 2 < FIGHT_NEAR * FIGHT_NEAR);
    if (fighting !== hud.fight.peek()) hud.fight.value = fighting;
    questMarks.end(ownEntity.x, ownEntity.z, npcs, npcCount, ground);
    questGlow.end();
    if (targetSlot < 0) {
      hud.targetName.value = '';
      hud.targetLevel.value = 0;
      hud.targetPlayer.value = false;
      hud.targetRank.value = 0;
      if (social.targeted.peek()) social.noteTarget(null, false);
    }

    slotTags();

    // Update HUD clock and cooldowns (zero allocation).
    // The large waves the next swings throw, on the Attack slot.
    const loaded = branchFx.loaded();
    (hud.count[0] as (typeof hud.count)[number]).value = loaded >= 0 ? loaded : emberFx.badge(barSkills[0] ?? -1);
    for (let i = 1; i < 6; i++) (hud.count[i] as (typeof hud.count)[number]).value = emberFx.badge(barSkills[i] ?? -1);
    const hName = hourName(scene.hour);
    hud.clock.value = HOUR_TEXT[hName] ?? hName;
    for (let i = 0; i < SLOT_COUNT; i++) {
      const readyTick = barReady[i] ?? 0;
      const left = barCd.share(i, readyTick, currentTick);
      if (barCd.ended(i, left)) readyUntil[i] = scene.time + READY_FLASH_S;
      // A sweep never reads as ready while a tick is left.
      (hud.cool[i] as (typeof hud.cool)[number]).value = left > 0 ? Math.max(0.02, quant(left, 0.02)) : 0;
      (hud.ready[i] as (typeof hud.ready)[number]).value = scene.time < (readyUntil[i] ?? 0);
      // Asked first: the Sketch-Guard notes each skill of the bar as it is asked.
      const marked = i < 6 && glossFx.ready(barSkills[i] as number);
      // Asked of every slot: the Lead-Lash notes what the bar holds.
      const lined = i < 6 && tamerFx.ready(barSkills[i] as number, left > 0);
      (hud.proc[i] as (typeof hud.proc)[number]).value =
        marked || lined || scene.time < (procUntil[i] ?? 0) || (i < 6 && emberFx.glows(barSkills[i] ?? -1, left <= 0));
      if (i < 6) dim(i);
      (hud.fired[i] as (typeof hud.fired)[number]).value = scene.time < (firedUntil[i] ?? 0);
    }

    // Write camera-relative WASD input into engine.input.
    // The camera looks where the beat points, while that is near enough to be drawn; else it stays on the hero.
    quests.cutscene.frame(dt);
    scene.focus = null;
    const beat = quests.cutscene.beat();
    if (beat && (beat.npc >= 0 || beat.area >= 0)) {
      let seen = false;
      for (let i = 0; i < npcCount && !seen; i++) {
        const n = npcs[i] as NpcSeen;
        if (n.def !== beat.npc) continue;
        focus.x = n.x;
        focus.z = n.z;
        seen = true;
      }
      if (!seen) {
        const row = beat.npc >= 0 ? story.NPCS[beat.npc] : undefined;
        const at = story.AREAS[row ? row.area : beat.area];
        if (at?.placed) {
          focus.x = at.x + (row?.at[0] ?? 0);
          focus.z = at.z + (row?.at[1] ?? 0);
          seen = true;
        }
      }
      if (seen && (focus.x - ownEntity.x) ** 2 + (focus.z - ownEntity.z) ** 2 <= FOCUS_RANGE ** 2) scene.focus = focus;
    }

    // The hero stands while a cutscene plays.
    if (watching !== (quests.cutscene.now.peek() !== null)) {
      watching = !watching;
      mapLayout();
    }
    // The touch stick adds to the keys: a direction, as W A S D give one (the server walks at one speed).
    const f = watching ? 0 : (held.w || held.up ? 1 : 0) - (held.s || held.down ? 1 : 0) + stick.f;
    const r = watching ? 0 : (held.d || held.right ? 1 : 0) - (held.a || held.left ? 1 : 0) + stick.r;
    if (watching) goalOn = false;
    // A key, a cutscene or a dialogue takes the hero back from auto-walk (a guide only stays drawn).
    if (f !== 0 || r !== 0 || watching || quests.talk.peek() !== null) walk.interrupt();
    const st = engine!.input.state;
    // Over this frame the hero walked by the direction the last one set.
    const walks = !dead && ownEntity.action === 0 && (ownZFlags & (ZFLAG_DASHING | ZFLAG_HELD)) === 0;
    opts.hitches.hero(ctx.frameMs, ownMoved, st.moveX, st.moveY, walks);
    // Every frame, so a guide follows the hero walking by keys too; it steers only an auto-walk.
    const autoSteer = !dead && walk.frame(ownEntity.x, ownEntity.z, dt, st);
    // Auto hunt (auto-hunt.ts): the player's own keys, an auto-walk, death or a duel end it; a cutscene or a dialogue
    // holds it.
    if (huntOn.peek()) {
      // A click that walks up to a person or a quest object is the player's walk too.
      const errand = huntLive && goalOn && (goalTalk >= 0 || goalUse !== null);
      if (f !== 0 || r !== 0 || social.duelFoe() >= 0) stopHunt();
      else if (huntBack !== 0) huntReturnFrame();
      else if (dead) huntDied();
      else if (errand || (autoSteer && huntLive)) stopHunt();
      else if (!watching && quests.talk.peek() === null) huntFrame(dt);
    } else if (huntLive || huntBack !== 0) stopHunt();
    if (!dead && (f !== 0 || r !== 0)) {
      const cyaw = view.camera.yaw;
      const wx = -f * Math.sin(cyaw) + r * Math.cos(cyaw);
      const wz = -f * Math.cos(cyaw) - r * Math.sin(cyaw);
      const len = Math.hypot(wx, wz) || 1;
      st.moveX = wx / len;
      // A zone takes the stick as world (x, z) (`zone_input`): no flip, unlike the arena's y-up ground plane.
      st.moveY = wz / len;
    } else if (autoSteer) {
      // Auto-walk steers the same unit stick as the keys: never faster, and the server checks it alike.
      goalOn = false;
    } else if (!dead && goalOn) {
      // Click-to-move: steer at the goal; give up on arrival or after a second without getting closer (a wall).
      const gx = goalX - ownEntity.x;
      const gz = goalZ - ownEntity.z;
      const gd = Math.hypot(gx, gz);
      goalT += dt;
      const tk = goalTalk >= 0 ? slots[goalTalk] : undefined;
      if (goalTalk >= 0 && !tk) goalTalk = -1;
      if (tk) {
        // Walking up to a person: stop at talking range and open the talk.
        const td = Math.hypot(tk.x - ownEntity.x, tk.z - ownEntity.z);
        if (td <= TALK_RANGE - 0.5) {
          goalOn = false;
          const s = goalTalk;
          goalTalk = -1;
          talkNow(s, td);
        }
      }
      if (goalUse && !quests.stillWanted(goalUse)) goalUse = null;
      if (goalUse && Math.hypot(goalUse.x - ownEntity.x, goalUse.z - ownEntity.z) <= goalUse.r - USE_MARGIN) {
        // Walking up to a quest object: use it once in range.
        goalOn = false;
        const u = goalUse;
        goalUse = null;
        quests.useNow(u);
      }
      if (goalOn && gd < GOAL_REACHED) goalOn = false;
      else if (goalOn && gd < goalLastD - 0.5) {
        goalLastD = gd;
        goalT = 0;
      } else if (goalT > 1) goalOn = false;
      if (goalOn) {
        st.moveX = gx / gd;
        st.moveY = gz / gd;
      } else {
        st.moveX = 0;
        st.moveY = 0;
      }
    } else {
      goalOn = false;
      st.moveX = 0;
      st.moveY = 0;
    }
    if (f !== 0 || r !== 0) goalOn = false;
    engine!.input.sample(
      ownEntity.x - Math.sin(ownEntity.yaw) * 4,
      -(ownEntity.z + Math.cos(ownEntity.yaw) * 4),
      ownEntity.x,
      -ownEntity.z,
    );
    engine!.setCullRect(ownEntity.x, -ownEntity.z, 64, 64);
    plates.update(dt, plateActors, ownEntity.x, ownEntity.z, null);
    // Until the hero is in the frame there is no place to hear from.
    if (ownEntity !== ownFallback) {
      sound.listen(ownEntity, walkedFrom, ownMoved, scene.focus ?? null, scene.hour, hud.low.value, watching, dt);
    }
  };

  engine = await createEngine({
    canvas,
    renderer: adapter,
    rendererOptions: { dpr: window.devicePixelRatio, antialias: true, debug: false },
    sim: { tickHz, net: { url: ticket.serverUrl, ticket: ticketBytes(ticket.ticket) } },
    frameRate: opts.frameRate,
    onFrame,
    onFatal: opts.onFatal,
    onNet: (info) => {
      opts.hitches.link(info);
      netState = info.state;
      netClose = info.wsClose;
      if (info.zone) {
        ownId = info.zone.ownId;
        interpUs = info.zone.interpUs;
        snapJitterUs = info.zone.snapJitterUs;
        lateSamples = info.zone.extrapolated;
        heldSamples = info.zone.held;
        corrections = info.zone.corrections;
        rttUs = info.zone.rttUs;
        leadUs = info.zone.leadUs;
        serverTickHz = info.zone.tickHz || tickHz;
        // The server's clock rules the night; the device's only stands in until the welcome.
        if (info.zone.worldDayMs !== welcomeDayMs) {
          welcomeDayMs = info.zone.worldDayMs;
          dayOffset = welcomeDayMs - performance.now() + WORLD_DAY_MS;
        }
        social.tickRate(serverTickHz);
        if (info.state === NetState.Running) zoneGround.set(info.zone.terrain, info.zone.terrainSeed);
      }
      if (info.transfer && !transferHandled) {
        transferHandled = true;
        walk.unbind();
        fadeGoal = 0;
        opts.onTransfer(info.transfer);
      }
      if (fresh) {
        if (info.wsClose !== 0) return;
        fresh = false;
      }
      if (info.wsClose !== 0) {
        if (!lostTold && !info.transfer && !transferHandled) {
          lostTold = true;
          backDue = true;
          opts.onLost(finalClose(info.zone?.close ?? 0), versionClose(info.zone?.close ?? 0));
        }
      } else if (backDue && info.state === NetState.Running) {
        backDue = false;
        opts.onBack();
      }
    },
    onZone: {
      onOwner: onZoneOwner,
      onEvents: onZoneEvents,
      onInfo: onZoneInfo,
      onGear: (words, items) => {
        economy.onGear(words, items);
        resourceBar.setBranch(economy.branches.peek().main);
        glossFx.setBranch(economy.branches.peek().main);
        tamerFx.setBranch(economy.branches.peek().main);
      },
      onJournal: (words) => quests.onJournal(words),
      onBook: (words) => quests.onBook(words),
      onDialogue: (npc, node, choices) => quests.onDialogue(npc, node, choices),
      onChat: (line: ZoneChatLine) => social.onChat(line),
      onPath: (id, points, count, reached) => walk.onPath(id, points, count, reached),
      onGates: (id, gates, count, goal) => walk.onGates(id, gates, count, goal),
    },
  });

  const layout = (): void => {
    view.resize(canvas.clientWidth, canvas.clientHeight, devicePixelRatio);
    const ring = document.getElementById('map-ring');
    if (!ring) {
      view.setMapRect(0, 0, 0, 0);
      scraperHud.map(null, 0, 0);
      return;
    }
    const r = ring.getBoundingClientRect();
    const c = canvas.getBoundingClientRect();
    // A cutscene is the whole picture: the map in the corner goes too.
    const shown = hud.screen.value === 'game' && r.width > 0 && !watching;
    view.setMapRect(r.left - c.left + r.width / 2, r.top - c.top + r.height / 2, shown ? r.width / 2 - 3 : 0, r.width);
    // The Scrapers' blips live in the ring, over the disc (`scrapers-ui.tsx`).
    scraperHud.map(ring, shown ? r.width / 2 - 3 : 0, view.renderer.minimap.rect[3] ?? 0);
  };
  mapLayout = layout;
  // The story's objects stand in Hearthmere, as far as this hero has got.
  let storyIds: () => readonly string[] = () => [];
  let dropStory = (): void => {};
  // The duel grounds of the zone: fixed, so built once; the story's props are added to them.
  const grounds = new DuelGrounds(ticket.zone.key, (x, z) => view.surfaceAt(x, z));
  scene.grounds = grounds.centres;
  // What stands besides the figures: the duel grounds, the story's props and the ink chests.
  let storyList: readonly PencilEntity[] = [];
  const standing = (): void => {
    const ink = endgame.flood.props;
    scene.props = storyList.length || ink.length ? [...grounds.list, ...storyList, ...ink] : grounds.list;
  };
  endgame.flood.bind(
    sendAction,
    contentText,
    (x, z) => view.surfaceAt(x, z),
    (line) => social.announce(line),
  );
  endgame.golden.bind(contentText, (line) => social.announce(line));
  scene.inkChests = endgame.flood.blips;
  endgame.flood.onProps = standing;
  standing();
  if (ticket.zone.key === STORY_ZONE) {
    const props = new StoryProps((x, z) => view.surfaceAt(x, z));
    const mending = new Mending(quests.characterId);
    let shown: readonly PencilEntity[] | null = null;
    dropStory = effect(() => {
      props.update(quests.storySeen(mending));
      if (props.list === shown) return;
      shown = props.list;
      storyList = props.list;
      standing();
    });
    storyIds = () => props.ids;
  }
  // The camera view setting (camera-view.ts): applied at once on entry, then glides to each change.
  // The minimap follows its north-up switch from the same view.
  cam.apply(cameraView.peek(), true);
  const dropCamera = effect(() => {
    const v = cameraView.value;
    cam.apply(v, false);
    view.setMapNorthUp(v.mapNorth);
  });
  const observer = new ResizeObserver(layout);
  observer.observe(canvas);
  window.addEventListener('resize', layout);
  layout();
  engine.start();

  const makeDebugHooks = (): ZoneDebugHooks => {
    const at = { x: 0, y: 0, w: 0 };
    const screen = (e: PencilEntity): { sx: number; sy: number } => {
      const r = canvas.getBoundingClientRect();
      const seen = view.project(e.x, e.y + e.lift + e.height * e.scale * 0.5, e.z, at);
      return { sx: seen ? r.left + at.x * r.width : -1, sy: seen ? r.top + at.y * r.height : -1 };
    };
    const entities = (): DebugEntity[] =>
      activeEntities.map((e) => {
        const sl = entityToSlot.get(e) ?? -1;
        const def = e.kind === 'npc' ? (slotDefs[sl] ?? -1) : -1;
        return {
          slot: sl,
          gen: Math.max(0, slotGen[sl] ?? 0),
          kind: e.kind,
          name: slotNames[sl] ?? '',
          def,
          key:
            def >= 0
              ? (content.NPC_KEYS[def] ?? '')
              : e.kind === 'monster'
                ? (content.MONSTER_KEYS[slotDefs[sl] ?? -1] ?? '')
                : '',
          role: def >= 0 ? (content.NPC_ROLE[def] ?? -1) : -1,
          archetype: e.archetype,
          action: e.action,
          actionT: e.actionT,
          x: e.x,
          z: e.z,
          ...screen(e),
        };
      });
    return {
      send: (action) => sendAction(action),
      touch: talkTo,
      interact: () => quests.interact(scene.player.x, scene.player.z),
      quests: () => ({ ...quests.state(), props: storyIds() }),
      moveTo: (x, z) => walkTo(x, z),
      where: () => ({ x: scene.player.x, z: scene.player.z }),
      pose: (out) => {
        out[0] = scene.player.x;
        out[1] = scene.player.z;
        out[2] = view.camera.target[0] ?? 0;
        out[3] = view.camera.target[2] ?? 0;
        out[4] = corrections;
        out[5] = currentTick;
      },
      screenAt: (x, z, y) => {
        const r = canvas.getBoundingClientRect();
        const seen = view.project(x, ground(x, z) + y, z, at);
        return { sx: seen ? r.left + at.x * r.width : -1, sy: seen ? r.top + at.y * r.height : -1 };
      },
      target: (slot, pursue) => {
        const picked = slots[slot];
        if (!picked) return false;
        // As a click does: the hotbar aims its casts at the client's target (a player is never a server target).
        if (picked.kind === 'player') {
          targetPlayer(slot);
          return true;
        }
        targetSlot = slot;
        targetGen = Math.max(0, slotGen[slot] ?? 0);
        scene.target = picked;
        sendAction({ kind: 'target', entity: slot, generation: targetGen, pursue });
        return true;
      },
      entities,
      tick: () => currentTick,
      targetSlot: () => targetSlot,
      events: (words, count) => onZoneEvents(words, count),
      tally: (words) => {
        fakeTally = words;
        // The server sends an owner frame only when something changed.
        if (lastOwner) onZoneOwner(lastOwner);
      },
      crowd: (n, x, z, geared) => {
        debugCrowd.length = 0;
        crowdX = x;
        crowdZ = z;
        const classes = content.CLASS_KEYS.length;
        for (let i = 0; i < n; i++) {
          if (i % 3 === 2) {
            const def = i % content.PET_KEYS.length;
            const pet = makeEntity('monster', content.PET_KEYS[def] ?? 'blotmastiff');
            applyLookAndColors(pet, KIND_PET, def, 0, 0, 0);
            debugCrowd.push(pet);
          } else {
            const e = makeEntity('player', 'humanoid');
            applyHeroLook(e, i % classes, ((i * 3) % 8) | (((i * 5) % 8) << 8), 1 + (i % 4), i & 0x3f);
            // Geared: every avatar wears the hero's outfit (the gear pass draws it, docs/content/variety.md).
            if (geared) e.outfit = scene.player.outfit;
            debugCrowd.push(e);
          }
        }
        return debugCrowd.length;
      },
      pinHour: (hour) => {
        pinnedHour = hour >= 0 ? Math.min(hour, 23.99) : -1;
      },
      netFault: (op, ms) => engine?.netFault(op, ms),
      probe: () => ({
        tier: engine?.tier ?? '',
        netState,
        netClose,
        ownId,
        interpMs: interpUs / 1000,
        snapJitterMs: snapJitterUs / 1000,
        lateSamples,
        heldSamples,
        corrections,
        rttMs: rttUs / 1000,
        leadMs: leadUs / 1000,
        moveSpeed,
        tick: currentTick,
        x: scene.player.x,
        y: scene.player.y,
        z: scene.player.z,
        yaw: view.camera.yaw,
        pitch: view.camera.pitch,
        distance: view.camera.distance,
        entities: activeEntities.length,
        dead,
        target: targetSlot,
        mobs: entities().filter((e) => e.kind === 'monster' || e.kind === 'player'),
        npcs: entities().filter((e) => e.kind === 'npc'),
        drops: entities().filter((e) => e.kind === 'drop'),
        walk: walk.debugState(),
        hunt: {
          on: huntOn.peek(),
          live: huntLive,
          back: huntBack,
          deaths: huntDeaths,
          kills: huntStats.kills.peek(),
          xp: huntStats.xp.peek(),
          gold: huntStats.gold.peek(),
          items: huntStats.items.peek(),
        },
        openings: openings.marked(),
        loadedShot: hud.resLoaded.peek(),
        tethers: tethers.size,
      }),
    };
  };

  const inView = (): boolean =>
    heroSeen && (zonePrefix(ticket.zone.key) === 'ow' || (netState === NetState.Running && !zoneGround.loading));

  const handle: MmoZoneHandle = {
    respawn: () => sendAction({ kind: 'respawn' }),
    travel: (zx, zz) => {
      walk.stop();
      sendAction({ kind: 'travel', zx, zz });
    },
    setFrameRate: (fps) => engine?.setFrameRate(fps),
    setImpactMotion: (on) => {
      view.impactMotion = on;
    },
    setHealthBars: (on) => {
      avatarPlates.bars = on;
    },
    setOwnBar: (on) => {
      avatarPlates.ownBar = on;
    },
    setHideScraperTaunts: (on) => {
      scrapers.hideTalk = on;
    },
    useSlot,
    procSlot: (i) => {
      procUntil[i] = scene.time + PROC_S;
    },
    attack,
    clearTarget,
    cycleTarget,
    evade,
    tapAt: (cx, cy) => {
      const r = canvas.getBoundingClientRect();
      mx = (cx - r.left) / Math.max(1, r.width);
      my = (cy - r.top) / Math.max(1, r.height);
      touchDown = true;
      handleClick(false);
    },
    layout,
    interact: () => !dead && quests.interact(scene.player.x, scene.player.z),
    where: () => ({ x: scene.player.x, z: scene.player.z }),
    inView,
    onScreen: () => inView() && view.groundPending === 0,
    mapFrame,
    reconnect: (next) => {
      if (!engine || next.instanceId !== ticket.instanceId || next.serverUrl !== ticket.serverUrl) return false;
      // A fresh join: the avatar may come back in another slot and every entity is sent again in full, so what the
      // page knew of each slot (names, defs, looks, the asked-for info) is forgotten.
      slotGen.fill(-1);
      scrapers.reset();
      infoReqGen.fill(-1);
      ownId = 0;
      resourceFx.reset();
      branchFx.reset();
      emberFx.reset();
      glossFx.reset();
      tamerFx.reset();
      striderFx.reset();
      openings.reset();
      tethers.clear();
      targetSlot = -1;
      lostTold = false;
      fresh = true;
      backDue = true;
      engine.netReconnect(next.serverUrl, ticketBytes(next.ticket));
      return true;
    },
    dispose: () => {
      stopHunt();
      zoneGround.dispose();
      social.leftZone(ticket.zone.key, mapFrame.x, mapFrame.z);
      social.heroAt = null;
      social.onShareWalk = null;
      social.onSay = null;
      social.hidesSay = null;
      social.onFollow = null;
      social.onTargetMember = null;
      social.findAvatar = null;
      social.onWalkToAvatar = null;
      bubbles.dispose();
      scraperHud.dispose();
      dropStory();
      dropCamera();
      cam.release();
      observer.disconnect();
      window.removeEventListener('resize', layout);
      window.clearTimeout(pressTimer);
      canvas.removeEventListener('pointerdown', onDown);
      canvas.removeEventListener('pointerup', onUp);
      canvas.removeEventListener('pointercancel', onUp);
      canvas.removeEventListener('pointermove', onMove);
      canvas.removeEventListener('pointermove', onMove);
      canvas.removeEventListener('pointerleave', onLeave);
      canvas.removeEventListener('contextmenu', onContextMenu);
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('keyup', onKeyUp);
      document.removeEventListener('visibilitychange', onVisibility);
      economy.dispose();
      endgame.dispose();
      quests.dispose();
      walk.unbind();
      avatarPlates.dispose();
      dropLabels.dispose();
      questMarks.dispose();
      questGlow.dispose();
      impact.dispose();
      tethers.clear();
      engine?.dispose();
    },
  };
  if (import.meta.env.VITE_DEBUG_TOOLS === '1') handle.debug = makeDebugHooks();
  return handle;
}
