// The Collection panel (mmo.md §12.8): the achievements and the collection book, opened from the game menu. Nothing of it
// is in the page while it is closed, and only the one open page of the collection draws its entries.
import { content } from '@repo/contract';
import { signal } from '@preact/signals';
import type { ComponentChildren } from 'preact';

import { t } from '../../shared/i18n';
import {
  achievementProgress,
  monsterPages,
  monsterStep,
  rewardOf,
  titleName,
  uniqueSource,
  type Book,
  type MonsterPage,
} from './book';
import type { Economy } from './economy';
import { Btn } from './economy-ui';
import { Panel, Tabs } from './pencil-panel';
import type { Quests } from './quests';
import { text } from './story-text';

type BookTab = 'achievements' | 'collection';
type Filter = 'all' | 'open' | 'done';

/** Kept while the panel is closed. */
const tab = signal<BookTab>('achievements');
const filter = signal<Filter>('all');
const openPage = signal('');

const shows = (f: Filter, done: boolean): boolean => f === 'all' || (f === 'done') === done;

function Bar({ done, total }: { done: number; total: number }) {
  return (
    <div class="mmo-progress" role="meter" aria-valuenow={done} aria-valuemin={0} aria-valuemax={total}>
      <i style={{ width: `${(Math.min(done, total) / Math.max(1, total)) * 100}%` }} />
      <span>{t('book.progress', { done, total })}</span>
    </div>
  );
}

function AchievementsTab({ q }: { q: Quests }) {
  const b = q.book.value;
  const level = q.level.value;
  const quests = q.done.value.size;
  const f = filter.value;
  const rows = content.ACHIEVEMENT_KEYS.flatMap((key, row) => {
    const done = b.achievements.has(row);
    if (!shows(f, done)) return [];
    return [
      <div class={`offer mmo-book-row ${done ? 'done' : ''}`} key={key} data-achievement={key} data-done={done}>
        <strong>
          {done && '✓ '}
          {text(q.content, `achievement.${key}.name`)}
        </strong>
        <small>{text(q.content, `achievement.${key}.desc`)}</small>
        <small class="dim">{rewardOf(q.content, row).join(' · ')}</small>
        {!done && (
          <Bar done={achievementProgress(row, b, level, quests)} total={content.ACHIEVEMENT_INFO[row]?.target ?? 1} />
        )}
      </div>,
    ];
  });
  return (
    <>
      <Bar done={b.achievements.size} total={content.ACHIEVEMENT_KEYS.length} />
      <div class="mmo-book-list">{rows}</div>
      {rows.length === 0 && <p class="dim">{t('book.none')}</p>}
    </>
  );
}

/** A page of the collection: its head with the progress, and its entries while it is the open one. */
function Page(props: {
  id: string;
  name: string;
  note: string;
  done: number;
  total: number;
  children(): ComponentChildren[];
}) {
  const open = openPage.value === props.id;
  const entries = open ? props.children() : [];
  return (
    <section class="offer mmo-book-page" data-page={props.id} data-done={props.done} data-total={props.total}>
      <Btn class="btn mmo-book-head" aria-expanded={open} onClick={() => (openPage.value = open ? '' : props.id)}>
        <span>{props.name}</span>
        <span aria-hidden="true">{open ? '▾' : '▸'}</span>
      </Btn>
      <Bar done={props.done} total={props.total} />
      {props.note && <small class="dim">{props.note}</small>}
      {open && <div class="mmo-book-entries">{entries}</div>}
      {open && entries.length === 0 && <p class="dim">{t('book.none')}</p>}
    </section>
  );
}

function Entry(props: { id: string; known: boolean; name: string; step?: number; children?: ComponentChildren }) {
  return (
    <div class={`mmo-book-entry ${props.known ? '' : 'unknown'}`} data-entry={props.id} data-step={props.step}>
      <strong>{props.known ? props.name : t('book.unknown')}</strong>
      {props.children}
    </div>
  );
}

