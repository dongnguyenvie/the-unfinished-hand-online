// The quest screens: the dialogue window (portrait, lines, choices, accept and hand-in with the rewards), the HUD
// tracker, the journal, the tutorial plate and the "press E" prompt. The tracker, plate and prompt are the
// reference's markup (procedural-rpg src/ui/{hud,guide}.tsx, MIT, THIRD_PARTY_NOTICES.md); the sheets use the
// vendored `.panel` styles.
import { content, story } from '@repo/contract';
import { NOTEBOOK_PAGES } from '@repo/engine';
import type { ComponentChildren } from 'preact';
import { useEffect, useState } from 'preact/hooks';

import { t, type MessageKey } from '../../shared/i18n';
import { cameraView } from './camera-view';
import type { Economy } from './economy';
import { Btn } from './economy-ui';
import { GOLDEN_HOUR_BOSSES, GOLDEN_HOUR_XP_MUL, goldenHourBossLocalTimes, goldenHourLocalWindow } from './golden-hour';
import { Painting, Panel, Tabs } from './pencil-panel';
import { portrait } from './portrait';
import { SERVICE_ROLES, type ActiveQuest, type Quests, type Talk } from './quests';
import { registerRewardLines } from './register-text';
import { questSheetOpen, touchMode } from './touch-mode';
import {
  bountyLine,
  bountyReward,
  choiceRewards,
  countText,
  fillSlots,
  npcName,
  objectiveLine,
  placeName,
  questKey,
  questSummary,
  questTitle,
  rewardLine,
  rewardLines,
  type XpRule,
  stageHint,
  text,
} from './story-text';

const kindName = (kind: string): string => t(`quest.kind.${kind}` as MessageKey);

/** The objectives of a stage, each with how far it is, and the stage's hint; `live` is the hero's slot of the quest. */
function Objectives({ q, quest, live }: { q: Quests; quest: number; live: ActiveQuest | null }) {
  const row = story.QUESTS[quest];
  const stage = row?.stages[live?.stage ?? 0];
  if (!row || !stage) return null;
  if (live?.ready && row.turnIn >= 0) {
    const line = t('quest.handIn.to', { name: npcName(q.content, row.turnIn) });
    const home = story.NPCS[row.turnIn]?.area ?? -1;
    return (
      <ul class="todo">
        <li>{home >= 0 ? t('quest.obj.at', { what: line, place: placeName(q.content, home) }) : line}</li>
      </ul>
    );
  }
  const hint = stageHint(q.content, quest, live?.stage ?? 0);
  return (
    <>
      <ul class="todo">
        {stage.objectives.map((o, i) => {
          // A bounty's target and count are the board's, not the content's.
          const bounty = o.kind === 'bounty' ? q.bounties.value.get(quest) : undefined;
          const count = bounty?.need ?? o.count;
          const done = live ? ((live.done >> i) & 1) === 1 : false;
          const have = Math.min(count, live?.counters[i] ?? 0);
          return (
            <li key={i} class={done ? 'done' : ''}>
              {done ? '✓ ' : ''}
              {bounty ? bountyLine(q.content, row.bounty, bounty.target) : objectiveLine(q.content, o)}
              {countText(done ? count : have, count)}
            </li>
          );
        })}
      </ul>
      {hint && (
        <p class="quest-hint" data-testid="quest-hint">
          {hint}
        </p>
      )}
    </>
  );
}

function Rewards({ q, quest, xp }: { q: Quests; quest: number; xp: XpRule }) {
  const row = story.QUESTS[quest];
  if (!row) return null;
  const bounty = row.bounty ? q.bounties.value.get(quest) : undefined;
  const lines = bounty ? [bountyReward(bounty)] : rewardLines(q.content, row, xp);
  if (lines.length === 0) return null;
  return (
    <>
      <div class="label">{t('quest.rewards')}</div>
      <p class="mmo-rewards" data-testid="quest-rewards">
        {lines.join(' · ')}
      </p>
    </>
  );
}

// ---- Dialogue ----------------------------------------------------------------------------------------------------

