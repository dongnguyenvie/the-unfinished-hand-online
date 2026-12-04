// What the zone sounds like (docs/audio.md has the table): zone events to sounds, the own hero's steps, heartbeat and
// resource, the companions, meditation, and the scape of where the hero stands, or of the boss being fought. `listen`
// and `pet` run every frame and allocate nothing; `event` writes one reused payload, which a sound reads before `play`
// returns.
import { content, story } from '@repo/contract';
import { ZONE_OWNER } from '@repo/engine';
import type { PencilEntity, PencilView } from '@repo/renderer-three/pencil';

import { bossScape, CUE_SOUNDS, FAMILY_CUES, gameAudio, scapeFor, zonePrefix, type Scape } from '../../shared/audio';
import { QUEST_CODE } from './endgame';
import { AGGRESSOR, RED_NAME } from './pk';
import { HUNT } from './scrapers';

/** `ZoneEventKind` codes (rb_sim_world::zone::ZoneEventKind) that make a sound. */
const EV = {
  telegraph: 0,
  damage: 1,
  miss: 2,
  monsterDied: 3,
  levelUp: 6,
  avatarDied: 7,
  avatarRespawned: 8,
  monsterSpawned: 9,
  alert: 10,
  special: 11,
  enraged: 13,
  attuned: 14,
  lootDropped: 16,
  pickup: 17,
  bagFull: 18,
  opResult: 19,
  found: 20,
  boon: 21,
  nightfall: 22,
  daybreak: 23,
  recovered: 25,
  masteryUp: 26,
  meditation: 27,
  trade: 28,
  quest: 29,
  transferRefused: 30,
  skillCast: 32,
  evade: 33,
  tonic: 34,
  blast: 35,
  chain: 36,
  pkMode: 37,
  pvpRefused: 38,
  pkKill: 39,
  duel: 40,
  vendetta: 41,
  petSummoned: 42,
  petHurt: 43,
  petFell: 44,
  petMend: 45,
  petOrder: 46,
  hunt: 54,
} as const;

/** `event_flags`. */
const FROM_MONSTER = 1 << 0;
const TO_MONSTER = 1 << 1;
const CRIT = 1 << 2;
const DOT = 1 << 3;
const BLOCKED = 1 << 4;
const QUIET = 1 << 5;

/** `SpecialKind` indices with a sound beyond the wind-up. */
const SPECIAL_CHARGE = 1;
const SPECIAL_CLOUD = 2;
const SPECIAL_SHOT = 3;
const SPECIAL_SLAM = 4;
const SPECIAL_VOLLEY = 6;
/** The archetype whose charge is a roll and whose slam is a burst of quills (shared/audio/quill-sounds.ts). */
const QUILLED = 'bristlehog';
/** `telegraph_shape::LANE`. */
const LANE = 1;
/** `discover::found`. */
const FOUND_KINDS = ['site', 'land', 'cache', 'stones', 'beacon'] as const;
const FOUND_LAND = 1;
/** `DropPayload::kind`. */
const LOOT_ITEM = 1;
/** `Rarity` indices. */
const RARE = 2;
const LEGENDARY = 3;
/** `trade_event`, and the sound of each step of a table (the rest are handled apart). */
const TRADE_ASKED = 0;
const TRADE_DONE = 5;
const TRADE_CANCELLED = 6;
const TRADE_REFUSED = 7;
const TRADE_STEPS: readonly (string | undefined)[] = [
  undefined,
  'trade:open',
  'trade:offer',
  'trade:lock',
  'trade:lock',
];
/** `quest_code` (the others are in endgame.ts `QUEST_CODE`), and the sound of each of our own quest's steps. */
const QUEST_SOUNDS: Readonly<Record<number, string>> = {
  0: 'quest:accept',
  1: 'quest:step',
  2: 'quest:progress',
  3: 'quest:ready',
  4: 'quest:complete',
  5: 'quest:fail',
  7: 'deny',
  8: 'quest:offer',
  13: 'title:earned',
  23: 'item:key',
};
const QUEST_CUE = 9;
const QUEST_EVENT_START = 14;
const QUEST_EVENT_END = 15;
const QUEST_PUZZLE = 20;
/** `OpResult` op codes (`vendors::OP_MARKET`, `mail`): the market clerk and the mailbox. */
const OP_MARKET = 0x0500;
const OP_MAIL_TAKE = 0x0510;
const OP_MAIL_ARRIVED = 0x0511;
const MARKET_SOUNDS: readonly (string | undefined)[] = ['market:list', 'market:buy', 'market:cancel'];
/** `mail.kind` of the gold for a sold listing. */
const MAIL_MARKET_SALE = 0;
/** `pvp::duel_code`. */
const DUEL_INVITED = 0;
const DUEL_DECLINED = 1;
const DUEL_COUNTDOWN = 2;
const DUEL_FIGHT = 3;
const DUEL_WON = 4;
/** `PkMode` events: `flags` switched, channel started, channel broken off. */
const PK_SWITCHED = 0;
const PK_CHANNEL = 1;
const RANK_BOSS = 2;
/** `NO_WIRE`: an event of the whole zone names no avatar. */
const NOBODY = 0xffff;
/** A boss this far from the listener is being fought; its theme ends past `BOSS_FAR` or this long without a sign. */
const BOSS_NEAR = 30;
const BOSS_FAR = 42;
const BOSS_HOLD = 10;
/**
 * A monster may notice us on the tick it appears, before its figure is drawn: its alert then waits this long for a
 * figure this near the event. At most `ALERTS` wait at once.
 */
