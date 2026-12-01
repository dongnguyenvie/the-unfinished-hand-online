// The phone's chat preview (client.md §9.5, owner's request 2026-11-30): while the chat sheet is closed, a small paper
// plate over the game shows the last 3 lines of the 'Tất cả' view in the chat's channel colours, newest at the bottom,
// so a player who never opens the chat still sees what people say. A line wraps to at most two rows, then an ellipsis;
// the welcome line (a client-made line with a link) shows whole for 10 s. A tap on it opens the sheet on 'Tất cả'; its
// chevron folds it to the newest line (this device only, `localStorage`). It reads `Social.chat`, so a muted player's
// lines ('Chặn chat') never show and muting one removes theirs. Nothing here runs per frame: it renders on a chat line,
// on the sheet opening or closing, on a fold and once when a whole line's 10 s end; a new line's brief highlight is a
// CSS animation.
import { signal } from '@preact/signals';
import type { JSX } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';

import { t } from '../../shared/i18n';
import { channelClass, chatTag } from './chat-channels';
import { CHANNEL, type ChatEntry, type Social } from './social';
import { chatOpen, touchMode } from './touch-mode';

/** Lines shown, newest at the bottom; folded, the newest only. */
const PREVIEW_LINES = 3;
/** A line with a link (the welcome, the reminder) stays whole this long after it arrived, then clamps like the rest. */
const WHOLE_MS = 10_000;
/** A line this young when it mounts is new: it lights up briefly (mmo.css `chat-preview-new`). */
const FRESH_MS = 1500;
/** The fold, per device (never synced). */
const FOLD_KEY = 'mmo.chat.fold';
/** The count of lines the plate does not show tops out here ("+99"). */
const MORE_MAX = 99;

function loadFold(): boolean {
  try {
    return localStorage.getItem(FOLD_KEY) === '1';
  } catch {
    return false; // Storage off: three lines.
  }
}

/** Folded to the newest line. */
const folded = signal(loadFold());

function setFold(on: boolean): void {
  folded.value = on;
  try {
    if (on) localStorage.setItem(FOLD_KEY, '1');
    else localStorage.removeItem(FOLD_KEY);
  } catch {
    // Storage off: kept until the page closes.
  }
}

/** System lines, offline replies and login notices stay in the sheet: they are toasts already, answers to a line typed
 *  there, or (logins) too many on a busy World. */
function shown(l: ChatEntry): boolean {
  return (
    !l.notice &&
    (l.channel !== CHANNEL.system || !!l.link) &&
    l.channel !== CHANNEL.offline &&
    channelClass(l.channel) !== ''
  );
}

/** A client-made line with a link (the welcome, the reminder) stays whole for WHOLE_MS after it arrived. */
function isWhole(l: ChatEntry, now: number): boolean {
  return !!l.link && now < l.at + WHOLE_MS;
}

/**
 * Hides (`.cut`, `display: none`) the oldest lines while the plate's lines overflow its height (a short screen, the
 * interact prompt up), never the newest. A newest line that is taller than the plate on its own (a whole line)
 * scrolls inside it instead. It depends on the plate's own layout only, so it runs after a render and when the plate or
 * the window changes size, never per frame.
 */
function fitLines(list: HTMLElement): void {
  const rows = list.children;
  for (const el of rows) el.classList.remove('cut');
  for (let i = 0; i < rows.length - 1 && list.scrollHeight > list.clientHeight + 0.5; i++) {
    (rows[i] as HTMLElement).classList.add('cut');
  }
}

/** The plate's lines, newest last, and how many player lines came since `since` that it does not show. */
function pick(log: readonly ChatEntry[], n: number, since: number): { lines: ChatEntry[]; more: number } {
  const lines: ChatEntry[] = [];
  let fresh = 0;
  for (let i = log.length - 1; i >= 0; i--) {
    const l = log[i] as ChatEntry;
    if (!shown(l)) continue;
    const isNew = l.at > since && !l.sent;
    if (lines.length < n) lines.push(l);
    else if (isNew) fresh += 1;
    else break;
  }
  return { lines: lines.reverse(), more: Math.min(fresh, MORE_MAX) };
}