function Offer({ q, quest, xp }: { q: Quests; quest: number; xp: XpRule }) {
  const active = q.active.value.find((a) => a.quest === quest);
  return (
    <div class="mmo-offer" data-testid="quest-offer" data-quest={questKey(quest)}>
      <div class="label">{t('quest.new', { kind: kindName(story.QUESTS[quest]?.kind ?? 'side') })}</div>
      <h3>{questTitle(q.content, quest)}</h3>
      <p>{questSummary(q.content, quest)}</p>
      <div class="label">{t('quest.todo')}</div>
      <Objectives q={q} quest={quest} live={null} />
      <Rewards q={q} quest={quest} xp={xp} />
      <div class="pair">
        <Btn class="btn" data-act="decline" onClick={() => q.decline()}>
          {t('quest.decline')}
        </Btn>
        <Btn class="btn primary" data-act="accept" disabled={!!active} onClick={() => q.accept(quest)}>
          {t('quest.accept')}
        </Btn>
      </div>
    </div>
  );
}

function HandIn({ q, quest, xp }: { q: Quests; quest: number; xp: XpRule }) {
  const row = story.QUESTS[quest];
  const [pick, setPick] = useState(0);
  if (!row) return null;
  const choices = choiceRewards(row);
  return (
    <div class="mmo-offer" data-testid="quest-handin" data-quest={questKey(quest)}>
      <div class="label">{t('quest.handIn.ready')}</div>
      <h3>{questTitle(q.content, quest)}</h3>
      <Rewards q={q} quest={quest} xp={xp} />
      {choices.length > 0 && (
        <>
          <div class="label">{t('quest.handIn.choose')}</div>
          <div class="chips" role="radiogroup">
            {choices.map((r, i) => (
              <Btn
                key={i}
                role="radio"
                aria-checked={i === pick}
                class={`chip ${i === pick ? 'on' : ''}`}
                onClick={() => setPick(i)}
              >
                {rewardLine(q.content, row, r, xp)}
              </Btn>
            ))}
          </div>
        </>
      )}
      <Btn class="btn primary" data-act="turn-in" onClick={() => q.turnIn(quest, pick)}>
        {t('quest.handIn.button')}
      </Btn>
    </div>
  );
}

function Choices({ q, talk }: { q: Quests; talk: Talk }) {
  const node = talk.node;
  const row = node ? story.DIALOGUES[node.dialogue]?.[node.node] : undefined;
  if (!node || !row) return null;
  const slots = q.slotsText();
  let n = 0;
  return (
    <div class="mmo-choices">
      {row.choices.map((c, i) => {
        if (((node.choices >> i) & 1) === 0) return null;
        n += 1;
        return (
          <Btn
            key={`${node.dialogue}.${node.node}.${i}`}
            class={`btn line ${c.offer >= 0 ? 'primary' : ''}`}
            data-act="choice"
            data-dialogue-choice={i}
            data-choice={i}
            data-offer={c.offer >= 0 ? questKey(c.offer) : undefined}
            onClick={() => q.choose(i)}
          >
            <b>{n}</b> {c.offer >= 0 ? '! ' : ''}
            {fillSlots(text(q.content, c.text), slots)}
          </Btn>
        );
      })}
    </div>
  );
}

/** The warden's board: what is posted for this hero, taken one at a time. */
function Board({ q }: { q: Quests }) {
  const offers = q.offers.value;
  return (
    <div class="mmo-board" data-testid="bounty-board">
      <div class="label">{t('quest.board.title')}</div>
      {offers.length === 0 && <p class="dim">{t('quest.board.empty')}</p>}
      {offers.length > 0 && offers.every((o) => o.xp === 0) && (
        <p class="dim" data-testid="board-no-xp">
          {t('quest.board.noXp')}
        </p>
      )}
      {offers.map((o) => (
        <div class="offer mmo-quest" key={o.slot} data-quest={questKey(o.quest)} data-slot={o.slot}>
          <strong>{questTitle(q.content, o.quest)}</strong>
          <small>
            {bountyLine(q.content, story.QUESTS[o.quest]?.bounty ?? '', o.target)}
            {o.need > 1 ? ` ×${o.need}` : ''}
          </small>
          <small>{bountyReward(o)}</small>
          <div class="mmo-actions">
            <Btn class="btn small primary" data-act="take" onClick={() => q.takeBounty(o.slot)}>
              {t('quest.board.take')}
            </Btn>
          </div>
        </div>
      ))}
      <Btn class="btn" data-act="board-back" onClick={() => q.readBoard(false)}>
        {t('quest.board.back')}
      </Btn>
    </div>
  );
}