const ALERT_WAIT = 0.5;
const FIGURE_NEAR = 4;
const ALERTS = 4;

const ELEMENTS = ['physical', 'fire', 'frost', 'storm', 'poison', 'shadow'] as const;
/** The voices the reference gives its creatures; ours take one by their figure. */
const VOICES = ['sproutling', 'puffcap', 'bristlehog', 'wisp', 'cragling', 'shellsnap'] as const;
/** How loud another player's own sounds are beside ours. */
const OTHERS = 0.6;
/** Biomes whose ground is not grass, for footsteps. */
const SURFACES: Readonly<Record<string, string>> = {
  frost: 'snow',
  crypt: 'stone',
  cave: 'stone',
  highland: 'stone',
  cinder: 'stone',
  shore: 'sand',
  amberwood: 'leaves',
  marsh: 'mud',
};
/** Seconds between two looks at the ground (biome, town, site). */
const SURVEY_EVERY = 1;
/** Seconds between two heartbeats while low on health. */
const HEARTBEAT = 1.6;
/** Seconds between two breaths of a meditating hero. */
const BREATH = 6;
/** `zaction::ATTACK`, a companion's attack in the frame. */
export const ZACTION_ATTACK = 1;
/** Roster entries of the owner message (`pets::PET_SLOTS`). */
const PET_ENTRIES = 3;
/** Milliseconds between two "not enough" sounds of a held key, and between two level up fanfares. */
const EMPTY_GAP = 450;
const LEVEL_GAP = 1500;
/** The longest a channelled skill is heard for. */
const CHANNEL_MAX = 12;

/** The names of every class's sounds (class-voices.ts), by `CLASS_KEYS` row, built once. */
const named = (prefix: string): readonly string[] => content.CLASS_KEYS.map((c) => `${prefix}:${c}`);
const HIT = named('hit');
const CHANNEL = named('channel');
const GAIN = named('resource:gain');
const FULL = named('resource:full');
const EMPTY = named('resource:empty');
const LEVEL = named('levelup');

const voices = new Map<string, string>();
function voiceFor(archetype: string): string {
  let v = voices.get(archetype);
  if (v === undefined) {
    if ((VOICES as readonly string[]).includes(archetype)) v = archetype;
    else {
      let h = 0;
      for (let i = 0; i < archetype.length; i++) h = (h * 31 + archetype.charCodeAt(i)) >>> 0;
      v = VOICES[h % VOICES.length] as string;
    }
    voices.set(archetype, v);
  }
  return v;
}

/** A boss's voice is its own: a pitch from its figure, the same every time. */
const bossPitches = new Map<string, number>();
function bossPitch(archetype: string): number {
  let p = bossPitches.get(archetype);
  if (p === undefined) {
    let h = 0;
    for (let i = 0; i < archetype.length; i++) h = (h * 31 + archetype.charCodeAt(i)) >>> 0;
    p = 0.78 + (h % 11) * 0.045;
    bossPitches.set(archetype, p);
  }
  return p;
}

export interface ZoneAudioOptions {
  view: PencilView;
  zoneKey: string;
  /** Wire slot to figure; read at each event. */
  slots: readonly (PencilEntity | null)[];
  /** The hero's class key. */
  heroClass: string;
}

export class ZoneAudio {
  private readonly view: PencilView;
  private readonly slots: readonly (PencilEntity | null)[];
  private readonly prefix: string;
  /** The reused payload and its parts. */
  private readonly at = { x: 0, z: 0 };
  private readonly target = { x: 0, z: 0, kind: 'monster', guard: false, hp: 1, elite: false };
  private readonly p: {
    at: { x: number; z: number } | null;
    gain: number;
    delay: number;
    [field: string]: unknown;
  } = { at: null, gain: 1, delay: 0 };
  private surveyIn = 0;
  private land = '';
  private town = false;
  private pendingLand = '';
  private pendingTown = false;
  private site = '';
  private beatIn = 0;
  private surveyed = false;
  /** Seconds from the last Telegraph event to its end: a Special event follows its own. */
  private warned = 0;
  /** The hero sits in meditation, and the seconds to its next breath. */
  private sitting = false;
  private breathIn = 0;
  /** The hero's `CLASS_KEYS` row. */
  private readonly ownClass: number;
  /** The class row each avatar slot last cast as, -1 unknown: a blow carries no class. */
  private readonly classOf: Int8Array;
  /** The hero's resource and its bar, -1 before the first owner message. */
  private resource = -1;
  private maxResource = 1;
  /** It was under half since it was last full. */
  private sagged = false;
  private emptyAt = -Infinity;
  private levelAt = -Infinity;
  /** Wire slots of the own companions, -1 for none. */
  private readonly ownPets = new Int32Array(PET_ENTRIES).fill(-1);
  /** Each slot's companion action and its phase in the last frame, to hear an attack begin. */
  private readonly petAction: Uint8Array;
  private readonly petPhase: Float32Array;
  /** The scape of the ground, and the boss being fought over it. */
  private ground: Scape | null = null;
  private bossFor = 0;
  private bossSlot = -1;
  /** The own name colour bits last seen, -1 before the first look. */
  private nameBits = -1;
  /** Alerts waiting for their figure; a slot of -1 is free. */
  private readonly alerts = Array.from({ length: ALERTS }, () => ({ slot: -1, x: 0, z: 0, left: 0 }));

