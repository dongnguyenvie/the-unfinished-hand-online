// The endgame state of the open zone (mmo.md §14.2–§14.4, §14.6; P25): the world tier, the keystone, the running
// rift, the world boss warning, the ladders and the character's nemeses (§14.10). The panels share `Economy.panel`, so one sheet is open at a time.
// `onOwner` runs for every owner message: it writes primitive signals only, which redraw nothing until a value changes.
import { signal, batch } from '@preact/signals';
import { ZONE_OWNER, type ZoneAction } from '@repo/engine';

import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { showToast } from '../world/hud-store';
import type { Economy } from './economy';
import { GoldenHour } from './golden-hour';
import { InkFlood } from './ink-flood';
import { economyErrorLine } from './economy-api';
import type { MmoApi } from './mmo-api';

/** `rb_sim_netcode::zone::rift_state`. */
export const RIFT_STATE = { none: 0, waiting: 1, running: 2, guardian: 3, cleared: 4, late: 5 } as const;
/** `rb_sim_netcode::zone::rift_state::WEEKLY`: or'd onto the state in the weekly rift (#198). */
const RIFT_STATE_WEEKLY = 0x40;
/** The bits of the own `RIFT` quest event's `other` (`rb_sim_world::zone::systems::rift`). */
const RIFT_NOTE = { inTime: 1, weekly: 2, chest: 4 } as const;
/** `OwnerEndgame.rift_level` outside a rift. */
const NO_RIFT = 0xff;
/** `rb_sim_world::zone::systems::quests::quest_code`: the events of this file. */
export const QUEST_CODE = { bossWarn: 24, rift: 25, nemesis: 27, inkWarn: 28, ink: 29, goldenHour: 30 } as const;
/** `rb_sim_world::zone::systems::nemesis`: the step of a `NEMESIS` quest event (its `other`). */
const NEMESIS_STEP = { born: 0, stronger: 1, slain: 2, gone: 3 } as const;
/** Nemeses a character can have at once (`NEMESIS_SLOTS` of the owner words). */
const NEMESES = 3;
/** `OwnerNemesis.monster` of an empty entry and `OwnerNemesis.id` while the nemesis is away. */
const NO_NEMESIS = 0xffff;
/** `ZoneSim::zone_endgame` ops. */
const OP_TIER = 0;
const OP_RIFT = 1;
/** `ZoneSim::zone_endgame` `OP_RIFT` argument: 0 a rift key, 1 the keystone, 2 the weekly rift. */
const RIFT_WITH = { key: 0, keystone: 1, weekly: 2 } as const;
/** `rifts.json` `unlock_tier`: rifts open from this world tier. The server decides. */
export const RIFT_UNLOCK_TIER = 3;
/** `rifts.json` `weekly.top`: the week's best runs that earn the title. The server decides. */
export const WEEKLY_TOP = 10;
/** How long a world boss warning stays on screen. */
const WARN_MS = 14_000;

export const LADDER_BOARDS = ['level-race', 'rift-solo', 'rift-party', 'weekly', 'mastery'] as const;
export type LadderBoard = (typeof LADDER_BOARDS)[number];

export interface LadderEntry {
  rank: number;
  characterId: string;
  name: string;
  class: string;
  level: number;
  score: number;
  timeMs: number | null;
  party: string[];
  at: string;
}

export interface BossWarning {
  /** The row of `bosses.json` (`BOSS_KEYS`). */
  boss: number;
  minutes: number;
}

/** `m:ss`. */
export function clockText(seconds: number): string {
  const s = Math.max(0, Math.floor(seconds));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
}

export class Endgame {
  /** The tier the character plays, the highest open to it here, and its keystone level (0 none). */
  readonly tier = signal(1);
  readonly tierOpen = signal(1);
  readonly keystone = signal(0);
  /** The rift this zone is: its keystone level (0 a normal rift), or -1 outside one. */
  readonly riftLevel = signal(-1);
  readonly riftState = signal<number>(RIFT_STATE.none);
  /** The rift is this week's weekly rift: its level is the week's, not a keystone. */
  readonly riftWeekly = signal(false);
  readonly riftPercent = signal(0);
  /** Whole seconds to the time limit, or to the closing once cleared. */
  readonly riftSeconds = signal(0);
  readonly bossWarning = signal<BossWarning | null>(null);
  /** The ink flood (mmo.md §14.11). */
  readonly flood = new InkFlood();
  /** Daily golden hour (mmo.md §14.12). */
  readonly golden = new GoldenHour();
  readonly board = signal<LadderBoard>('level-race');
  /** A `classes` key, or '' for every class. */
  readonly ladderClass = signal('');
  readonly entries = signal<readonly LadderEntry[]>([]);
  readonly ladderLoading = signal(false);
  readonly ladderError = signal('');

