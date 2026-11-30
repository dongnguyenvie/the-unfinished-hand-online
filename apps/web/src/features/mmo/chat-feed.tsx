// The phone's chat feed (client.md §9.5): while the chat sheet is closed, the newest player lines float over the game
// above the chat button, text only in the chat's channel colours with a paper halo, and fade away. It reads
// `Social.chat`, so a blocked player's lines ('Chặn chat') never show and blocking one removes theirs. Nothing here
// runs per frame: it renders on a chat line, on the sheet opening or closing and when a line's fade ends; the fade is
// a CSS animation (mmo.css) whose negative delay, set once when the line mounts, is the line's age then.
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';

import { t } from '../../shared/i18n';
import { channelClass, chatTag } from './chat-channels';
import { CHANNEL, type ChatEntry, type Social } from './social';
import { chatOpen, touchMode } from './touch-mode';

/** At most this many lines, newest at the bottom. */
const FEED_LINES = 4;
/** How long a line stays (ms); whispers and party lines a little longer. mmo.css fades it in and out over this. */
const LIFE_MS = 8_000;
const LIFE_LONG_MS = 12_000;
/** A line this close to its end has faded out: an `animationend` that comes a hair early still drops it. */
const END_SLACK_MS = 100;

/** System lines, offline replies and login notices stay in the sheet: they are toasts already, answers to a line typed
 *  there, or (logins) too many on a busy World. */
function shown(l: ChatEntry): boolean {
  return !l.notice && l.channel !== CHANNEL.system && l.channel !== CHANNEL.offline && channelClass(l.channel) !== '';
}

function life(l: ChatEntry): number {
  return l.channel === CHANNEL.whisper || l.channel === CHANNEL.party || l.channel === CHANNEL.raid
    ? LIFE_LONG_MS
    : LIFE_MS;
}

const NONE: readonly ChatEntry[] = [];

/**
 * Hides (`.cut`) the lines that do not fit whole in the feed's box (the oldest, on a short screen) or that lie under a
 * banner of the top slot (`.hud-center`), so no line shows half. Run after a render and when the feed or the window
 * changes size, never per frame.
 */
function cutLines(feed: HTMLElement): void {
  const top = feed.getBoundingClientRect().top;
  const banners = document.querySelectorAll('.hud-center > *');
  for (const p of feed.children) {
    const r = p.getBoundingClientRect();
    let cut = r.top < top - 0.5;
    for (let i = 0; i < banners.length && !cut; i++) {
      const b = (banners[i] as Element).getBoundingClientRect();
      cut = b.width > 0 && r.left < b.right && r.right > b.left && r.top < b.bottom && r.bottom > b.top;
    }
    p.classList.toggle('cut', cut);
  }
}

/** The lines to float now: player lines said after `since` and not faded yet, newest last. */
function recent(log: readonly ChatEntry[], since: number, now: number): readonly ChatEntry[] {
  const out: ChatEntry[] = [];
  for (let i = log.length - 1; i >= 0 && out.length < FEED_LINES; i--) {
    const l = log[i] as ChatEntry;
    if (!shown(l) || l.at <= since) continue;
    if (now - l.at < life(l) - END_SLACK_MS) out.push(l);
  }
  return out.reverse();
}

export function ChatFeed({ s }: { s: Social }) {
  const touch = touchMode.value;
  const open = chatOpen.value;
  const log = s.chat.value;
  // A fade ended: render again, which drops that line.
  const [, setEnded] = useState(0);
  // Lines said before the sheet last closed were read there.
  const since = useRef(0);
  const wasOpen = useRef(open);
  if (wasOpen.current && !open) since.current = Date.now();
  wasOpen.current = open;
  const lines = touch && !open ? recent(log, since.current, Date.now()) : NONE;
  const on = lines.length > 0;
  const box = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    if (box.current) cutLines(box.current);
  });
  useEffect(() => {
    const el = box.current;
    if (!on || !el) return;
    const again = (): void => cutLines(el);
    const watch = new ResizeObserver(again);
    watch.observe(el);
    window.addEventListener('resize', again);
    return () => {
      watch.disconnect();
      window.removeEventListener('resize', again);
    };
  }, [on]);
  if (!on) return null;
  return (
    <div
      ref={box}
      class="chat-feed"
      role="log"
      aria-live="polite"
      aria-label={t('touch.chat.feed')}
      data-testid="chat-feed"
      onAnimationEnd={() => setEnded((n) => n + 1)}
    >
      {lines.map((l) => (
        <FeedLine key={l.id} l={l} />
      ))}
    </div>
  );
}

/**
 * One floating line. Its fade's delay is fixed when it mounts (minus its age then): CSS adds a changed delay to the
 * animation's start, so setting it again on each render would run the fade ahead.
 */
function FeedLine({ l }: { l: ChatEntry }) {
  const [style] = useState(() => ({
    animationDuration: `${life(l)}ms`,
    animationDelay: `${-Math.max(0, Date.now() - l.at)}ms`,
  }));
  const who = l.sent ? t('social.chat.to', { name: l.name }) : l.name;
  return (
    <p class={channelClass(l.channel)} style={style}>
      <span class="chat-tag">{chatTag(l.channel)}</span> {l.guildTag && `[${l.guildTag}] `}
      {who && <b>{who}: </b>}
      {l.text}
    </p>
  );
}