  constructor(opts: ZoneAudioOptions) {
    this.view = opts.view;
    this.slots = opts.slots;
    this.prefix = zonePrefix(opts.zoneKey);
    this.ownClass = (content.CLASS_KEYS as readonly string[]).indexOf(opts.heroClass);
    this.classOf = new Int8Array(opts.slots.length).fill(-1);
    this.petAction = new Uint8Array(opts.slots.length);
    this.petPhase = new Float32Array(opts.slots.length);
    const s = gameAudio.state;
    s.world = opts.view.world;
    s.dead = false;
    s.paused = false;
  }

  /**
   * Every frame: where the hero is heard from (`focus` while a cutscene looks elsewhere), a step at each footfall of
   * the figure's walk, the heartbeat and, once a second, what the ground is like.
   */
  listen(
    hero: PencilEntity,
    walkedFrom: number,
    moved: number,
    focus: { x: number; z: number } | null,
    hour: number,
    low: boolean,
    paused: boolean,
    dt: number,
  ): void {
    const s = gameAudio.state;
    const ear = focus ?? hero;
    s.listener.x = ear.x;
    s.listener.z = ear.z;
    s.listener.yaw = this.view.camera.yaw;
    s.hour = hour;
    s.env.night = this.view.env.night;
    s.dead = hero.dead;
    s.paused = paused;

    // A footfall is half a turn of the walk cycle, so steps match the legs. A jump of the position is not a walk.
    if (!hero.dead && moved > 0 && moved < 2 && Math.floor(walkedFrom / Math.PI) !== Math.floor(hero.walk / Math.PI)) {
      this.step(hero.x, hero.z);
    }

    this.beatIn -= dt;
    if (low && !hero.dead && this.beatIn <= 0) {
      this.beatIn = HEARTBEAT;
      this.play('lowhealth');
    }

    if (this.sitting && !hero.dead) {
      this.breathIn -= dt;
      if (this.breathIn <= 0) {
        this.breathIn = BREATH;
        this.play('meditate:tick');
      }
    }

    this.surveyIn -= dt;
    if (this.surveyIn <= 0) {
      this.surveyIn = SURVEY_EVERY;
      this.survey(hero.x, hero.z);
    }

    if (this.bossFor > 0) {
      this.bossFor -= dt;
      const boss = this.slots[this.bossSlot];
      if (hero.dead || !boss || boss.rank !== RANK_BOSS || boss.dead) this.bossFor = 0;
      else if (Math.hypot(boss.x - ear.x, boss.z - ear.z) > BOSS_FAR) this.bossFor = 0;
    }
    const scape = this.bossFor > 0 ? bossScape(this.prefix) : this.ground;
    if (scape) s.scape = scape;

    for (let i = 0; i < ALERTS; i++) {
      const waiting = this.alerts[i];
      if (!waiting || waiting.slot < 0) continue;
      waiting.left -= dt;
      const m = this.figureAt(waiting.slot, waiting.x, waiting.z);
      if (!m && waiting.left > 0) continue;
      this.alerted(waiting.slot, m, waiting.x, waiting.z);
      waiting.slot = -1;
    }
  }

  /** The monster figure of `slot`, when it is the one at (x, z): the slot may still hold an earlier monster. */
  private figureAt(slot: number, x: number, z: number): PencilEntity | null {
    const m = this.slots[slot];
    return m && m.kind === 'monster' && !m.dead && Math.hypot(m.x - x, m.z - z) < FIGURE_NEAR ? m : null;
  }

  private alert(slot: number, x: number, z: number): void {
    const m = this.figureAt(slot, x, z);
    const free = m ? null : this.alerts.find((w) => w.slot < 0);
    if (!free) {
      this.alerted(slot, m, x, z);
      return;
    }
    free.slot = slot;
    free.x = x;
    free.z = z;
    free.left = ALERT_WAIT;
  }

  /** A monster noticed someone: a boss's war cry, its family's, or the plain call. */
  private alerted(slot: number, m: PencilEntity | null, x: number, z: number): void {
    const family = m && FAMILY_CUES[m.archetype];
    if (m?.rank === RANK_BOSS) this.engage(slot);
    else if (family) gameAudio.play(family.aggro, this.creature(m, x, z));
    else gameAudio.play('monster:alert', this.monster(m, x, z));
  }