function Speaker({ talk, children }: { talk: Talk; children: ComponentChildren }) {
  const key = content.NPC_KEYS[talk.npc] ?? '';
  const look = story.NPCS[talk.npc]?.look ?? '';
  return (
    <div class="mmo-talk">
      <Painting class="mmo-portrait" deps={`${key}|${look}`} paint={(px) => portrait(key, look, px)} />
      <div class="mmo-words">{children}</div>
    </div>
  );
}

export function DialogueWindow({ q, e }: { q: Quests; e: Economy }) {
  const talk = q.talk.value;
  // A cutscene takes the stage first: what was said waits behind it.
  if (!talk || q.cutscene.now.value) return null;
  const node = talk.node;
  const row = node ? story.DIALOGUES[node.dialogue]?.[node.node] : undefined;
  const name = talk.npc >= 0 ? npcName(q.content, talk.npc) : '';
  const speaker = row ? (row.speaker >= 0 ? npcName(q.content, row.speaker) : q.heroName) : name;
  const xp = e.xpRule();
  const own = talk.npc >= 0 ? q.questsAt(talk.npc) : [];
  const role = content.NPC_ROLE[talk.npc] ?? -1;
  return (
    <Panel id="dialogue" title={name} onClose={() => q.closeTalk()}>
      <Speaker talk={talk}>
        {row && speaker !== name && <div class="label">{speaker}</div>}
        <p data-testid="dialogue-line" data-npc={content.NPC_KEYS[talk.npc] ?? ''}>
          {row ? fillSlots(text(q.content, row.text), q.slotsText()) : t('quest.greeting')}
        </p>
      </Speaker>
      {talk.offer >= 0 ? (
        <Offer q={q} quest={talk.offer} xp={xp} />
      ) : talk.board ? (
        <Board q={q} />
      ) : (
        <>
          <Choices q={q} talk={talk} />
          {own.map((o) =>
            o.ready ? (
              <HandIn key={o.quest} q={q} quest={o.quest} xp={xp} />
            ) : (
              <Btn
                key={o.quest}
                class="btn line primary"
                data-act="offer"
                data-offer={questKey(o.quest)}
                onClick={() => q.offer(o.quest)}
              >
                ! {questTitle(q.content, o.quest)}
              </Btn>
            ),
          )}
          {talk.others.length > 0 && (
            <div class="mmo-actions" data-testid="also-here">
              <span class="dim">{t('quest.alsoHere')}</span>
              {talk.others.map((o) => (
                <Btn
                  key={o.slot}
                  class={`btn small ${q.npcMarks[o.npc] ? 'primary' : ''}`}
                  data-act="also"
                  data-npc={content.NPC_KEYS[o.npc] ?? ''}
                  onClick={() => q.talkTo(o.slot, o.npc, 0)}
                >
                  {npcName(q.content, o.npc)}
                </Btn>
              ))}
            </div>
          )}
          <div class="mmo-actions">
            {/* The board is offered by whoever stands by it: the server lists offers only there. */}
            {q.offers.value.some((o) => story.QUESTS[o.quest]?.turnIn === talk.npc) && (
              <Btn class="btn primary" data-act="board" onClick={() => q.readBoard(true)}>
                {t('quest.board.open')}
              </Btn>
            )}
            {talk.slot >= 0 && SERVICE_ROLES.includes(role) && (
              <Btn class="btn" data-act="counter" onClick={() => q.openCounter()}>
                {t(`quest.counter.${role}` as MessageKey)}
              </Btn>
            )}
            {content.NPC_KEYS[talk.npc] === 'clerk_mottram' && (
              <Btn
                class="btn primary"
                data-act="register"
                onClick={() => {
                  q.closeTalk();
                  q.journalTab.value = 'register';
                  if (e.panel.value !== 'journal') e.toggle('journal');
                }}
              >
                {t('register.open')}
              </Btn>
            )}
            {/* A node's own lines say goodbye: one way out is enough (the × is always there). */}
            {!row && (
              <Btn class="btn" data-act="goodbye" onClick={() => q.closeTalk()}>
                {t('quest.leave')}
              </Btn>
            )}
          </div>
        </>
      )}
    </Panel>
  );
}

// ---- Tracker, tutorial plate and prompt ------------------------------------------------------------------------

