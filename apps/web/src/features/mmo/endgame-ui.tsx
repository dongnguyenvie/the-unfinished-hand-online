// The endgame sheets and signs (mmo.md §14.2–§14.4, §14.6, §17; P25), drawn with the vendored pencil sheets and the
// `mmo-*` rules of mmo.css: the world tier statue's panel, the rift obelisk's panel, the ladders, the running
// rift's bar and clock, and the world boss warning. They read only `Endgame` and `Economy` signals.
import { content } from '@repo/contract';
import { useEffect } from 'preact/hooks';

import { t, type MessageKey } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { hud } from '../world/hud-store';
import { Btn, EPanel } from './economy-ui';
import type { Economy } from './economy';
import {
  clockText,
  LADDER_BOARDS,
  RIFT_STATE,
  RIFT_UNLOCK_TIER,
  WEEKLY_TOP,
  type Endgame,
  type LadderBoard,
  type LadderEntry,
} from './endgame';
import { GoldenHourSign } from './golden-hour-ui';
import { InkFloodSigns } from './ink-flood-ui';

const word = (c: ContentText, key: string): string => c[key] ?? key;

const tierName = (c: ContentText, tier: number): string =>
  word(c, `world_tier.${content.WORLD_TIER_KEYS[tier - 1] ?? ''}.name`);

const BOARD_LABELS: Record<LadderBoard, MessageKey> = {
  'level-race': 'endgame.ladder.board.levelRace',
  'rift-solo': 'endgame.ladder.board.riftSolo',
  'rift-party': 'endgame.ladder.board.riftParty',
  weekly: 'endgame.ladder.board.weekly',
  mastery: 'endgame.ladder.board.mastery',
};

/** What a locked tier asks for, by tier (`tiers.json`): the line, and the quest that sets its chapter flag. */
const TIER_NEEDS: readonly ({ line: MessageKey; quest: string } | null)[] = [
  null,
  { line: 'endgame.tier.need.veteran', quest: 'quest.m6_09_not_him.title' },
  { line: 'endgame.tier.need.nightmare', quest: 'quest.m8_02_the_gutter.title' },
  { line: 'endgame.tier.need.torment', quest: 'quest.m8_02_the_gutter.title' },
];

// ---- The tier statue ------------------------------------------------------------------------------

/** What an empty board tells a new character: how a name gets on it. */
const EMPTY_HINT = {
  'level-race': 'endgame.ladder.empty.levelRace',
  'rift-solo': 'endgame.ladder.empty',
  'rift-party': 'endgame.ladder.empty',
  weekly: 'endgame.ladder.empty.weekly',
  mastery: 'endgame.ladder.empty.mastery',
} as const;

function TierPanel({ g, e, c }: { g: Endgame; e: Economy; c: ContentText }) {
  const current = g.tier.value;
  const open = g.tierOpen.value;
  return (
    <EPanel e={e} title={t('endgame.tier.title')}>
      <p class="mmo-hint">{t('endgame.tier.hint')}</p>
      <ul class="mmo-list mmo-tiers" id="tier-list">
        {content.WORLD_TIER_KEYS.map((key, i) => {
          const tier = i + 1;
          const need = TIER_NEEDS[i];
          return (
            <li key={key} class={tier === current ? 'on' : ''} data-tier={tier}>
              <div>
                <strong>{word(c, `world_tier.${key}.name`)}</strong>
                <p>{word(c, `world_tier.${key}.desc`)}</p>
                {tier > open && need && <p class="mmo-locked">{t(need.line, { quest: word(c, need.quest) })}</p>}
              </div>
              <Btn class="btn small" disabled={tier === current || tier > open} onClick={() => g.chooseTier(tier)}>
                {tier === current ? t('endgame.tier.current') : t('endgame.tier.choose')}
              </Btn>
            </li>
          );
        })}
      </ul>
    </EPanel>
  );
}

// ---- The rift obelisk -----------------------------------------------------------------------------