export function ChatPreview({ s }: { s: Social }) {
  const touch = touchMode.value;
  const open = chatOpen.value;
  const log = s.chat.value;
  const fold = folded.value;
  // Lines said before the sheet last closed (or before the game started) were read: the "+N" counts the others.
  const since = useRef(Date.now());
  const wasOpen = useRef(open);
  if (wasOpen.current && !open) since.current = Date.now();
  wasOpen.current = open;
  const on = touch && !open;
  const { lines, more } = on ? pick(log, fold ? 1 : PREVIEW_LINES, since.current) : { lines: [], more: 0 };
  // A whole system line clamps when its time is up: one timeout re-renders the plate then, and it refits.
  const now = Date.now();
  let wholeUntil = 0;
  for (const l of lines) {
    if (isWhole(l, now) && (!wholeUntil || l.at + WHOLE_MS < wholeUntil)) wholeUntil = l.at + WHOLE_MS;
  }
  const [, tick] = useState(0);
  useEffect(() => {
    if (!wholeUntil) return;
    const id = setTimeout(() => tick((n) => n + 1), wholeUntil - Date.now() + 10);
    return () => clearTimeout(id);
  }, [wholeUntil]);
  const list = useRef<HTMLButtonElement>(null);
  useLayoutEffect(() => {
    if (list.current) fitLines(list.current);
  });
  useEffect(() => {
    const el = list.current;
    if (!on || !el) return;
    const again = (): void => fitLines(el);
    const watch = new ResizeObserver(again);
    watch.observe(el);
    window.addEventListener('resize', again);
    return () => {
      watch.disconnect();
      window.removeEventListener('resize', again);
    };
  }, [on]);
  if (!on) return null;
  const openSheet = (e: JSX.TargetedMouseEvent<HTMLButtonElement>): void => {
    if (e.detail) e.currentTarget.blur();
    s.openTab('all');
    chatOpen.value = true;
  };
  return (
    <div
      class={`chat-preview${fold ? ' one' : ''}`}
      role="log"
      aria-live="polite"
      aria-label={t('touch.chat.feed')}
      data-testid="chat-preview"
    >
      <button
        ref={list}
        type="button"
        class="chat-preview-lines"
        title={t('touch.chat.open')}
        data-testid="chat-preview-open"
        onClick={openSheet}
      >
        {lines.length === 0 ? (
          <span class="chat-preview-line hint">{t('touch.chat.empty')}</span>
        ) : (
          lines.map((l) => <PreviewLine key={l.id} l={l} whole={isWhole(l, now)} />)
        )}
      </button>
      <button
        type="button"
        class="chat-preview-fold"
        aria-pressed={fold}
        aria-label={fold ? t('touch.chat.unfold') : t('touch.chat.fold')}
        data-testid="chat-preview-fold"
        onClick={(e) => {
          if (e.detail) e.currentTarget.blur();
          setFold(!fold);
        }}
      >
        {fold ? '⌃' : '⌄'}
      </button>
      {more > 0 && (
        <span class="chat-preview-more" data-testid="chat-preview-more" aria-hidden="true">
          +{more}
        </span>
      )}
    </div>
  );
}

/** One line, up to two rows. Whether it is new is fixed when it mounts: a line shown again after the sheet closes does
 *  not light up. A whole one (see `isWhole`) is not clamped. */
function PreviewLine({ l, whole }: { l: ChatEntry; whole: boolean }) {
  const [fresh] = useState(() => Date.now() - l.at < FRESH_MS);
  const who = l.sent ? t('social.chat.to', { name: l.name }) : l.name;
  return (
    <span class={`chat-preview-line ${channelClass(l.channel)}${fresh ? ' fresh' : ''}${whole ? ' full' : ''}`}>
      <span class="chat-tag">{chatTag(l.channel)}</span> {l.guildTag && `[${l.guildTag}] `}
      {who && <b>{who}: </b>}
      {l.loc && <span aria-hidden="true">📍 </span>}
      {l.text}
      {l.link && (
        <>
          {' '}
          <span
            class="chat-link"
            role="link"
            onClick={(e) => {
              // The row sits in the button that opens the sheet: a tap on the link only opens the group.
              e.stopPropagation();
              window.open(l.link, '_blank', 'noopener,noreferrer');
            }}
          >
            {l.linkLabel || l.link}
          </span>
        </>
      )}
    </span>
  );
}