  /** The own name's colour, from the hero's zone flags: it sounds when the name turns orange or red. */
  ownFlags(zflags: number): void {
    const bits = zflags & (RED_NAME | AGGRESSOR);
    if (bits === this.nameBits) return;
    const gained = this.nameBits < 0 ? 0 : bits & ~this.nameBits;
    this.nameBits = bits;
    if (gained & RED_NAME) this.play('pk:red');
    else if (gained & AGGRESSOR) this.play('pk:aggressor');
  }

  /** A sign of a boss's fight near by: its theme starts or goes on, and a new fight begins with its war cry. */
  private engage(slot: number): void {
    const m = this.slots[slot];
    if (!m || m.kind !== 'monster' || m.rank !== RANK_BOSS || m.dead) return;
    const ear = gameAudio.state.listener;
    if (Math.hypot(m.x - ear.x, m.z - ear.z) > BOSS_NEAR) return;
    if (this.bossFor <= 0 || this.bossSlot !== slot) gameAudio.play('boss:aggro', this.creature(m, m.x, m.z));
    this.bossFor = BOSS_HOLD;
    this.bossSlot = slot;
  }

  /** Every owner message: the hero's resource and which companions are its own. */
  owner(w: Uint32Array, resource: number, max: number): void {
    for (let i = 0; i < PET_ENTRIES; i++) {
      const id = (w[ZONE_OWNER.PET + i * 3] ?? 0xffff) & 0xffff;
      this.ownPets[i] = id === 0xffff ? -1 : id;
    }
    const was = this.resource;
    this.resource = resource;
    this.maxResource = Math.max(1, max);
    const fill = resource / this.maxResource;
    if (was >= 0 && !gameAudio.state.dead) {
      if (fill >= 0.999 && this.sagged) {
        this.sagged = false;
        this.classSound(FULL, this.ownClass);
      }
      // Run dry by spending, not by a slow decay.
      if (fill < 0.1 && was / this.maxResource >= 0.1 && was - resource >= this.maxResource * 0.05) this.empty();
    }
    if (fill < 0.5) this.sagged = true;
  }

  /** The hero pressed a bar slot holding `skill`; `ready` is false while it cools down. */
  press(skill: number, ready: boolean): void {
    const cost = story.SKILLS[skill]?.params.cost ?? 0;
    // The bar's number is rounded: within half a point the server decides.
    if (ready && this.resource >= 0 && cost > this.resource + 0.5) this.empty();
  }

  /** Every frame for each companion in view: its attack is heard as it begins. */
  pet(slot: number, e: PencilEntity, action: number, phase: number): void {
    const began =
      action === ZACTION_ATTACK &&
      (this.petAction[slot] !== ZACTION_ATTACK || phase < (this.petPhase[slot] as number) - 0.5);
    this.petAction[slot] = action;
    this.petPhase[slot] = phase;
    if (began) this.petSound('pet:attack', e.archetype, e.x, e.z, this.isOwnPet(slot));
  }

  /** A patch of ground at (x, z) is harmful for `seconds`. */
  hazard(x: number, z: number, seconds: number): void {
    this.spot(x, z, 0);
    this.p.life = seconds;
    gameAudio.play('hazard:cloud', this.p);
  }

  private isOwnPet(slot: number): boolean {
    return this.ownPets[0] === slot || this.ownPets[1] === slot || this.ownPets[2] === slot;
  }

  /** A companion's sound where it stands, quieter for another tamer's. */
  private petSound(name: string, pet: string, x: number, z: number, mine: boolean): void {
    this.spot(x, z, 0);
    this.at.x = x;
    this.at.z = z;
    this.p.at = this.at;
    this.p.gain = mine ? 1 : OTHERS;
    this.p.pet = pet;
    gameAudio.play(name, this.p);
  }

  private classSound(names: readonly string[], cls: number): void {
    const name = names[cls];
    if (name) this.play(name);
  }

  private empty(): void {
    const now = performance.now();
    if (now - this.emptyAt < EMPTY_GAP) return;
    this.emptyAt = now;
    this.classSound(EMPTY, this.ownClass);
  }

  private step(x: number, z: number): void {
    const water = this.view.world.waterDepth(x, z) > 0;
    let surface = water ? 'water' : (SURFACES[this.land] ?? 'grass');
    if (!water) {
      if (this.prefix !== 'ow' && this.prefix !== 'ar') surface = 'stone';
      else if (this.town) surface = 'stone';
    }
    this.reset();
    this.p.water = water;
    this.p.surface = surface;
    gameAudio.play('step', this.p);
  }

  private survey(x: number, z: number): void {
    const land = this.view.biomeAt(x, z).id;
    const site = this.prefix === 'ow' ? this.view.siteAt(x, z) : null;
    const town = site?.kind === 'town' || site?.kind === 'market';
    // A change of land counts once it is seen twice, so a walk along a border does not flip the music.
    if (!this.surveyed || (land === this.pendingLand && town === this.pendingTown)) {
      this.land = land;
      this.town = town;
      this.ground = scapeFor(this.prefix, land, town);
    }
    this.pendingLand = land;
    this.pendingTown = town;
    const name = site?.name ?? '';
    if (this.surveyed && name && name !== this.site) this.play('site:enter');
    this.site = name;
    this.surveyed = true;
  }