/** A tracker row that walks the hero to its quest's mark on a click (client spec §9.6), when it has one. */
function walkRow(q: Quests, quest: number, onWalk: ((quest: number) => void) | undefined) {
  // Read the marks so the row follows them: a quest whose mark appears becomes a button.
  void q.marks.value;
  const mark = onWalk ? q.targetOf(quest) : null;
  if (!mark || !onWalk) return {};
  const go = (): void => onWalk(quest);
  return {
    role: 'button' as const,
    tabIndex: 0,
    class: 'mmo-walk-row',
    title: t('walk.tracker', { name: mark.label }),
    'data-act': 'walk-quest',
    onClick: go,
    onKeyDown: (e: KeyboardEvent) => {
      if (e.code !== 'Enter' && e.code !== 'Space') return;
      e.preventDefault();
      e.stopPropagation();
      go();
    },
  };
}

/** The first objective still to do, with its count, as one line: the touch tracker's summary. */
function objectiveSummary(q: Quests, quest: number, live: ActiveQuest): string {
  const row = story.QUESTS[quest];
  const stage = row?.stages[live.stage];
  if (!row || !stage) return '';
  if (live.ready && row.turnIn >= 0) return t('quest.handIn.to', { name: npcName(q.content, row.turnIn) });
  const i = stage.objectives.findIndex((_, k) => ((live.done >> k) & 1) === 0);
  const o = stage.objectives[i];
  if (!o) return '';
  const bounty = o.kind === 'bounty' ? q.bounties.value.get(quest) : undefined;
  const count = bounty?.need ?? o.count;
  const line = bounty ? bountyLine(q.content, row.bounty, bounty.target) : objectiveLine(q.content, o);
  return line + countText(Math.min(count, live.counters[i] ?? 0), count);
}

export function Tracker({ q, onWalk }: { q: Quests; onWalk?(quest: number): void }) {
  const live = q.trackedQuest();
  const next = q.nextStory();
  if (!live && next < 0) return null;
  // Touch mode (client.md §9.5): a short summary, the tracked quest and what to do next, never clipped; a tap opens
  // the quest sheet rather than unfolding it here.
  if (touchMode.value) {
    const quest = live ? live.quest : next;
    const line = live ? objectiveSummary(q, live.quest, live) : q.nextLine(next);
    return (
      <section id="tracker" class="plate small touch" aria-label={t('quest.tracker')} data-testid="quest-tracker">
        <Btn
          class="mmo-tracker-open"
          aria-haspopup="dialog"
          aria-expanded={questSheetOpen.value}
          data-act="quest-sheet"
          data-quest={questKey(quest)}
          onClick={() => (questSheetOpen.value = true)}
        >
          <span class="mmo-tracker-mark" aria-hidden="true">
            ▸
          </span>
          <span class="tracker-text">
            <strong>{questTitle(q.content, quest)}</strong>
            {line && <span class="mmo-tracker-line">{line}</span>}
          </span>
        </Btn>
      </section>
    );
  }
  const nextRow = next >= 0 ? walkRow(q, next, onWalk) : {};
  const liveRow = live ? walkRow(q, live.quest, onWalk) : {};
  return (
    <section id="tracker" class="plate small" aria-label={t('quest.tracker')} data-testid="quest-tracker">
      {next >= 0 && (
        <div {...nextRow} class={`mmo-next ${nextRow.class ?? ''}`} data-quest={questKey(next)}>
          <div class="label">{t('quest.next.label')}</div>
          <div class="tracker-text">
            <strong>{questTitle(q.content, next)}</strong>
          </div>
          <div class="tracker-text">{q.nextLine(next)}</div>
        </div>
      )}
      {live && (
        <div {...liveRow} data-quest={questKey(live.quest)}>
          <div class="label">{kindName(story.QUESTS[live.quest]?.kind ?? 'side')}</div>
          <div class="tracker-text">
            <strong>{questTitle(q.content, live.quest)}</strong>
          </div>
          <div class="tracker-text">
            <Objectives q={q} quest={live.quest} live={live} />
          </div>
        </div>
      )}
    </section>
  );
}

/**
 * Touch mode's quest sheet (client.md §9.5): the next story step and every active quest (the tracked one first), each
 * with its objectives, how far it is and a "Walk there" button that starts the map's auto-walk and closes the sheet.
 */