function RiftPanel({ g, e, c }: { g: Endgame; e: Economy; c: ContentText }) {
  const keys = e.counts.value.materials[content.MATERIAL.rift_key] ?? 0;
  const keystone = g.keystone.value;
  const locked = g.tierOpen.value < RIFT_UNLOCK_TIER;
  return (
    <EPanel e={e} title={t('endgame.rift.title')}>
      <p>{t('endgame.rift.intro')}</p>
      <p class="mmo-hint">{t('endgame.rift.party')}</p>
      {locked && <p class="mmo-locked">{t('endgame.rift.locked', { tier: tierName(c, RIFT_UNLOCK_TIER) })}</p>}
      <p class="mmo-hint" id="rift-keys">
        {t('endgame.rift.keys', { name: word(c, 'material.rift_key.name'), n: keys })}
      </p>
      <Btn class="btn" id="rift-open-key" disabled={locked || keys < 1} onClick={() => g.openRift(false)}>
        {t('endgame.rift.openNormal')}
      </Btn>
      <p class="mmo-hint" id="rift-keystone">
        {keystone > 0 ? t('endgame.rift.keystone', { n: keystone }) : t('endgame.rift.noKeystone')}
      </p>
      <Btn
        class="btn primary"
        id="rift-open-keystone"
        disabled={locked || keystone < 1}
        onClick={() => g.openRift(true)}
      >
        {t('endgame.rift.openKeystone', { n: keystone })}
      </Btn>
      {keystone > 0 && <p class="mmo-hint">{t('endgame.rift.keystoneRule')}</p>}
      <p class="mmo-hint" id="rift-weekly">
        {t('endgame.weekly.intro', { n: WEEKLY_TOP, title: word(c, 'title.weekly_riftwalker.name') })}
      </p>
      <Btn class="btn" id="rift-open-weekly" disabled={locked} onClick={() => g.openWeekly()}>
        {t('endgame.weekly.open')}
      </Btn>
      <Btn class="btn small" onClick={() => g.open('ladder')}>
        {t('endgame.ladder.title')}
      </Btn>
    </EPanel>
  );
}

// ---- The ladders ----------------------------------------------------------------------------------

function scoreText(board: LadderBoard, row: LadderEntry): string {
  if (board === 'level-race') return t('endgame.ladder.level', { n: row.score });
  if (board === 'mastery') return t('endgame.ladder.mastery', { n: row.score });
  if (board === 'weekly') return clockText((row.timeMs ?? 0) / 1000);
  return t('endgame.ladder.rift', { n: row.score, time: clockText((row.timeMs ?? 0) / 1000) });
}

function LadderPanel({ g, e, c }: { g: Endgame; e: Economy; c: ContentText }) {
  const board = g.board.value;
  const cls = g.ladderClass.value;
  const rows = g.entries.value;
  const error = g.ladderError.value;
  const className = (key: string) => word(c, `class.${key}.name`);
  // Whichever button opened the sheet, it asks for the board once.
  useEffect(() => {
    void g.loadLadder();
  }, [g]);
  return (
    <EPanel e={e} title={t('endgame.ladder.title')}>
      <div class="mmo-tabs">
        {LADDER_BOARDS.map((k) => (
          <Btn key={k} class={`btn small ${k === board ? 'on' : ''}`} data-board={k} onClick={() => g.showBoard(k)}>
            {t(BOARD_LABELS[k])}
          </Btn>
        ))}
      </div>
      <label class="mmo-hint mmo-filter">
        {t('endgame.ladder.class')}
        <select id="ladder-class" value={cls} onChange={(ev) => g.filterClass(ev.currentTarget.value)}>
          <option value="">{t('endgame.ladder.allClasses')}</option>
          {content.CLASS_KEYS.map((k) => (
            <option key={k} value={k}>
              {className(k)}
            </option>
          ))}
        </select>
      </label>
      {g.ladderLoading.value && <p class="mmo-hint">{t('endgame.ladder.loading')}</p>}
      {error && <p class="mmo-error">{error}</p>}
      {!g.ladderLoading.value && !error && rows.length === 0 && <p class="mmo-hint">{t(EMPTY_HINT[g.board.value])}</p>}
      <ol class="mmo-list mmo-ladder" id="ladder-list">
        {rows.map((r) => (
          <li key={r.rank} class={r.characterId === g.characterId ? 'on' : ''}>
            <b>{r.rank}</b>
            <div>
              <strong>{r.name}</strong>
              <p>
                {className(r.class)}
                {r.party.length > 1 && ` · ${r.party.map(className).join(', ')}`}
              </p>
            </div>
            <span>{scoreText(board, r)}</span>
          </li>
        ))}
      </ol>
    </EPanel>
  );
}