  /** One zone event, as `onZoneEvents` decodes it. `own` is the hero's wire id. */
  event(
    kind: number,
    flags: number,
    actor: number,
    other: number,
    x: number,
    z: number,
    a: number,
    b: number,
    value: number,
    own: number,
  ): void {
    const mine = actor === own;
    switch (kind) {
      case EV.damage:
        // `a` is the element index.
        this.damage(flags, actor, other, x, z, a, own);
        break;
      case EV.miss:
        if (other === own && (flags & TO_MONSTER) === 0) {
          this.reset();
          this.p.target = this.targetAt(x, z, 'player');
          this.p.text = 'Dodged';
          gameAudio.play('miss', this.p);
        }
        break;
      case EV.monsterDied:
        this.died(actor, x, z);
        break;
      case EV.alert:
        this.alert(actor, x, z);
        break;
      case EV.special: {
        this.engage(actor);
        const m = this.slots[actor];
        if (m?.archetype === QUILLED && (value === SPECIAL_CHARGE || value === SPECIAL_SLAM)) {
          this.creature(m, x, z);
          gameAudio.play(value === SPECIAL_SLAM ? 'quill:rattle' : 'quill:tuck', this.p);
          this.p.delay = this.warned;
          gameAudio.play(value === SPECIAL_SLAM ? 'quill:burst' : 'quill:roll', this.p);
          break;
        }
        const family = m && FAMILY_CUES[m.archetype];
        if (m?.rank === RANK_BOSS) gameAudio.play('boss:attack', this.creature(m, x, z));
        else if (family) gameAudio.play(family.attack, this.creature(m, x, z));
        else gameAudio.play('monster:special', this.monster(m, x, z));
        if (value === SPECIAL_SHOT || value === SPECIAL_VOLLEY) {
          // The same monster's voice, once the wind-up has sounded.
          this.monster(m, x, z);
          this.p.delay = 0.35;
          gameAudio.play('monster:shot', this.p);
        } else if (value === SPECIAL_CLOUD) {
          this.spot(x, z, 0.4);
          this.p.life = 3;
          gameAudio.play('hazard:cloud', this.p);
        } else if (value === SPECIAL_CHARGE) {
          this.spot(x, z, 0.3);
          gameAudio.play('charge:dust', this.p);
        }
        break;
      }
      case EV.telegraph:
        this.engage(actor);
        // It sounds when it lands, `b` seconds from now.
        this.warned = Math.max(0, Math.min(4, b));
        // A quilled hog's roll sounds with its Special event, which comes right after this one.
        if (value === LANE && this.slots[actor]?.archetype === QUILLED) break;
        this.spot(x, z, this.warned);
        this.p.heavy = a >= 3;
        gameAudio.play(value === LANE ? 'charge:dust' : 'slam', this.p);
        break;
      case EV.monsterSpawned:
        // `other` is the rank.
        if (other === RANK_BOSS) this.playAt('boss:spawn', x, z, 1);
        break;
      case EV.enraged:
        // A boss's next phase.
        this.engage(actor);
        gameAudio.play('boss:phase', this.creature(this.slots[actor], x, z));
        break;
      case EV.skillCast:
        // `a, b` is the aim point.
        this.cast(value, mine, x, z, a, b);
        if (actor < this.classOf.length) this.classOf[actor] = content.SKILL_INFO[value]?.[3] ?? -1;
        break;
      case EV.blast:
        this.spot(x, z, 0);
        this.p.element = ELEMENTS[value] ?? 'fire';
        this.p.heavy = a >= 3;
        gameAudio.play('blast', this.p);
        break;
      case EV.chain:
        this.playAt('chain', x, z, mine ? 1 : OTHERS);
        break;
      case EV.evade:
        this.own('evade', mine, x, z);
        break;
      case EV.tonic:
        this.own('drink', mine, x, z);
        if (mine) {
          this.reset();
          this.p.focus = value === 1;
          gameAudio.play('heal', this.p);
        }
        break;
      case EV.levelUp:
        if (!mine) this.playAt('levelup', x, z, OTHERS);
        // Many levels at once are one fanfare.
        else if (performance.now() - this.levelAt >= LEVEL_GAP) {
          this.levelAt = performance.now();
          this.play('levelup');
          this.classSound(LEVEL, this.ownClass);
        }
        break;
      case EV.masteryUp:
        if (mine) this.play('levelup');
        break;
      case EV.meditation:
        // `value` 1 sat down, 0 got up. Only our own breathing is heard.
        if (mine) {
          this.sitting = value === 1;
          this.breathIn = BREATH;
        }
        this.own(value === 1 ? 'meditate:start' : 'meditate:end', mine, x, z);
        break;
      case EV.avatarDied:
        if (mine) this.play('player:died');
        break;
      case EV.avatarRespawned:
        if (mine) this.play('player:respawn');
        break;
      case EV.attuned:
        if (mine) this.play('attune');
        break;
      case EV.lootDropped:
        // One sound per rarity from rare up, as the beams over them (drop-beams.ts).
        if (mine && flags === LOOT_ITEM && b >= RARE)
          this.play(b > LEGENDARY ? 'item:unique' : b === LEGENDARY ? 'item:legendary' : 'item:rare');
        break;
      case EV.pickup:
        if (mine) {
          this.reset();
          this.p.rare = flags === LOOT_ITEM && b >= RARE;
          gameAudio.play('pickup', this.p);
        }
        break;
      case EV.bagFull:
        if (mine) this.play('deny');
        break;
      case EV.opResult:
        if (mine) this.opResult(value, flags, a);
        break;
      case EV.found:
        if (!mine) break;
        this.reset();
        if (value === FOUND_LAND) {
          this.p.mark = b === 1;
          gameAudio.play('land', this.p);
        } else {
          this.p.kind = FOUND_KINDS[value] ?? 'site';
          gameAudio.play('found', this.p);
        }
        break;
      case EV.boon:
        if (mine) this.play('boon');
        break;
      case EV.nightfall:
        this.play('nightfall');
        break;
      case EV.daybreak:
        this.play('daybreak');
        break;
      case EV.recovered:
        if (mine) this.play('recovered');
        break;
      case EV.trade:
        if (mine || other === own) this.trade(value, mine, other === own);
        break;
      case EV.quest:
        this.quest(value, mine, actor === NOBODY, b);
        break;
      case EV.pkMode:
        if (!mine) break;
        if (flags === PK_CHANNEL) this.play('pk:channel');
        else if (flags !== PK_SWITCHED) this.play('deny');
        else this.play(value === 0 ? 'pk:peace' : 'pk:flag');
        break;
      case EV.pkKill:
        // `value` is the PK points the killer gained, 0 for a lawful kill.
        if (mine) this.play(value > 0 ? 'pk:murder' : 'pk:kill');
        else if (other === own) this.play('pk:slain');
        break;
      case EV.duel:
        if (mine || other === own) this.duel(value, mine, other === own);
        break;
      case EV.vendetta:
        if (!mine && other !== own) break;
        if (value === 0) this.play('pk:vendetta');
        else if (mine) this.play('pk:vendetta:done');
        break;
      case EV.hunt:
        // A Scraper's warning (mmo.md §11.9): somebody is after the hero, as a vendetta on us says it. The words and
        // the toast are `scrapers-ui.tsx`'s.
        if (mine && value === HUNT.warned) this.play('pk:vendetta');
        break;
      case EV.transferRefused:
      case EV.pvpRefused:
        if (mine) this.play('deny');
        break;
      case EV.petSummoned:
      case EV.petFell:
        // `value` is the `pets.json` row, `actor` the tamer. Our own sketching is centred, as our actions are.
        this.petSound(
          kind === EV.petSummoned ? 'pet:summon' : 'pet:fell',
          content.PET_KEYS[value] ?? '',
          mine ? gameAudio.state.listener.x : x,
          mine ? gameAudio.state.listener.z : z,
          mine,
        );
        break;
      case EV.petHurt:
        // `other` is the companion.
        if (flags & (QUIET | DOT)) break;
        this.petSound('pet:hurt', this.slots[other]?.archetype ?? '', x, z, this.isOwnPet(other));
        break;
      case EV.petMend:
        this.petSound('pet:mend', this.slots[actor]?.archetype ?? '', x, z, this.isOwnPet(actor));
        break;
      case EV.petOrder:
        // Only the tamer is told.
        if (!mine) break;
        this.reset();
        this.p.order = value;
        gameAudio.play('pet:command', this.p);
        break;
    }
  }