export function QuestSheet({ q, onWalk, onJournal }: { q: Quests; onWalk(quest: number): void; onJournal(): void }) {
  if (!questSheetOpen.value || !touchMode.value) return null;
  const close = (): void => {
    questSheetOpen.value = false;
  };
  // Read the marks so a quest whose mark appears gets its button.
  void q.marks.value;
  const active = q.active.value;
  const tracked = q.trackedQuest();
  const next = q.nextStory();
  const list = tracked ? [tracked, ...active.filter((a) => a.quest !== tracked.quest)] : active;
  const walkTo = (quest: number) =>
    q.targetOf(quest) && (
      <Btn
        class="btn primary mmo-sheet-walk"
        data-act="sheet-walk"
        title={t('walk.tracker', { name: q.targetOf(quest)?.label ?? '' })}
        onClick={() => {
          onWalk(quest);
          close();
        }}
      >
        {t('walk.map.walk')}
      </Btn>
    );
  return (
    <section
      class="plate mmo-panel mmo-quest-sheet"
      role="dialog"
      aria-label={t('quest.sheet.title')}
      data-testid="quest-sheet"
    >
      <header>
        <h2>{t('quest.sheet.title')}</h2>
        <div class="mmo-sheet-actions">
          <Btn
            class="btn"
            data-act="journal"
            onClick={() => {
              close();
              onJournal();
            }}
          >
            {t('hud.menu.journal')}
          </Btn>
          <Btn class="btn small" aria-label={t('social.close')} data-act="close" onClick={close}>
            ✕
          </Btn>
        </div>
      </header>
      <div class="body mmo-quest-list">
        {next >= 0 && !active.some((a) => a.quest === next) && (
          <div class="offer mmo-quest" data-quest={questKey(next)}>
            <div class="mmo-quest-head">
              <div>
                <div class="label">{t('quest.next.label')}</div>
                <strong>{questTitle(q.content, next)}</strong>
              </div>
              {walkTo(next)}
            </div>
            <p class="dim">{q.nextLine(next)}</p>
          </div>
        )}
        {list.map((a) => (
          <div class={`offer mmo-quest ${a === tracked ? 'tracked' : ''}`} key={a.quest} data-quest={questKey(a.quest)}>
            <div class="mmo-quest-head">
              <div>
                <div class="label">
                  {kindName(story.QUESTS[a.quest]?.kind ?? 'side')}
                  {a === tracked ? ` · ${t('quest.journal.tracking')}` : ''}
                </div>
                <strong>{questTitle(q.content, a.quest)}</strong>
              </div>
              {walkTo(a.quest)}
            </div>
            <Objectives q={q} quest={a.quest} live={a} />
          </div>
        ))}
        {next < 0 && list.length === 0 && <p class="dim">{t('quest.journal.none')}</p>}
      </div>
    </section>
  );
}

export function GuidePlate({ q }: { q: Quests }) {
  const hint = q.hint.value;
  const touch = touchMode.value;
  const locked = cameraView.value.lockYaw;
  const points = touch ? hint?.touchPoints : hint?.points;
  useEffect(() => {
    document.body.classList.toggle('guiding', !!hint);
    const el = points ? document.querySelector(points) : null;
    el?.setAttribute('data-hint', '1');
    return () => {
      el?.removeAttribute('data-hint');
      document.body.classList.remove('guiding');
    };
  }, [hint?.id, points]);
  if (!hint) return null;
  return (
    <section id="guide" class="plate" aria-label={t('quest.hint.label')} data-testid="tutorial" data-hint-id={hint.id}>
      <div class="words">
        <div class="label">
          {hint.total > 1 ? t('quest.hint.step', { n: hint.index + 1, total: hint.total }) : t('quest.hint.label')}
        </div>
        <p role="status" aria-live="polite">
          {t(touch ? (locked && hint.touchLocked) || hint.touch : (locked && hint.locked) || hint.line)}
        </p>
      </div>
      <Btn class="btn" data-act="hint-ok" onClick={() => q.dismissHint()}>
        {t('quest.hint.ok')}
      </Btn>
    </section>
  );
}

export function Prompt({ q, onUse }: { q: Quests; onUse(): void }) {
  const p = q.prompt.value;
  if (!p) return null;
  return (
    <section id="prompt" class="plate" aria-live="polite" data-testid="prompt">
      {touchMode.value ? (
        // No key to name on a phone: the whole line is the button (client.md §9.5).
        <Btn class="mmo-prompt-use" data-act="interact" onClick={onUse}>
          {p.line}
        </Btn>
      ) : (
        <>
          <Btn class="key" data-act="interact" onClick={onUse}>
            {p.key}
          </Btn>
          {p.line}
        </>
      )}
    </section>
  );
}