  /** Per nemesis: its wire id while it hunts the character (-1 away or none), its name and level. */
  private readonly nemesisIds = new Int32Array(NEMESES).fill(-1);
  private readonly nemesisWords = new Uint32Array(NEMESES * 2).fill(NO_NEMESIS);
  private readonly nemesisNames: string[] = new Array<string>(NEMESES).fill('');
  private readonly nemesisLevels = new Uint8Array(NEMESES);
  /** A `NEMESIS` event whose owner words had not come yet: its step per entry, -1 none. */
  private readonly nemesisPending = new Int8Array(NEMESES).fill(-1);
  private readonly nemesisWant = new Uint16Array(NEMESES);
  private text: ContentText = {};

  private send: ((action: ZoneAction) => void) | null = null;
  private warnTimer = 0;
  private ladderRequest = 0;

  constructor(
    private readonly economy: Economy,
    private readonly api: MmoApi,
    private readonly realm: () => number,
    readonly characterId: string,
  ) {}

  /** The content prose the nemesis names come from (`nemesis.first.<n>`, `nemesis.second.<n>`). */
  useText(text: ContentText): void {
    this.text = text;
  }

  bind(send: (action: ZoneAction) => void): void {
    this.send = send;
    batch(() => {
      this.riftLevel.value = -1;
      this.riftState.value = RIFT_STATE.none;
      this.riftWeekly.value = false;
      this.riftPercent.value = 0;
      this.riftSeconds.value = 0;
    });
  }

  dispose(): void {
    this.send = null;
    this.flood.dispose();
    this.golden.dispose();
    this.dismissWarning();
  }

  onOwner(w: Uint32Array, tickHz: number): void {
    this.flood.onOwner(w, tickHz);
    this.golden.onOwner(w, tickHz);
    const tiers = w[ZONE_OWNER.TIERS] ?? 0;
    const tier = tiers & 0xff;
    if (tier !== 0) {
      this.tier.value = tier;
      this.economy.worldTier.value = tier;
    }
    this.tierOpen.value = (tiers >>> 8) & 0xff;
    this.keystone.value = (tiers >>> 16) & 0xff;
    const rift = w[ZONE_OWNER.RIFT] ?? 0;
    const stateByte = (rift >>> 8) & 0xff;
    const state = stateByte & ~RIFT_STATE_WEEKLY;
    const level = rift & 0xff;
    this.riftState.value = state;
    this.riftWeekly.value = (stateByte & RIFT_STATE_WEEKLY) !== 0;
    this.riftLevel.value = state === RIFT_STATE.none || level === NO_RIFT ? -1 : level;
    this.riftPercent.value = (rift >>> 16) & 0xff;
    const left = (w[ZONE_OWNER.RIFT_END_TICK] ?? 0) - (w[ZONE_OWNER.TICK] ?? 0);
    this.riftSeconds.value = state > RIFT_STATE.waiting ? Math.max(0, Math.ceil(left / tickHz)) : 0;
    for (let i = 0; i < NEMESES; i++) {
      const head = w[ZONE_OWNER.NEMESES + i * 2] ?? NO_NEMESIS;
      const body = w[ZONE_OWNER.NEMESES + i * 2 + 1] ?? 0;
      const monster = head & 0xffff;
      const id = head >>> 16;
      this.nemesisIds[i] = monster === NO_NEMESIS || id === NO_NEMESIS ? -1 : id;
      // The name is built only when the entry changed: this runs for every owner message.
      if (this.nemesisWords[i * 2] !== monster || this.nemesisWords[i * 2 + 1] !== body) {
        this.nemesisWords[i * 2] = monster;
        this.nemesisWords[i * 2 + 1] = body;
        // A cleared entry keeps its last name for the `SLAIN` or `GONE` toast that may come after it.
        if (monster !== NO_NEMESIS) {
          this.nemesisLevels[i] = body & 0xff;
          this.nemesisNames[i] = this.nameOf((body >>> 8) & 0xff, (body >>> 16) & 0xff);
        }
      }
      const step = this.nemesisPending[i] as number;
      if (step >= 0 && monster === this.nemesisWant[i]) {
        this.nemesisPending[i] = -1;
        this.nemesisToast(step, i);
      }
    }
  }

  /** The nemesis entry hunting as wire id `slot`, or -1: only its owner gets the ids (§14.10). */
  nemesisAt(slot: number): number {
    for (let i = 0; i < NEMESES; i++) if (this.nemesisIds[i] === slot) return i;
    return -1;
  }

  /** The name of nemesis entry `i`, built when it changed. */
  nemesisName(i: number): string {
    return this.nemesisNames[i] ?? '';
  }