  /** A monster fell: its family's or a boss's last cry, and what a boss's fall means here. */
  private died(slot: number, x: number, z: number): void {
    const m = this.slots[slot];
    const boss = m?.rank === RANK_BOSS;
    const family = m && FAMILY_CUES[m.archetype];
    if (boss) gameAudio.play('boss:death', this.creature(m, x, z));
    else if (family) gameAudio.play(family.death, this.creature(m, x, z));
    else gameAudio.play('monster:died', this.monster(m, x, z));
    if (!boss) return;
    if (slot === this.bossSlot) this.bossFor = 0;
    // After the death cry. A rift tells of its guardian in a quest event.
    if (this.prefix === 'ow') this.play('worldboss:slain', 1, 1.6);
    else if (this.prefix !== 'rf') this.play('dungeon:cleared', 0.6, 1.6);
  }

  private opResult(op: number, refusal: number, a: number): void {
    // A mail put into the mailbox: `a` is its kind.
    if (op === OP_MAIL_ARRIVED) this.play(a === MAIL_MARKET_SALE ? 'market:sale' : 'mail:arrive');
    else if (refusal !== 0) this.play('deny');
    else if (op === OP_MAIL_TAKE) this.play('mail:take');
    else if ((op & 0xff00) === OP_MARKET) this.play(MARKET_SOUNDS[op & 0xff] ?? 'trade');
    // `a` is the gold spent or gained.
    else if (a !== 0) this.play('trade');
  }