// ---- Journal ------------------------------------------------------------------------------------------------------

type JournalTab = 'active' | 'story' | 'repeat' | 'register' | 'done' | 'notebooks';

function ActiveTab({ q, e }: { q: Quests; e: Economy }) {
  const active = q.active.value;
  const tracked = q.trackedQuest();
  const [dropping, setDropping] = useState(-1);
  if (active.length === 0) return <p class="dim">{t('quest.journal.none')}</p>;
  return (
    <>
      {active.map((a) => {
        const row = story.QUESTS[a.quest];
        if (!row) return null;
        return (
          <div class="offer mmo-quest" key={a.quest} data-quest={questKey(a.quest)}>
            <div class="label">{kindName(row.kind)}</div>
            <strong>{questTitle(q.content, a.quest)}</strong>
            <small>{questSummary(q.content, a.quest)}</small>
            <Objectives q={q} quest={a.quest} live={a} />
            <Rewards q={q} quest={a.quest} xp={e.xpRule()} />
            <div class="mmo-actions">
              <Btn
                class={`btn small ${tracked?.quest === a.quest ? 'on' : ''}`}
                aria-pressed={tracked?.quest === a.quest}
                data-act="track"
                onClick={() => q.track(a.quest)}
              >
                {t(tracked?.quest === a.quest ? 'quest.journal.tracking' : 'quest.journal.track')}
              </Btn>
              {row.kind !== 'main' && row.kind !== 'event' && (
                <Btn
                  class="btn small danger"
                  data-act="abandon"
                  onClick={() => {
                    if (dropping === a.quest) q.abandon(a.quest);
                    setDropping(dropping === a.quest ? -1 : a.quest);
                  }}
                >
                  {t(dropping === a.quest ? 'quest.journal.abandonSure' : 'quest.journal.abandon')}
                </Btn>
              )}
            </div>
          </div>
        );
      })}
    </>
  );
}

function StoryTab({ q }: { q: Quests }) {
  const chapter = q.currentChapter();
  if (chapter < 0) return <p class="dim">{t('quest.journal.none')}</p>;
  const list = q.chapterQuests(chapter);
  const done = q.done.value;
  const active = new Set(q.active.value.map((a) => a.quest));
  const finished = list.filter((id) => done.has(id));
  const next = q.nextStory();
  const shown = list.filter((id) => done.has(id) || active.has(id) || id === next);
  const key = content.CHAPTER_KEYS[chapter] ?? '';
  return (
    <div data-testid="chapter" data-done={finished.length} data-total={list.length}>
      <p>
        <strong>
          {t('quest.journal.chapter', {
            n: story.CHAPTER_NUMBERS[chapter] ?? 0,
            name: text(q.content, `chapter.${key}.name`),
          })}
        </strong>
      </p>
      <div class="mmo-progress" role="meter" aria-valuenow={finished.length} aria-valuemax={list.length}>
        <i style={{ width: `${(finished.length / Math.max(1, list.length)) * 100}%` }} />
        <span>{t('quest.journal.progress', { done: finished.length, total: list.length })}</span>
      </div>
      <ul class="todo">
        {shown.map((id) => (
          <li key={id} class={done.has(id) ? 'done' : ''} data-quest={questKey(id)}>
            {done.has(id) ? '✓ ' : ''}
            {questTitle(q.content, id)}
            {id === next ? ` — ${q.nextLine(id)}` : ''}
          </li>
        ))}
      </ul>
      {list.length > shown.length && (
        <p class="dim">{t('quest.journal.more', { count: list.length - shown.length })}</p>
      )}
      {finished.length === list.length && <p>{t('quest.journal.chapterDone')}</p>}
    </div>
  );
}