// ---- The running rift -----------------------------------------------------------------------------

function riftLine(state: number, seconds: number): string {
  if (state === RIFT_STATE.waiting) return t('endgame.rift.hud.waiting');
  const time = clockText(seconds);
  if (state === RIFT_STATE.cleared) return t('endgame.rift.hud.cleared', { time });
  if (state === RIFT_STATE.late) return t('endgame.rift.hud.late', { time });
  if (seconds === 0) return t('endgame.rift.hud.overTime');
  return state === RIFT_STATE.guardian ? t('endgame.rift.hud.guardian') : t('endgame.rift.hud.running');
}

function RiftBar({ g }: { g: Endgame }) {
  const level = g.riftLevel.value;
  if (level < 0) return null;
  const state = g.riftState.value;
  const percent = g.riftPercent.value;
  const seconds = g.riftSeconds.value;
  const running = state === RIFT_STATE.running || state === RIFT_STATE.guardian;
  return (
    <section id="rift-bar" class="plate mmo-rift" aria-label={t('endgame.rift.title')}>
      <header>
        <strong>
          {g.riftWeekly.value
            ? t('endgame.rift.hud.weekly')
            : level > 0
              ? t('endgame.rift.hud.keystone', { n: level })
              : t('endgame.rift.hud.normal')}
        </strong>
        {running && <time class={seconds < 60 ? 'low' : ''}>{clockText(seconds)}</time>}
      </header>
      <div class="mmo-progress" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={percent}>
        <i style={{ width: `${percent}%` }} />
        <span>{percent}%</span>
      </div>
      <p>{riftLine(state, seconds)}</p>
    </section>
  );
}

// ---- The world boss warning -----------------------------------------------------------------------

function BossWarningSign({ g, c }: { g: Endgame; c: ContentText }) {
  const warning = g.bossWarning.value;
  if (!warning) return null;
  const key = content.BOSS_KEYS[warning.boss] ?? '';
  return (
    <section id="boss-warning" class="plate mmo-warning" role="alert">
      <h2>{word(c, `boss.${key}.name`)}</h2>
      <p>{c[`boss.${key}.warn`] ?? t('endgame.boss.warn', { minutes: warning.minutes })}</p>
      <Btn class="mmo-warning-close" aria-label={t('endgame.boss.dismiss')} onClick={() => g.dismissWarning()}>
        ✕
      </Btn>
    </section>
  );
}

// ---- Entry points ---------------------------------------------------------------------------------

/** The sheets and signs over the HUD, while a zone is on screen. */
export function EndgameOverlays({ g, e, content: c }: { g: Endgame; e: Economy; content: ContentText }) {
  const panel = e.panel.value;
  if (hud.screen.value !== 'game') return null;
  return (
    <>
      <div class="mmo-signs">
        <BossWarningSign g={g} c={c} />
        <GoldenHourSign g={g.golden} />
        <InkFloodSigns f={g.flood} />
        <RiftBar g={g} />
      </div>
      {panel === 'tier' && <TierPanel g={g} e={e} c={c} />}
      {panel === 'rift' && <RiftPanel g={g} e={e} c={c} />}
      {panel === 'ladder' && <LadderPanel g={g} e={e} c={c} />}
    </>
  );
}