  private trade(step: number, mine: boolean, toUs: boolean): void {
    if (step === TRADE_ASKED) {
      if (toUs) this.play('trade:asked');
    } else if (step === TRADE_DONE) {
      if (mine) this.play('trade:done');
    } else if (step === TRADE_CANCELLED || step === TRADE_REFUSED) {
      this.play('deny');
    } else {
      const name = TRADE_STEPS[step];
      if (name) this.play(name);
    }
  }

  private duel(code: number, mine: boolean, toUs: boolean): void {
    if (code === DUEL_INVITED) {
      if (toUs) this.play('duel:invite');
    } else if (code === DUEL_DECLINED) this.play('deny');
    else if (code === DUEL_COUNTDOWN) this.play('duel:countdown');
    else if (code === DUEL_FIGHT) this.play('duel:fight');
    // `actor` won.
    else if (code === DUEL_WON) this.play(mine ? 'duel:won' : 'duel:lost');
  }

  /** `detail` is the event's `b`: a cue id, or 1 for success. `zone`: the event is the whole zone's. */
  private quest(code: number, mine: boolean, zone: boolean, detail: number): void {
    if (code === QUEST_CODE.bossWarn) this.play('worldboss:warn');
    else if (code === QUEST_CODE.inkWarn || code === QUEST_CODE.goldenHour) this.play('event:start');
    else if (code === QUEST_EVENT_START) this.play('event:start');
    else if (code === QUEST_EVENT_END) this.play(detail === 1 ? 'event:won' : 'event:lost');
    else if (code === QUEST_CUE) {
      // A world event's cues are the zone's. A cutscene cue has its stings from the overlay (story-audio.ts).
      const name = mine || zone ? CUE_SOUNDS[content.CUE_KEYS[detail] ?? ''] : undefined;
      if (name) this.play(name);
    } else if (!mine) return;
    else if (code === QUEST_CODE.rift) this.play('rift:cleared');
    else if (code === QUEST_PUZZLE) this.play(detail === 1 ? 'puzzle:right' : 'puzzle:wrong');
    else {
      const name = QUEST_SOUNDS[code];
      if (name) this.play(name);
    }
  }

  private damage(
    flags: number,
    actor: number,
    other: number,
    x: number,
    z: number,
    element: number,
    own: number,
  ): void {
    // Cloud and damage-over-time ticks stay silent.
    if (flags & (QUIET | DOT)) return;
    const toMonster = (flags & TO_MONSTER) !== 0;
    if (toMonster) this.engage(other);
    else if (flags & FROM_MONSTER) this.engage(actor);
    const hit = this.slots[other];
    this.reset();
    const target = this.targetAt(x, z, toMonster ? 'monster' : 'player');
    target.elite = toMonster && !!hit && hit.rank > 0;
    // `extra` bit 1: a monster's shield or guard is up (mmo-zone.ts).
    target.guard = (flags & BLOCKED) !== 0 || (toMonster && !!hit && (hit.extra & 1) !== 0);
    // Another avatar's life lost is not as near to us as our own.
    if (!toMonster && other !== own) this.p.gain = OTHERS;
    if (toMonster && target.guard) {
      // A blow on a shield.
      this.p.entity = target;
      gameAudio.play('guard', this.p);
    } else {
      this.p.target = target;
      this.p.crit = (flags & CRIT) !== 0;
      gameAudio.play('damage', this.p);
    }
    if (!toMonster && flags & FROM_MONSTER) {
      const m = this.slots[actor];
      const family = m && FAMILY_CUES[m.archetype];
      if (m?.rank === RANK_BOSS) gameAudio.play('boss:attack', this.creature(m, m.x, m.z));
      else if (family) gameAudio.play(family.attack, this.creature(m, m.x, m.z));
      else gameAudio.play('monster:strike', this.monster(m, m?.x ?? x, m?.z ?? z));
    }
    if (element > 0) {
      this.spot(x, z, 0);
      gameAudio.play(toMonster ? 'bolt:hit' : 'shot:hit', this.p);
    }
    // An avatar's blow lands in its class's instrument too (a companion's blow is its tamer's).
    if (flags & FROM_MONSTER || target.guard) return;
    const name = HIT[actor === own ? this.ownClass : (this.classOf[actor] ?? -1)];
    if (!name) return;
    this.spot(x, z, 0);
    this.at.x = x;
    this.at.z = z;
    this.p.at = this.at;
    this.p.gain = actor === own ? 1 : OTHERS;
    this.p.element = ELEMENTS[element] ?? 'physical';
    this.p.crit = (flags & CRIT) !== 0;
    gameAudio.play(name, this.p);
  }