function RepeatTab({ q }: { q: Quests }) {
  const done = q.done.value;
  const open = q.open.value;
  const active = new Set(q.active.value.map((a) => a.quest));
  const rows = (repeat: 'daily' | 'weekly'): ComponentChildren => {
    const list = story.QUESTS.flatMap((row, id) =>
      row.repeat === repeat && row.giver === 'npc' && (active.has(id) || done.has(id) || open.has(id)) ? [id] : [],
    );
    return (
      <>
        <div class="label">{t(`quest.journal.${repeat}`)}</div>
        {list.length === 0 && <p class="dim">{t('quest.journal.noRepeat')}</p>}
        {list.map((id) => (
          <div class="offer mmo-quest" key={id} data-quest={questKey(id)}>
            <strong>{questTitle(q.content, id)}</strong>
            <small>
              {active.has(id)
                ? t('quest.journal.onIt')
                : done.has(id)
                  ? t(`quest.journal.doneFor.${repeat}`)
                  : t('quest.next.talk', { name: npcName(q.content, story.QUESTS[id]?.giverNpc ?? -1) })}
            </small>
          </div>
        ))}
      </>
    );
  };
  const { start, end } = goldenHourLocalWindow();
  const bossTimes = goldenHourBossLocalTimes();
  const bossKey = GOLDEN_HOUR_BOSSES[0]?.event ?? 'the_inkwell';
  return (
    <>
      <div class="label">{t('quest.journal.events')}</div>
      <div class="offer mmo-quest" data-testid="golden-hour-schedule">
        <strong>{t('golden.title')}</strong>
        <small>
          {t('golden.schedule.line', {
            start,
            end,
            mul: GOLDEN_HOUR_XP_MUL,
            boss: text(q.content, `event.${bossKey}.name`),
            zone: text(q.content, 'zone.larkmeadow.name'),
            times: bossTimes,
          })}
        </small>
      </div>
      {rows('daily')}
      {rows('weekly')}
    </>
  );
}

function DoneTab({ q }: { q: Quests }) {
  const done = [...q.done.value].filter((id) => story.QUESTS[id]);
  if (done.length === 0) return <p class="dim">{t('quest.journal.noneDone')}</p>;
  return (
    <ul class="todo">
      {done.map((id) => (
        <li key={id} data-quest={questKey(id)}>
          ✓ {questTitle(q.content, id)}
        </li>
      ))}
    </ul>
  );
}

/** The lore notebooks (issue #195): each with its place, how many torn pages are found, the found pages' text in
 *  reading order (a blank line for a missing one) and the title a full notebook earned. */
function NotebooksTab({ q }: { q: Quests }) {
  const pages = q.pages.value;
  const [open, setOpen] = useState(-1);
  return (
    <>
      <p class="dim">{t('notebook.intro')}</p>
      {content.NOTEBOOK_KEYS.map((key, n) => {
        const info = content.NOTEBOOK_INFO[n];
        if (!info) return null;
        const found = info.pages.filter((_, p) => pages.has(n * NOTEBOOK_PAGES + p)).length;
        const full = found === info.pages.length;
        return (
          <div
            class="offer mmo-quest"
            key={key}
            data-testid="notebook"
            data-notebook={key}
            data-found={found}
            data-total={info.pages.length}
          >
            <div class="label">{text(q.content, `notebook.${key}.place`)}</div>
            <strong>{text(q.content, `notebook.${key}.name`)}</strong>
            <div class="mmo-progress" role="meter" aria-valuenow={found} aria-valuemax={info.pages.length}>
              <i style={{ width: `${(found / Math.max(1, info.pages.length)) * 100}%` }} />
              <span>{t('notebook.found', { done: found, total: info.pages.length })}</span>
            </div>
            {full && (
              <small>
                {t('notebook.reward', { name: text(q.content, `title.${content.TITLE_KEYS[info.title] ?? ''}.name`) })}
              </small>
            )}
            {found > 0 && (
              <div class="mmo-actions">
                <Btn class="btn small" aria-expanded={open === n} onClick={() => setOpen(open === n ? -1 : n)}>
                  {t(open === n ? 'notebook.close' : 'notebook.read')}
                </Btn>
              </div>
            )}
            {open === n && (
              <ol class="mmo-notebook">
                {info.pages.map((page, p) =>
                  pages.has(n * NOTEBOOK_PAGES + p) ? (
                    <li key={page}>{text(q.content, `notebook.${key}.page.${page}`)}</li>
                  ) : (
                    <li key={page} class="dim">
                      {t('notebook.missing')}
                    </li>
                  ),
                )}
              </ol>
            )}
          </div>
        );
      })}
    </>
  );
}

