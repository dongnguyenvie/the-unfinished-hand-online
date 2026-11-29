// What the zone sounds like (docs/audio.md has the table): zone events to sounds, the own hero's steps and heartbeat,
// and the scape of where the hero stands. `listen` runs every frame and allocates nothing; `event` writes one reused
// payload, which a sound reads before `play` returns.
import { content, story } from '@repo/contract';
import type { PencilEntity, PencilView } from '@repo/renderer-three/pencil';

import { gameAudio, scapeFor, zonePrefix } from '../../shared/audio';
import { QUEST_CODE } from './endgame';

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
  trade: 28,
  quest: 29,
  transferRefused: 30,
  skillCast: 32,
  evade: 33,
  tonic: 34,
  blast: 35,
  chain: 36,
  pvpRefused: 38,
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
const SPECIAL_VOLLEY = 6;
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
/** `trade_event`. */
const TRADE_ASKED = 0;
const TRADE_DONE = 5;
const TRADE_CANCELLED = 6;
const TRADE_REFUSED = 7;
/** `quest_code` (the others are in endgame.ts `QUEST_CODE`). */
const QUEST_ACCEPTED = 0;
const QUEST_READY = 3;
const QUEST_DONE = 4;
const QUEST_REFUSED = 7;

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

export interface ZoneAudioOptions {
  view: PencilView;
  zoneKey: string;
  /** Wire slot to figure; read at each event. */
  slots: readonly (PencilEntity | null)[];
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

  constructor(opts: ZoneAudioOptions) {
    this.view = opts.view;
    this.slots = opts.slots;
    this.prefix = zonePrefix(opts.zoneKey);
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

    this.surveyIn -= dt;
    if (this.surveyIn <= 0) {
      this.surveyIn = SURVEY_EVERY;
      this.survey(hero.x, hero.z);
    }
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
      gameAudio.state.scape = scapeFor(this.prefix, land, town);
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
      case EV.monsterDied: {
        const m = this.slots[actor];
        gameAudio.play('monster:died', this.monster(m, x, z));
        if (m && m.rank === 2 && (this.prefix === 'dg' || this.prefix === 'rd')) this.play('dungeon:cleared', 0.6);
        break;
      }
      case EV.alert:
        gameAudio.play('monster:alert', this.monster(this.slots[actor], x, z));
        break;
      case EV.special:
        gameAudio.play('monster:special', this.monster(this.slots[actor], x, z));
        if (value === SPECIAL_SHOT || value === SPECIAL_VOLLEY) {
          // The same monster's payload, once the wind-up has sounded.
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
      case EV.telegraph:
        // It sounds when it lands, `b` seconds from now.
        this.spot(x, z, Math.max(0, Math.min(4, b)));
        this.p.heavy = a >= 3;
        gameAudio.play(value === LANE ? 'charge:dust' : 'slam', this.p);
        break;
      case EV.monsterSpawned:
        // `other` is the rank.
        if (other === 2) this.playAt('boss:spawn', x, z, 1);
        break;
      case EV.enraged:
        this.playAt('boss:spawn', x, z, 0.7);
        break;
      case EV.skillCast:
        this.cast(value, mine, x, z);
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
        this.own('levelup', mine, x, z);
        break;
      case EV.masteryUp:
        if (mine) this.play('levelup');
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
        if (mine && flags === LOOT_ITEM && b >= LEGENDARY) this.play('item:legendary');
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
        // `flags` is the refusal (0 done), `a` the gold spent or gained.
        if (mine && flags !== 0) this.play('deny');
        else if (mine && a !== 0) this.play('trade');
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
        if (!mine && other !== own) break;
        if (value === TRADE_DONE && mine) this.play('trade');
        else if (value === TRADE_ASKED && other === own) this.play('guide:step');
        else if (value === TRADE_CANCELLED || value === TRADE_REFUSED) this.play('deny');
        break;
      case EV.quest:
        if (value === QUEST_CODE.bossWarn) this.play('boss:spawn');
        else if (!mine) break;
        else if (value === QUEST_CODE.rift) this.play('dungeon:cleared');
        else if (value === QUEST_DONE) this.play('bounty:claimed');
        else if (value === QUEST_ACCEPTED || value === QUEST_READY) this.play('guide:step');
        else if (value === QUEST_REFUSED) this.play('deny');
        break;
      case EV.transferRefused:
      case EV.pvpRefused:
        if (mine) this.play('deny');
        break;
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
      gameAudio.play('monster:strike', this.monster(m, m?.x ?? x, m?.z ?? z));
    }
    if (element > 0) {
      this.spot(x, z, 0);
      gameAudio.play(toMonster ? 'bolt:hit' : 'shot:hit', this.p);
    }
  }

  private cast(skill: number, mine: boolean, x: number, z: number): void {
    const info = content.SKILL_INFO[skill];
    const id = content.SKILL_KEYS[skill];
    if (!info || !id) return;
    const behavior = info[2];
    this.reset();
    if (!mine) {
      this.at.x = x;
      this.at.z = z;
      this.p.at = this.at;
      this.p.gain = OTHERS;
    }
    if (behavior === 'melee') {
      this.p.heavy = story.SKILLS[skill]?.category !== 'basic';
      gameAudio.play('swing', this.p);
      return;
    }
    this.p.id = id;
    this.p.behavior = behavior;
    this.p.element = ELEMENTS[info[1]] ?? 'physical';
    gameAudio.play('skill', this.p);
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

  private play(name: string, gain = 1): void {
    this.reset();
    this.p.gain = gain;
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