  private cast(skill: number, mine: boolean, x: number, z: number, aimX: number, aimZ: number): void {
    const info = content.SKILL_INFO[skill];
    const id = content.SKILL_KEYS[skill];
    const def = story.SKILLS[skill];
    if (!info || !id || !def) return;
    const behavior = info[2];
    this.reset();
    if (!mine) {
      this.at.x = x;
      this.at.z = z;
      this.p.at = this.at;
      this.p.gain = OTHERS;
    }
    // The blade's whoosh, then the skill's own sound in its class's instrument.
    if (behavior === 'melee') {
      this.p.heavy = def.category !== 'basic';
      gameAudio.play('swing', this.p);
    }
    this.p.id = id;
    this.p.behavior = behavior;
    this.p.element = ELEMENTS[info[1]] ?? 'physical';
    gameAudio.play('skill', this.p);

    const params = def.params;
    // A builder gains at the cast.
    if (mine && (params.generate ?? 0) > 0 && this.resource < this.maxResource) {
      const name = GAIN[this.ownClass];
      if (name) {
        this.reset();
        this.p.fill = Math.max(0, this.resource) / this.maxResource;
        gameAudio.play(name, this.p);
      }
    }
    this.channel(info, params, mine, x, z, aimX, aimZ);
  }

  /** A beam or a standing area is heard for as long as it lasts. */
  private channel(
    info: (typeof content.SKILL_INFO)[number],
    params: Readonly<Record<string, number>>,
    mine: boolean,
    x: number,
    z: number,
    aimX: number,
    aimZ: number,
  ): void {
    const [, element, behavior, cls] = info;
    let seconds = 0;
    if (behavior === 'beam') seconds = (params.castTime ?? 0.4) * 0.45 + (params.ticks ?? 1) * (params.gap ?? 0.1);
    else if (behavior === 'zone') seconds = params.duration ?? 0;
    const name = CHANNEL[cls];
    if (!name || seconds <= 0) return;
    this.reset();
    this.p.gain = mine ? 1 : OTHERS;
    // An area that stays where it was cast is heard from there; a beam and a following area from the caster.
    const stays = behavior === 'zone' && !params.follow;
    if (stays || !mine) {
      this.at.x = stays ? aimX : x;
      this.at.z = stays ? aimZ : z;
      this.p.at = this.at;
    }
    this.p.element = ELEMENTS[element] ?? 'physical';
    this.p.seconds = Math.min(CHANNEL_MAX, seconds);
    gameAudio.play(name, this.p);
  }

  /** Clears the reused payload's placing. */
  private reset(): void {
    this.p.at = null;
    this.p.gain = 1;
    this.p.delay = 0;
  }

  private targetAt(x: number, z: number, kind: 'monster' | 'player'): ZoneAudio['target'] {
    const t = this.target;
    t.x = x;
    t.z = z;
    t.kind = kind;
    t.guard = false;
    t.elite = false;
    return t;
  }

  /** The payload of a sound that places itself by its own `x, z` (the vendored `spatial` sounds). */
  private spot(x: number, z: number, delay: number): void {
    this.reset();
    this.p.delay = delay;
    this.p.x = x;
    this.p.z = z;
  }

  /** The payload of a monster's voice. */
  private monster(m: PencilEntity | null | undefined, x: number, z: number): ZoneAudio['p'] {
    this.spot(x, z, 0);
    this.p.defId = voiceFor(m?.archetype ?? '');
    this.p.elite = !!m && m.rank > 0;
    return this.p;
  }

  /** The payload of a sound of ours placed at a monster: a bigger figure speaks lower. */
  private creature(m: PencilEntity | null | undefined, x: number, z: number): ZoneAudio['p'] {
    this.reset();
    this.at.x = x;
    this.at.z = z;
    this.p.at = this.at;
    let pitch = 1;
    if (m) pitch = m.rank === RANK_BOSS ? bossPitch(m.archetype) : 1 / Math.sqrt(Math.max(0.5, m.scale));
    this.p.pitch = pitch;
    return this.p;
  }

  /** A mark of a class branch (branch-fx.ts): the hero's own is full and centred. */
  branch(name: string, x: number, z: number, mine: boolean, weight: number): void {
    this.reset();
    if (!mine) {
      this.at.x = x;
      this.at.z = z;
      this.p.at = this.at;
      this.p.gain = OTHERS;
    }
    this.p.weight = weight;
    gameAudio.play(name, this.p);
  }

  private play(name: string, gain = 1, delay = 0): void {
    this.reset();
    this.p.gain = gain;
    this.p.delay = delay;
    gameAudio.play(name, this.p);
  }

  /** A sound without a place of its own, put at (x, z). */
  private playAt(name: string, x: number, z: number, gain: number): void {
    this.spot(x, z, 0);
    this.at.x = x;
    this.at.z = z;
    this.p.at = this.at;
    this.p.gain = gain;
    gameAudio.play(name, this.p);
  }

  /** Full and centred for the hero, quieter and placed for another player. */
  private own(name: string, mine: boolean, x: number, z: number): void {
    if (mine) this.play(name);
    else this.playAt(name, x, z, OTHERS);
  }
}