  /** The own `NEMESIS` quest event: `step` a `NEMESIS_STEP`, `i` the entry, `monster` its monster row. */
  onNemesis(step: number, i: number, monster: number): void {
    if (i < 0 || i >= NEMESES) return;
    // A new nemesis can come before the owner words that name it: the toast waits for them.
    if (step === NEMESIS_STEP.born && this.nemesisWords[i * 2] !== monster) {
      this.nemesisPending[i] = step;
      this.nemesisWant[i] = monster;
    } else {
      this.nemesisToast(step, i);
    }
  }

  private nemesisToast(step: number, i: number): void {
    const name = this.nemesisNames[i] ?? '';
    if (!name) return;
    const level = this.nemesisLevels[i] ?? 1;
    if (step === NEMESIS_STEP.born) {
      showToast(t('endgame.nemesis.born', { name }), t('endgame.nemesis.bornSub', { level }), 5);
    } else if (step === NEMESIS_STEP.stronger) {
      showToast(t('endgame.nemesis.stronger', { name }), t('endgame.nemesis.strongerSub', { level }), 5);
    } else if (step === NEMESIS_STEP.slain) {
      showToast(t('endgame.nemesis.slain', { name }), t('endgame.nemesis.slainSub'), 5);
    } else if (step === NEMESIS_STEP.gone) {
      showToast(t('endgame.nemesis.gone', { name }), '', 4);
    }
  }

  private nameOf(first: number, second: number): string {
    const a = this.text[`nemesis.first.${first}`] ?? '';
    const b = this.text[`nemesis.second.${second}`] ?? '';
    return t('endgame.nemesis.name', { first: a, second: b }).trim();
  }

  /** A zone-wide `BOSS_WARN` quest event (§14.4). */
  onBossWarning(boss: number, minutes: number): void {
    window.clearTimeout(this.warnTimer);
    this.bossWarning.value = { boss, minutes };
    this.warnTimer = window.setTimeout(() => this.dismissWarning(), WARN_MS);
  }

  dismissWarning(): void {
    window.clearTimeout(this.warnTimer);
    this.warnTimer = 0;
    this.bossWarning.value = null;
  }

  /** The own `RIFT` quest event: the guardian fell. `note` holds the `RIFT_NOTE` bits. */
  onRiftCleared(note: number, keystone: number, seconds: number): void {
    const time = clockText(seconds);
    const inTime = (note & RIFT_NOTE.inTime) !== 0;
    if ((note & RIFT_NOTE.weekly) !== 0) {
      showToast(
        inTime ? t('endgame.weekly.clearedToast', { time }) : t('endgame.weekly.lateToast', { time }),
        (note & RIFT_NOTE.chest) !== 0 ? t('endgame.weekly.chest') : '',
        5,
      );
      return;
    }
    showToast(
      inTime ? t('endgame.rift.clearedToast', { time }) : t('endgame.rift.lateToast', { time }),
      keystone > 0 ? t('endgame.rift.keystoneNow', { n: keystone }) : '',
      5,
    );
  }

  // ---- Panels -----------------------------------------------------------------------------------

  open(panel: 'tier' | 'rift' | 'ladder'): void {
    if (this.economy.panel.value !== panel) this.economy.toggle(panel);
  }

  chooseTier(tier: number): void {
    this.send?.({ kind: 'endgame', op: OP_TIER, a: tier });
  }

  /** Opens a rift with a rift key, or with the keystone; the zone moves the party there. */
  openRift(keystone: boolean): void {
    this.send?.({ kind: 'endgame', op: OP_RIFT, a: keystone ? RIFT_WITH.keystone : RIFT_WITH.key });
    this.economy.close();
  }

  /** Opens this week's weekly rift (#198): free, the same rift for everyone this week. */
  openWeekly(): void {
    this.send?.({ kind: 'endgame', op: OP_RIFT, a: RIFT_WITH.weekly });
    this.economy.close();
  }

  showBoard(board: LadderBoard): void {
    this.board.value = board;
    void this.loadLadder();
  }

  filterClass(key: string): void {
    this.ladderClass.value = key;
    void this.loadLadder();
  }

  async loadLadder(): Promise<void> {
    const request = ++this.ladderRequest;
    const query = new URLSearchParams({ realm: String(this.realm()) });
    if (this.ladderClass.value) query.set('class', this.ladderClass.value);
    batch(() => {
      this.entries.value = [];
      this.ladderError.value = '';
      this.ladderLoading.value = true;
    });
    try {
      const path = `/mmo/ladders/${this.board.value}?${query.toString()}`;
      const page = await this.api.call<{ entries: LadderEntry[] }>('GET', path);
      // A later click asked for another board while this one was on its way.
      if (request !== this.ladderRequest) return;
      this.entries.value = page?.entries ?? [];
    } catch (e) {
      if (request !== this.ladderRequest) return;
      this.ladderError.value = economyErrorLine(e);
    }
    this.ladderLoading.value = false;
  }
}