function monsterEntries(q: Quests, b: Book, page: MonsterPage, f: Filter): ComponentChildren[] {
  return page.monsters.flatMap((m) => {
    const kills = b.kills[m] ?? 0;
    const { step, next } = monsterStep(m, kills);
    if (!shows(f, step === 3)) return [];
    const key = content.MONSTER_KEYS[m] ?? '';
    return [
      <Entry key={key} id={key} known={step > 0} step={step} name={text(q.content, `monster.${key}.name`)}>
        <small>{t(`book.step.${step as 0 | 1 | 2 | 3}`)}</small>
        {step === 3 ? (
          <small>{t('book.kills', { count: kills })}</small>
        ) : (
          step > 0 && <Bar done={kills} total={next} />
        )}
      </Entry>,
    ];
  });
}

function uniqueEntries(q: Quests, b: Book, f: Filter): ComponentChildren[] {
  return content.UNIQUE_KEYS.flatMap((key, u) => {
    const found = b.uniques.has(u);
    if (!shows(f, found)) return [];
    const source = found ? '' : uniqueSource(q.content, u);
    return [
      <Entry key={key} id={key} known={found} name={text(q.content, `unique.${key}.name`)}>
        {found && <small>{t('book.found')}</small>}
        {source && <small class="dim">{t('book.source', { places: source })}</small>}
      </Entry>,
    ];
  });
}

/** The kinds only a Tamer draws (`PET_SKETCH` marks the soldiers of the other classes). */
const COMPANIONS: readonly number[] = content.PET_KEYS.flatMap((_, i) => (content.PET_SKETCH[i] ? [] : [i]));

function CollectionTab({ q }: { q: Quests }) {
  const b = q.book.value;
  const f = filter.value;
  const c = q.content;
  const met = (p: MonsterPage): number => p.monsters.filter((m) => (b.kills[m] ?? 0) > 0).length;
  const drawn = COMPANIONS.filter((p) => (b.bonds[p] ?? 0) > 0);
  const uniqueTitles = (['quarter', 'half', 'all'] as const).map((k) => titleName(c, `col_uniques_${k}`));
  return (
    <>
      {monsterPages(c, b).map((p) => (
        <Page
          key={p.id}
          id={p.id}
          name={p.name}
          note={p.title && t('book.reward.title', { name: titleName(c, p.title) })}
          done={met(p)}
          total={p.monsters.length}
        >
          {() => monsterEntries(q, b, p, f)}
        </Page>
      ))}
      <Page
        id="uniques"
        name={t('book.page.uniques')}
        note={t('book.page.titles', { names: uniqueTitles.join(', ') })}
        done={b.uniques.size}
        total={content.UNIQUE_KEYS.length}
      >
        {() => uniqueEntries(q, b, f)}
      </Page>
      {(drawn.length > 0 || content.CLASS_KEYS[q.classId] === 'tamer') && (
        <Page id="companions" name={t('book.page.companions')} note="" done={drawn.length} total={COMPANIONS.length}>
          {() =>
            COMPANIONS.filter((p) => shows(f, drawn.includes(p))).map((p) => {
              const key = content.PET_KEYS[p] ?? '';
              const bond = b.bonds[p] ?? 0;
              return (
                <Entry key={key} id={key} known={bond > 0} name={text(c, `pet.${key}.name`)}>
                  {bond > 0 && <small>{t('book.bond', { n: bond })}</small>}
                </Entry>
              );
            })
          }
        </Page>
      )}
    </>
  );
}

export function BookPanel({ q, e }: { q: Quests; e: Economy }) {
  const tabs = (['achievements', 'collection'] as const).map((id) => [id, t(`book.tab.${id}`)] as const);
  return (
    <Panel id="book" side="left" wide title={t('book.title')} onClose={() => e.close()}>
      <Tabs tabs={tabs} value={tab.value} label={t('book.title')} onChange={(next) => (tab.value = next)} />
      <div class="mmo-book-filter" role="group" aria-label={t('book.filter')}>
        {(['all', 'open', 'done'] as const).map((id) => (
          <Btn
            key={id}
            class={`btn small ${filter.value === id ? 'on' : ''}`}
            aria-pressed={filter.value === id}
            data-filter={id}
            onClick={() => (filter.value = id)}
          >
            {t(`book.filter.${id}`)}
          </Btn>
        ))}
      </div>
      {tab.value === 'achievements' ? <AchievementsTab q={q} /> : <CollectionTab q={q} />}
    </Panel>
  );
}