/** The Register: 28-box daily attendance sheet (docs/story/quests/grind.md). */
function RegisterTab({ q }: { q: Quests }) {
  const { boxCount, presentToday, minsLeft } = q.register.value;
  const level = q.level.value;
  const sheetIndex = presentToday && boxCount > 0 ? Math.floor((boxCount - 1) / 28) : Math.floor(boxCount / 28);
  const isFirst = sheetIndex === 0;
  const filled = presentToday && boxCount > 0 ? ((boxCount - 1) % 28) + 1 : boxCount % 28;
  const todayIndex = presentToday ? filled - 1 : filled;
  const boxes = isFirst ? story.REGISTER.firstSheet : story.REGISTER.repeatSheet;
  const [picked, setPicked] = useState<number>(-1);
  const selectedIndex = picked >= 0 && picked < boxes.length ? picked : todayIndex;
  const selectedBox = boxes[selectedIndex];
  const selectedState =
    selectedIndex < filled
      ? presentToday && selectedIndex === todayIndex
        ? 'today'
        : 'done'
      : selectedIndex === todayIndex
        ? 'today'
        : 'coming';

  return (
    <div class="mmo-register" data-testid="register-panel" data-sheet={sheetIndex + 1} data-filled={filled}>
      <div class="mmo-register-head">
        <strong>{isFirst ? t('register.sheet.first') : t('register.sheet.next', { n: sheetIndex + 1 })}</strong>
        <span class="mmo-register-count">{t('register.progress', { done: filled })}</span>
      </div>
      <p class={`mmo-register-status ${presentToday ? 'done' : ''}`} data-testid="register-status">
        {presentToday ? t('register.status.done') : t('register.status.pending', { mins: minsLeft })}
      </p>
      <p class="dim mmo-register-rule">{t('register.rule')}</p>
      {selectedBox && (
        <div class="mmo-register-detail" data-testid="register-detail">
          <div class="mmo-register-detail-head">
            <strong>{t('register.box.label', { n: selectedIndex + 1 })}</strong>
            {isFirst && selectedIndex < 7 && <span class="mmo-register-tag">{t('register.welcomeWeek')}</span>}
            <span class={`mmo-register-state ${selectedState}`}>
              {t(`register.state.${selectedState}` as MessageKey)}
            </span>
          </div>
          <div class="mmo-register-detail-rewards">
            {registerRewardLines(q.content, selectedBox.rewards, level).join(' · ')}
          </div>
        </div>
      )}
      <div class="mmo-register-grid" role="list" aria-label={t('register.title')}>
        {boxes.map((box, i) => {
          const done = i < filled && !(presentToday && i === todayIndex);
          const isToday = i === todayIndex;
          const state = done ? 'done' : isToday ? 'today' : 'coming';
          const milestone = (i + 1) % 7 === 0;
          const lines = registerRewardLines(q.content, box.rewards, level);
          return (
            <button
              key={i}
              type="button"
              role="listitem"
              class={`mmo-reg-box ${state}${milestone ? ' milestone' : ''}${selectedIndex === i ? ' selected' : ''}${presentToday && isToday ? ' ticked' : ''}`}
              data-box={i + 1}
              data-state={state}
              aria-pressed={selectedIndex === i}
              onClick={() => setPicked(i)}
            >
              <span class="mmo-reg-num">
                {i + 1}
                {(done || (presentToday && isToday)) && <span class="mmo-reg-check">✓</span>}
              </span>
              <span class="mmo-reg-reward">{lines[0] ?? ''}</span>
              {lines.length > 1 && <span class="mmo-reg-extra">+{lines.length - 1}</span>}
            </button>
          );
        })}
      </div>
    </div>
  );
}

export function JournalPanel({ q, e }: { q: Quests; e: Economy }) {
  const tab = (['active', 'story', 'repeat', 'register', 'done', 'notebooks'] as const).includes(
    q.journalTab.value as JournalTab,
  )
    ? (q.journalTab.value as JournalTab)
    : 'active';
  const setTab = (next: JournalTab) => {
    q.journalTab.value = next;
  };
  const tabs = (['active', 'story', 'repeat', 'register', 'done', 'notebooks'] as const).map(
    (id) => [id, t(`quest.journal.tab.${id}`)] as const,
  );
  return (
    <Panel id="journal" side="left" wide title={t('hud.menu.journal')} onClose={() => e.close()}>
      <Tabs tabs={tabs} value={tab} label={t('hud.menu.journal')} onChange={setTab} />
      {tab === 'active' && <ActiveTab q={q} e={e} />}
      {tab === 'story' && <StoryTab q={q} />}
      {tab === 'repeat' && <RepeatTab q={q} />}
      {tab === 'register' && <RegisterTab q={q} />}
      {tab === 'done' && <DoneTab q={q} />}
      {tab === 'notebooks' && <NotebooksTab q={q} />}
    </Panel>
  );
}
