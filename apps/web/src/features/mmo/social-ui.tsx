// The PK and social HUD (mmo.md §11, §15; P30), drawn with the vendored pencil sheets (`.plate`, `.btn`, `.offer`,
// `.panel`, `#log`) plus the few rules of mmo.css. It reads only `Social` signals.
import type { JSX } from 'preact';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';

import { t, type MessageKey } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { zoneLabel } from '../../shared/i18n/content-text';
import { hud } from '../world/hud-store';
import { ChatPreview } from './chat-preview';
import { channelClass, chatTag } from './chat-channels';
import { enterAction, isSentEcho, submitAction } from './chat-send';
import type { SharedLoc } from './chat-share';
import { FOLLOW, ONLINE_LIST } from './online';
import { modeName, PK_MODES } from './pk';
import {
  CHAT_TABS,
  PARTY_MAX,
  SEND_TABS,
  type ChatEntry,
  type ChatTab,
  type PartyRow,
  type PlayerPick,
  memberPerson,
  type Person,
  type SendTab,
  type Social,
} from './social';
import { chatOpen, touchMode } from './touch-mode';
import type { Friend, FriendRequest, SocialInvite, SocialMember } from './social-api';

const TAB_NAMES: Record<ChatTab, MessageKey> = {
  all: 'social.tab.all',
  say: 'social.tab.say',
  party: 'social.tab.party',
  guild: 'social.tab.guild',
  whisper: 'social.tab.whisper',
  world: 'social.tab.world',
};
const HOUSES = ['sepia', 'graphite', 'chalk'] as const;
/** `pvp::VENDETTA_GOLD` and `pvp::VENDETTA_MS`. */
const VENDETTA_GOLD = 500;
const VENDETTA_MINUTES = 30;
/** The lines a log that scrolls keeps: the whole kept history (50 per public channel), on the desktop and in the
 *  open chat sheet on a phone. */
const LINES_SHEET = 50;

const blurAfterClick = (e: JSX.TargetedMouseEvent<HTMLButtonElement>): void => {
  // A focused button would take the next Space or Enter meant for the game.
  if (e.detail) e.currentTarget.blur();
};

export function Btn({ children, onClick, ...rest }: JSX.ButtonHTMLAttributes<HTMLButtonElement> & { onClick(): void }) {
  return (
    <button
      type="button"
      {...rest}
      onClick={(e) => {
        blurAfterClick(e);
        onClick();
      }}
    >
      {children}
    </button>
  );
}

// ---- Left column: the party frame and chat -----------------------------------------------------------

/** Pending party invites (put aside ones too: the frame's badge brings them back). */
function partyInvites(s: Social): number {
  return s.overview.value?.invites.filter((i) => i.kind === 'party').length ?? 0;
}

/** The badge's tap: the party invites put aside show again, and the Social panel lists them. */
function showPartyInvites(s: Social): void {
  const ids =
    s.overview
      .peek()
      ?.invites.filter((i) => i.kind === 'party')
      .map((i) => i.id) ?? [];
  s.dismissed.value = s.dismissed.peek().filter((id) => !ids.includes(id));
  s.panel.value = 'social';
}

/** "Invite more": the online list (its rows have Invite to party), or the Social panel's name field. */
function inviteMore(s: Social): void {
  s.memberPick.value = null;
  s.panel.value = ONLINE_LIST ? 'online' : 'social';
}

/** The detail line of a member row: level and class, then the zone when it is not ours, or offline. */
function memberLine(s: Social, m: SocialMember, content: ContentText): string {
  const level = t('hud.level', { level: m.level });
  const cls = m.class ? (content[`class.${m.class}.name`] ?? '') : '';
  const head = cls ? `${level} · ${cls}` : level;
  if (!m.online) return `${head} · ${t('social.party.offline')}`;
  if (s.elsewhere(m)) return `${head} · ${zoneLabel(content, m.zoneKey ?? '', m.zoneKey ?? '')}`;
  return head;
}

/** The touch row's short note: the level, or the zone's name when it is not ours, or offline. */
function memberShort(s: Social, m: SocialMember, content: ContentText): string {
  if (!m.online) return t('social.party.offline');
  if (s.elsewhere(m)) return zoneLabel(content, m.zoneKey ?? '', m.zoneKey ?? '');
  return t('hud.level', { level: m.level });
}

/** One member of the HUD party frame. Its own component, so a health change redraws this row only. */
function MemberRow({ s, r, leader, content }: { s: Social; r: PartyRow; leader: boolean; content: ContentText }) {
  const m = r.member;
  const hp = r.hp.value;
  const away = s.elsewhere(m);
  const open = s.person.value?.characterId === m.characterId;
  const targeted = hp >= 0 && s.targeted.value?.name === m.name;
  const state = !m.online ? 'off' : away ? 'zone' : hp >= 0 ? 'seen' : 'near';
  const touch = touchMode.value;
  // Resolved when the member changes, not on each health write. On touch the row is one line: the name and, at its
  // end, the level (or where they are when not in our zone).
  const line = useMemo(
    () => (touch ? memberShort(s, m, content) : memberLine(s, m, content)),
    [m, s.zoneKey.value, content, touch],
  );
  const row = (
    <button
      type="button"
      class={`mmo-member ${m.online ? '' : 'away'} ${targeted ? 'on' : ''}`}
      data-name={m.name}
      data-state={state}
      aria-expanded={open}
      onClick={(e) => {
        blurAfterClick(e);
        s.tapMember(m);
      }}
      onContextMenu={(e) => {
        e.preventDefault();
        s.openPerson(memberPerson(m));
      }}
    >
      <span class="who">
        <span class="name">
          {leader && (
            <b class="mmo-lead" title={t('social.party.leader')}>
              ★{' '}
            </b>
          )}
          {m.name}
        </span>
        <span class="dim small">{line}</span>
      </span>
      {state === 'seen' || state === 'near' ? (
        <span class={`bar hp ${hp < 0 ? 'unseen' : ''}`}>
          <i style={{ transform: `scaleX(${hp < 0 ? 0 : hp})` }} />
        </span>
      ) : null}
    </button>
  );
  // On touch the row's second tap opens the card; with a mouse a small "Details" sits beside it.
  if (touch) return row;
  return (
    <div class="mmo-member-row" data-name={m.name}>
      {row}
      <Btn
        class="btn small mmo-details"
        data-act="details"
        title={t('person.detailsOf', { name: m.name })}
        onClick={() => s.openPerson(memberPerson(m))}
      >
        {t('person.details')}
      </Btn>
    </div>
  );
}

/** The player's own party actions, from the frame header's ⋯: invite more, leave, and on touch (where the header
 *  folds the frame) the Party & Guild panel. (Another member's actions are on their Details card, `PersonCard`.) */
function MemberActions({ s, panel = false }: { s: Social; panel?: boolean }) {
  const busy = s.busy.value;
  return (
    <div class="mmo-actions">
      {panel && (
        <Btn
          class="btn small"
          data-act="panel"
          onClick={() => {
            s.memberPick.value = null;
            s.panel.value = 'social';
          }}
        >
          {t('social.party.openPanel')}
        </Btn>
      )}
      <Btn class="btn small" data-act="invite" onClick={() => inviteMore(s)}>
        {t('social.party.invite')}
      </Btn>
      <Btn
        class="btn small"
        data-act="leave"
        disabled={busy}
        onClick={() => {
          s.memberPick.value = null;
          void s.leaveParty();
        }}
      >
        {t('social.party.leave')}
      </Btn>
    </div>
  );
}

/** The HUD party frame (client.md §11.1): always on screen while the player is in a party, a party of one too. The
 *  header opens the party in the Social panel; a member row targets them while in sight, else (or on a second tap)
 *  opens their actions. On touch it folds to a pill with a mark per member and the header folds and unfolds it;
 *  unfolded it fits its box (§9.5): one header line, one line per member, the Social panel in the ⋯ sheet. It redraws on the
 *  overview's reads and on a member's health signal (written about 10 times a second, `Social.endFrame`), never per
 *  frame. */
export function PartyFrame({ s, content }: { s: Social; content: ContentText }) {
  const o = s.overview.value;
  const party = o?.party;
  const invites = partyInvites(s);
  const touch = touchMode.value;
  if (!party) {
    // Not in a party: only a waiting invite shows, as a small badge, so a "Not now" is not lost.
    if (invites === 0) return null;
    return (
      <section id="party" class="plate mmo-party invite-only" aria-label={t('social.party.title')}>
        <Btn class="mmo-party-invites" data-testid="party-invite-badge" onClick={() => showPartyInvites(s)}>
          {t('social.party.invites')}
          <b class="mmo-badge">{invites}</b>
        </Btn>
      </section>
    );
  }
  const rows = s.partyRows.value;
  const size = party.members.length;
  const leads = party.leader === s.characterId;
  const open = !touch || s.partyOpen.value;
  const picked = s.memberPick.value;
  const self = party.members.find((m) => m.characterId === s.characterId) ?? null;
  return (
    <section
      id="party"
      class={`plate mmo-party ${open ? 'open' : 'folded'}`}
      aria-label={t('social.party.title')}
      data-size={size}
    >
      <header class="mmo-party-head">
        <Btn
          class="mmo-party-title"
          data-testid="party-head"
          aria-expanded={touch ? open : undefined}
          title={touch ? (open ? t('social.party.fold') : undefined) : t('social.party.openPanel')}
          onClick={() => {
            // On touch the header folds and unfolds the frame; the Party & Guild panel is in the ⋯ sheet.
            if (!touch) s.panel.value = 'social';
            else {
              s.partyOpen.value = !open;
              if (open) s.memberPick.value = null;
            }
          }}
        >
          {leads && (
            <b class="mmo-lead" title={t('social.party.youLead')}>
              ★{' '}
            </b>
          )}
          {t(touch ? 'social.party.headShort' : 'social.party.head', { count: size, max: PARTY_MAX })}
          {!open && (
            <span class="mmo-party-pips" aria-hidden="true">
              {rows.map((r) => (
                <PartyPip r={r} s={s} key={r.member.characterId} />
              ))}
            </span>
          )}
        </Btn>
        {invites > 0 && (
          <Btn
            class="mmo-party-invites"
            data-testid="party-invite-badge"
            title={t('social.party.invites')}
            onClick={() => showPartyInvites(s)}
          >
            ✉<b class="mmo-badge">{invites}</b>
          </Btn>
        )}
        {open && self && (
          <Btn
            class="btn small mmo-party-more"
            data-testid="party-self"
            aria-label={t('social.party.yours')}
            aria-expanded={picked?.characterId === self.characterId}
            onClick={() => (s.memberPick.value = picked?.characterId === self.characterId ? null : self)}
          >
            ⋯
          </Btn>
        )}
      </header>
      {open &&
        rows.map((r) => (
          <MemberRow
            s={s}
            r={r}
            leader={party.leader === r.member.characterId}
            content={content}
            key={r.member.characterId}
          />
        ))}
      {open && rows.length === 0 && (
        <div class="mmo-party-alone" data-testid="party-alone">
          <span class="dim small">{t(touch ? 'social.party.aloneShort' : 'social.party.alone')}</span>
          <Btn class="btn small" data-act="invite" onClick={() => inviteMore(s)}>
            {t('social.party.invite')}
          </Btn>
        </div>
      )}
      {open && picked && !touch && (
        <div class="mmo-party-acts" data-testid="party-actions" data-name={picked.name}>
          <MemberActions s={s} />
        </div>
      )}
    </section>
  );
}

/** A folded frame's mark for one member: a short bar while in sight, a dot otherwise. */
function PartyPip({ s, r }: { s: Social; r: PartyRow }) {
  const hp = r.hp.value;
  const m = r.member;
  const state = !m.online ? 'off' : s.elsewhere(m) ? 'zone' : hp >= 0 ? 'seen' : 'near';
  return <i class={`pip ${state}`}>{state === 'seen' && <i style={{ transform: `scaleX(${hp})` }} />}</i>;
}

/** Touch mode: the player's own party actions (the frame's ⋯) as a sheet like the player menu (client.md §9.5). */
function MemberSheet({ s }: { s: Social }) {
  const m = s.memberPick.value;
  if (!m || !touchMode.value || !s.overview.value?.party) return null;
  const self = m.characterId === s.characterId;
  return (
    <section
      id="party-member-sheet"
      class="plate mmo-panel mmo-player-sheet"
      role="dialog"
      data-testid="party-actions"
      data-name={m.name}
      aria-label={self ? t('social.party.yours') : t('social.player.title', { name: m.name })}
    >
      <header>
        <h2>
          {self ? t('social.party.title') : m.name}{' '}
          <span class="dim">
            {self
              ? t('social.party.head', { count: s.overview.value.party.members.length, max: PARTY_MAX })
              : t('hud.level', { level: m.level })}
          </span>
        </h2>
        <Btn class="btn small" aria-label={t('social.close')} onClick={() => (s.memberPick.value = null)}>
          ✕
        </Btn>
      </header>
      <div class="body">
        <MemberActions s={s} panel={self} />
      </div>
    </section>
  );
}

/** `HH:MM` of a chat line, in the player's time zone. */
function clock(at: number): string {
  const d = new Date(at);
  return `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`;
}

/** "Larkmeadow (120, -45)", or "Larkmeadow (in a dungeon)". */
function shareLabel(text: ContentText, loc: SharedLoc): string {
  const zone = zoneLabel(text, loc.key, t('social.share.unknownZone'));
  return loc.instance
    ? t('social.share.inInstance', { zone })
    : t('social.share.at', { zone, x: String(loc.x), z: String(loc.z) });
}

/** A shared location's chip (issue 305): one click shows the place on the map (`Social.onShareMap`): in this zone the
 *  map opens on the walk pin, in another zone on the way there (the map draws only this zone). */
function ShareChip({ s, line, content }: { s: Social; line: ChatEntry; content: ContentText }) {
  const loc = line.loc;
  if (!loc) return null;
  const label = shareLabel(content, loc);
  const who = line.sent ? s.name : line.name || label;
  const show = t('social.share.map');
  return (
    <span class="chat-share">
      <button
        type="button"
        class="chat-share-chip"
        data-testid="chat-share-chip"
        data-zone={loc.key}
        data-x={loc.x}
        data-z={loc.z}
        title={show}
        aria-label={`${show}: ${label}`}
        onClick={() => s.onShareMap?.(loc, who)}
      >
        <span aria-hidden="true">📍</span> {label}
      </button>{' '}
    </span>
  );
}

/** Renders a rare-find news line with the item name coloured by its rarity (`--r-legendary` / `--r-unique`). */
function NewsItemText({ text, item, rarity }: { text: string; item: string; rarity: 'legendary' | 'unique' }) {
  const at = text.indexOf(item);
  if (at < 0) return <>{text}</>;
  return (
    <>
      {text.slice(0, at)}
      <span class={`chat-item r-${rarity}`}>{item}</span>
      {text.slice(at + item.length)}
    </>
  );
}

/** `tagged`: the 'all' tab, where each line names its channel. */
function Line({ s, line, tagged, content }: { s: Social; line: ChatEntry; tagged: boolean; content: ContentText }) {
  const cls = channelClass(line.channel);
  const label = line.sent ? t('social.chat.to', { name: line.name }) : line.name;
  return (
    <p class={cls}>
      <time class="dim" dateTime={new Date(line.at).toISOString()}>
        {clock(line.at)}{' '}
      </time>
      {tagged && <span class="chat-tag">{chatTag(line.channel)} </span>}
      {line.guildTag && <span class="dim">[{line.guildTag}] </span>}
      {line.name && !line.notice && !line.official && (
        <>
          <button
            type="button"
            class="mmo-speaker"
            title={t('social.player.whisper')}
            onClick={() => void s.whisper(line.name)}
          >
            {label}
          </button>
          {': '}
        </>
      )}
      <ShareChip s={s} line={line} content={content} />
      {line.official && <b>{line.name}: </b>}
      {line.item && line.itemRarity ? (
        <NewsItemText text={line.text} item={line.item} rarity={line.itemRarity} />
      ) : (
        line.text
      )}
      {line.link && (
        <>
          {' '}
          <a class="chat-link" href={line.link} target="_blank" rel="noopener noreferrer">
            {line.linkLabel || line.link}
          </a>
        </>
      )}
    </p>
  );
}

function Chat({ s, extra, content }: { s: Social; extra?: JSX.Element | null; content: ContentText }) {
  const tab = s.tab.value;
  const bit = 1 << CHAT_TABS.indexOf(tab);
  const unread = s.unread.value;
  // Touch mode folds the chat to a button (the last lines show on a plate above it, `ChatPreview`); open, it is a
  // sheet on the left with the title row of the other sheets (client.md §9.5).
  const touch = touchMode.value;
  const open = !touch || chatOpen.value;
  const sheet = touch && open;
  const lines = s.chat.value.filter((l) => (l.tabs & bit) !== 0).slice(-LINES_SHEET);
  const to = s.whisperTo.value;
  const input = useRef<HTMLInputElement>(null);
  // The send path (chat-send.ts): the field's own value is read at the press, one guard keeps a press that comes by two
  // paths (keydown, `beforeinput`, `submit`) from sending twice.
  const composing = useRef(false);
  const busy = useRef(false);
  const sentAt = useRef(-Infinity);
  const sentText = useRef('');
  const sinceSend = (): number => performance.now() - sentAt.current;
  const sendNow = (): void => {
    busy.current = true;
    sentAt.current = performance.now();
    const go = (): void => {
      const el = input.current;
      if (!el || (el.value.trim() === '' && !s.shareArmed.peek())) {
        busy.current = false;
        return;
      }
      // The field's real value: the draft signal can be a beat behind it (suggestions, autocorrect, marked text).
      s.draft.value = el.value;
      sentText.current = el.value;
      atEnd.current = true;
      void s.say().finally(() => {
        busy.current = false;
        // Sent: the field clears and keeps the focus (the keyboard stays up).
        if (s.draft.peek() === '' && el.isConnected) el.value = '';
        if (touch && el.isConnected) el.focus();
      });
    };
    // On a phone the keyboard may commit its marked text right after the Return's key event: read the field one task later.
    if (touch) window.setTimeout(go, 0);
    else go();
  };
  /** The keyboard handing back the line just sent (a late `compositionend` or `input`): it is dropped. */
  const dropEcho = (el: HTMLInputElement): boolean => {
    if (!isSentEcho(el.value, sentText.current, sinceSend())) return false;
    el.value = '';
    s.draft.value = '';
    return true;
  };
  // The log scrolls whenever it shows (the desktop's box, the phone's sheet): it opens on the newest line and follows
  // new ones unless the player scrolled up.
  const log = useRef<HTMLDivElement>(null);
  const atEnd = useRef(true);
  const last = lines.at(-1)?.id ?? 0;
  useLayoutEffect(() => {
    atEnd.current = true;
  }, [open, tab]);
  useLayoutEffect(() => {
    const el = log.current;
    if (open && el && atEnd.current) el.scrollTop = el.scrollHeight;
  }, [open, tab, last]);
  // A smaller log (the screen turned or resized, the keyboard up) keeps its newest line in view.
  useEffect(() => {
    const el = log.current;
    if (!open || !el) return;
    const keep = new ResizeObserver(() => {
      if (atEnd.current) el.scrollTop = el.scrollHeight;
    });
    keep.observe(el);
    return () => keep.disconnect();
  }, [open]);
  useEffect(() => {
    const onKey = (e: KeyboardEvent): void => {
      if (e.code !== 'Enter' || e.repeat || e.target !== document.body) return;
      e.preventDefault();
      input.current?.focus();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);
  const toggle = touch && (
    <Btn
      class="btn small chat-toggle"
      aria-expanded={open}
      aria-label={open ? t('touch.chat.close') : t('touch.chat.open')}
      data-testid="chat-toggle"
      onClick={() => {
        // With the keyboard up the ✕ first lowers it; the next tap closes the chat.
        if (open && document.activeElement === input.current) input.current?.blur();
        else chatOpen.value = !open;
      }}
    >
      {open ? '✕' : t('social.chat.title')}
    </Btn>
  );
  return (
    <section id="chat" class={touch ? (open ? 'open' : 'folded') : undefined} aria-label={t('social.chat.title')}>
      {sheet ? (
        <header class="chat-head">
          <h2>{t('social.chat.title')}</h2>
          {toggle}
        </header>
      ) : (
        toggle
      )}
      <div
        id="log"
        ref={log}
        role="log"
        aria-live="polite"
        onScroll={(e) => {
          const el = e.currentTarget;
          atEnd.current = el.scrollHeight - el.scrollTop - el.clientHeight < 24;
        }}
      >
        {lines.map((l) => (
          <Line s={s} line={l} key={l.id} tagged={tab === 'all'} content={content} />
        ))}
      </div>
      <div class="mmo-tabs" role="tablist">
        {CHAT_TABS.map((id, i) => (
          <Btn
            key={id}
            role="tab"
            aria-selected={tab === id}
            data-tab={id}
            class={`btn small ${tab === id ? 'on' : ''} ${(unread & (1 << i)) !== 0 ? 'unread' : ''}`}
            onClick={() => s.openTab(id)}
          >
            {t(TAB_NAMES[id])}
          </Btn>
        ))}
        {extra}
      </div>
      <form
        class="mmo-say"
        onSubmit={(e) => {
          e.preventDefault();
          // The Send button (or an implicit submit): the field keeps its focus, so the keyboard stays up.
          const v = input.current?.value ?? '';
          if (
            submitAction({
              value: v,
              shareArmed: s.shareArmed.peek(),
              busy: busy.current,
              sinceSendMs: sinceSend(),
            }) === 'send'
          )
            sendNow();
          if (touch) input.current?.focus();
        }}
      >
        {tab === 'all' && (
          // Where a line typed in 'all' goes: Gần by default, then the last one picked on this device.
          <select
            class="chat-send-on"
            data-testid="chat-send-on"
            aria-label={t('social.chat.sendOn')}
            value={s.sendTab.value}
            onChange={(e) => {
              s.pickSendTab(e.currentTarget.value as SendTab);
              // The pick is for the next line: the field takes the focus (a game key would change the pick).
              input.current?.focus();
            }}
          >
            {SEND_TABS.map((id) => (
              <option key={id} value={id}>
                {t(TAB_NAMES[id])}
              </option>
            ))}
          </select>
        )}
        {touch && tab !== 'all' && (
          // The compact row (keyboard up, landscape) has no tabs: the channel a line goes to shows beside the field.
          <span class="chat-to" aria-hidden="true">
            {t(TAB_NAMES[tab])}
          </span>
        )}
        <input
          ref={input}
          id="chat-input"
          maxLength={400}
          autocomplete="off"
          enterKeyHint="send"
          aria-label={t('social.chat.input')}
          placeholder={
            tab === 'whisper'
              ? to
                ? t('social.chat.to', { name: to.name })
                : t('social.chat.whisperHint')
              : t(touch ? 'touch.chat.placeholder' : 'social.chat.placeholder')
          }
          value={s.draft.value}
          onInput={(e) => {
            const el = e.currentTarget;
            if (dropEcho(el)) return;
            s.draft.value = el.value;
            s.typing(el.value.trim() !== '');
          }}
          onCompositionStart={() => {
            composing.current = true;
          }}
          onCompositionEnd={(e) => {
            composing.current = false;
            dropEcho(e.currentTarget);
          }}
          onBeforeInput={(e) => {
            // A line break that arrives as an edit, not a key: the same send.
            if (e.inputType !== 'insertLineBreak') return;
            e.preventDefault();
            const v = e.currentTarget.value;
            if (
              submitAction({
                value: v,
                shareArmed: s.shareArmed.peek(),
                busy: busy.current,
                sinceSendMs: sinceSend(),
              }) === 'send'
            )
              sendNow();
          }}
          onBlur={() => s.typing(false)}
          onKeyDown={(e) => {
            e.stopPropagation();
            const el = e.currentTarget;
            if (e.key === 'Escape') {
              e.preventDefault();
              el.blur();
              return;
            }
            const act = enterAction(
              { key: e.key, keyCode: e.keyCode, isComposing: e.isComposing, repeat: e.repeat },
              {
                touch,
                composing: composing.current,
                value: el.value,
                shareArmed: s.shareArmed.peek(),
                busy: busy.current,
                sinceSendMs: sinceSend(),
              },
            );
            if (act === 'pass') return;
            e.preventDefault();
            if (act === 'close') el.blur();
            else if (act === 'send') sendNow();
          }}
        />
        <button
          type="button"
          class={`btn small chat-share-pin ${s.shareArmed.value ? 'on' : ''}`}
          data-testid="chat-share-pin"
          aria-pressed={s.shareArmed.value}
          aria-label={t('social.share.pin')}
          title={s.shareArmed.value ? t('social.share.armed') : t('social.share.pin')}
          onPointerDown={(e) => e.preventDefault()}
          onMouseDown={(e) => e.preventDefault()}
          onClick={() => {
            s.armShare();
            input.current?.focus();
          }}
        >
          📍
        </button>
        {touch && (
          // A phone's player may miss the keyboard's return key: a Send button beside the field, sending as Enter does.
          // Pressing it does not take the focus from the field (the keyboard would close).
          <button
            type="submit"
            class={`btn small chat-send ${!s.draft.value.trim() && !s.shareArmed.value ? 'idle' : ''}`}
            data-testid="chat-send"
            onPointerDown={(e) => e.preventDefault()}
            onMouseDown={(e) => e.preventDefault()}
          >
            {t('social.chat.send')}
          </button>
        )}
        {touch && (
          // Keyboard up in landscape the title row is folded: this lowers the keyboard (the head's ✕ does the same).
          <button
            type="button"
            class="btn small chat-kb-close"
            data-testid="chat-kb-close"
            aria-label={t('touch.chat.hideKeyboard')}
            onPointerDown={(e) => e.preventDefault()}
            onMouseDown={(e) => e.preventDefault()}
            onClick={() => input.current?.blur()}
          >
            ▾
          </button>
        )}
      </form>
    </section>
  );
}

/** `online`: the online list's button, beside the chat tabs (issue 115). */
export function SocialLeft({ s, online, content }: { s: Social; online?: JSX.Element | null; content: ContentText }) {
  return (
    <>
      <Chat s={s} extra={online} content={content} />
      <ChatPreview s={s} />
    </>
  );
}

// ---- Centre column: the picked player, the running duel, invite notices -----------------------------

/** The picked player's buttons. `done` runs after a button that leaves the menu (the phone sheet closes on it). */
function PlayerActions({ s, p, done }: { s: Social; p: PlayerPick; done(): void }) {
  const muted = s.muted.value.includes(p.name.toLowerCase());
  const busy = s.busy.value;
  // On touch the chat is folded away: the whisper unfolds it once its tab is open.
  const whisper = async () => {
    if ((await s.whisper(p.name)) && touchMode.peek()) chatOpen.value = true;
  };
  const then = (run: () => unknown) => () => {
    void run();
    done();
  };
  return (
    <div class="mmo-actions">
      <Btn class="btn small" data-act="trade" onClick={then(() => s.trade.request(p.slot, p.name))}>
        {t('social.player.trade')}
      </Btn>
      <Btn class="btn small" data-act="duel" onClick={then(() => (s.confirm.value = { kind: 'duel', pick: p }))}>
        {t('social.player.duel')}
      </Btn>
      <Btn
        class="btn small"
        data-act="vendetta"
        onClick={then(() => (s.confirm.value = { kind: 'vendetta', pick: p }))}
      >
        {t('pk.vendetta')}
      </Btn>
      <Btn class="btn small" data-act="party" disabled={busy} onClick={then(() => s.inviteToParty(p.name))}>
        {t('social.player.inviteParty')}
      </Btn>
      {s.overview.value?.guild && (
        <Btn class="btn small" data-act="guild" disabled={busy} onClick={then(() => s.inviteToGuild(p.name))}>
          {t('social.player.inviteGuild')}
        </Btn>
      )}
      <Btn class="btn small" data-act="whisper" onClick={then(whisper)}>
        {t('social.player.whisper')}
      </Btn>
      {!isFriend(s, p.name) && (
        <Btn class="btn small" data-act="friend" disabled={busy} onClick={then(() => s.addFriend(p.name))}>
          {t('social.player.addFriend')}
        </Btn>
      )}
      {FOLLOW && (
        <Btn class="btn small" data-act="follow" onClick={() => s.onFollow?.(p)}>
          {t('follow.menu')}
        </Btn>
      )}
      <Btn class="btn small" data-act="mute" onClick={() => s.toggleMute(p.name)}>
        {t(muted ? 'social.player.unmute' : 'social.player.mute')}
      </Btn>
    </div>
  );
}

/** The player menu on a mouse: a card in the HUD's centre column, kept open while its buttons are used. */
function PlayerCard({ s }: { s: Social }) {
  const p = s.pick.value;
  if (!p || touchMode.value) return null;
  return (
    <section id="player-card" class="plate" aria-label={t('social.player.title', { name: p.name })}>
      <div class="who">
        <span>{p.name}</span>
        <span class="dim">{t('hud.level', { level: p.level })}</span>
        <Btn class="btn small" aria-label={t('social.close')} onClick={() => (s.pick.value = null)}>
          ✕
        </Btn>
      </div>
      <PlayerActions s={s} p={p} done={() => undefined} />
    </section>
  );
}

/** The player menu on touch (client.md §9.5): a full sheet like the other phone sheets, the HUD hidden under it, so
 *  no row is cut and nothing sits over the skill buttons. A button that acts closes it (its confirm, the chat or the
 *  walk takes over); the target stays. */
function PlayerSheet({ s }: { s: Social }) {
  const p = s.pick.value;
  if (!p || !touchMode.value) return null;
  const close = () => (s.pick.value = null);
  return (
    <section
      id="player-card"
      class="plate mmo-panel mmo-player-sheet"
      role="dialog"
      aria-label={t('social.player.title', { name: p.name })}
    >
      <header>
        <h2>
          {p.name} <span class="dim">{t('hud.level', { level: p.level })}</span>
        </h2>
        <Btn class="btn small" aria-label={t('social.close')} onClick={close}>
          ✕
        </Btn>
      </header>
      <div class="body">
        <PlayerActions s={s} p={p} done={close} />
      </div>
    </section>
  );
}

/** True when `name` is on the friends list or already asked (either way). */
export function isFriend(s: Social, name: string): boolean {
  const key = name.toLowerCase();
  const same = (n: { name: string }): boolean => n.name.toLowerCase() === key;
  const o = s.overview.value;
  return (
    (s.friends.value?.friends.some(same) ?? false) ||
    (o?.friendRequestsSent?.some(same) ?? false) ||
    (o?.friendRequests?.some(same) ?? false)
  );
}

/** Shown once per browser, the first time a player is targeted. */
function MenuHint({ s }: { s: Social }) {
  const hint = s.hint.value;
  if (!hint || s.pick.value) return null;
  return (
    <section id="menu-hint" class="plate small" role="status">
      {t(hint === 'touch' ? 'social.hint.menuTouch' : 'social.hint.menuMouse')}
    </section>
  );
}

function DuelStatus({ s }: { s: Social }) {
  const phase = s.pk.duelPhase.value;
  if (phase === 0) return null;
  const name = s.pk.duelName.value;
  const seconds = s.pk.duelS.value;
  let line: string;
  if (phase === 1) line = t('social.duel.waiting', { name, seconds });
  else if (phase === 2) line = t('social.duel.starting', { name, seconds });
  else line = t('social.duel.fighting', { name });
  return (
    <section id="duel-status" class="plate small" role="status">
      {line}
    </section>
  );
}

function Invites({ s }: { s: Social }) {
  const dismissed = s.dismissed.value;
  const invites = s.overview.value?.invites.filter((i) => !dismissed.includes(i.id)) ?? [];
  const first = invites[0];
  // The Social panel lists the invites itself: one copy on screen.
  if (!first || s.panel.value === 'social') return null;
  return <InviteNotice s={s} invite={first} />;
}

/** The first friend request not put aside, unless the Friends panel lists it already (or a party invite asks). */
function FriendRequests({ s }: { s: Social }) {
  const dismissed = s.friendDismissed.value;
  const first = s.overview.value?.friendRequests?.find((r) => !dismissed.includes(r.id));
  const invites = s.overview.value?.invites.filter((i) => !s.dismissed.value.includes(i.id)).length ?? 0;
  if (!first || invites > 0 || s.panel.value === 'friends') return null;
  return <FriendRequestNotice s={s} req={first} />;
}

function FriendRequestNotice({ s, req }: { s: Social; req: FriendRequest }) {
  return (
    <section class="plate mmo-invite" role="alert" data-testid="friend-request">
      <p>{t('social.friends.requestFrom', { name: req.name })}</p>
      <div class="mmo-actions">
        <Btn
          class="btn small primary"
          data-act="friend-accept"
          disabled={s.busy.value}
          onClick={() => void s.answerFriend(req, 'accept')}
        >
          {t('social.friends.accept')}
        </Btn>
        <Btn class="btn small" data-act="friend-decline" onClick={() => void s.answerFriend(req, 'decline')}>
          {t('social.invite.decline')}
        </Btn>
        <Btn class="btn small" onClick={() => s.dismissFriendRequest(req)}>
          {t('social.invite.dismiss')}
        </Btn>
      </div>
    </section>
  );
}

function InviteNotice({ s, invite }: { s: Social; invite: SocialInvite }) {
  const line =
    invite.kind === 'party'
      ? t('social.invite.party', { name: invite.fromName })
      : t('social.invite.guild', { name: invite.fromName, guild: invite.guildName ?? '' });
  return (
    <section class="plate mmo-invite" role="alert">
      <p>{line}</p>
      <div class="mmo-actions">
        <Btn class="btn small primary" data-act="accept" disabled={s.busy.value} onClick={() => void s.accept(invite)}>
          {t('social.invite.join')}
        </Btn>
        <Btn class="btn small" data-act="decline" onClick={() => void s.decline(invite)}>
          {t('social.invite.decline')}
        </Btn>
        <Btn class="btn small" onClick={() => s.dismiss(invite)}>
          {t('social.invite.dismiss')}
        </Btn>
      </div>
    </section>
  );
}

export function SocialCentre({ s }: { s: Social }) {
  return (
    <>
      <PlayerCard s={s} />
      <MenuHint s={s} />
      <DuelStatus s={s} />
      <Invites s={s} />
      <FriendRequests s={s} />
    </>
  );
}

// ---- Right column: PK mode button, social, house and mail ------------------------------------------

function pkTimer(s: Social): string {
  const pk = s.pk;
  if (pk.pending.value >= 0 && pk.channelS.value > 0) {
    return t('social.pk.channel', { mode: modeName(pk.pending.value), seconds: pk.channelS.value });
  }
  if (pk.cooldownS.value > 0) return t('social.pk.cooldown', { seconds: pk.cooldownS.value });
  if (pk.quietS.value > 0) return t('social.pk.quiet', { seconds: pk.quietS.value });
  return '';
}

export function SocialRight({ s }: { s: Social }) {
  const o = s.overview.value;
  const dismissed = s.dismissed.value;
  const invites = o?.invites.filter((i) => !dismissed.includes(i.id)).length ?? 0;
  const mail = o?.mail ?? 0;
  const mode = s.pk.mode.value;
  const timer = pkTimer(s);
  const asks = o?.friendRequests?.length ?? 0;
  const toggle = (panel: 'social' | 'pk'): void => {
    s.panel.value = s.panel.value === panel ? '' : panel;
  };
  return (
    <section id="social-bar" aria-label={t('social.title')}>
      <Btn
        class={`btn ${mode === 0 ? '' : 'danger'}`}
        id="pk-button"
        aria-expanded={s.panel.value === 'pk'}
        onClick={() => toggle('pk')}
      >
        {t('social.pk.button', { mode: modeName(mode) })}
      </Btn>
      {timer && (
        <p id="pk-timer" class="plate small" role="status">
          {timer}
        </p>
      )}
      <div class="mmo-actions">
        <Btn class="btn small" id="social-button" onClick={() => toggle('social')}>
          {t('social.title')}
          {invites > 0 && <b class="mmo-badge">{invites}</b>}
        </Btn>
        <Btn
          class="btn small"
          id="friends-button"
          aria-expanded={s.panel.value === 'friends'}
          onClick={() => (s.panel.value === 'friends' ? (s.panel.value = '') : s.openFriends())}
        >
          {t('social.friends.title')}
          {asks > 0 && <b class="mmo-badge">{asks}</b>}
        </Btn>
        <Btn class="btn small" id="house-button" onClick={() => void s.openHouse()}>
          {t('social.house.title')}
        </Btn>
        <span class="plate small mmo-mail" id="mail-count" title={t('social.mail.title', { count: mail })}>
          ✉<span class="sr">{t('social.mail.title', { count: mail })}</span>
          {mail > 0 && <b class="mmo-badge">{mail}</b>}
        </span>
      </div>
    </section>
  );
}

/** Touch mode (client.md §9.5): the right column's text buttons as rows of the menu sheet, so a phone's HUD keeps the
 *  space by the skills free. Each row closes the menu and opens its sheet. */
export function TouchMenuRows({ s, ladders, close }: { s: Social; ladders?: () => void; close(): void }) {
  const o = s.overview.value;
  const dismissed = s.dismissed.value;
  const invites = o?.invites.filter((i) => !dismissed.includes(i.id)).length ?? 0;
  const mail = o?.mail ?? 0;
  const asks = o?.friendRequests?.length ?? 0;
  const mode = s.pk.mode.value;
  const open = (panel: 'social' | 'pk'): void => {
    close();
    s.panel.value = panel;
  };
  return (
    <div class="mmo-touch-menu" data-testid="touch-menu-rows">
      <Btn class="btn" id="touch-social-button" onClick={() => open('social')}>
        {t('social.title')}
        {invites > 0 && <b class="mmo-badge">{invites}</b>}
      </Btn>
      <Btn
        class="btn"
        id="touch-friends-button"
        onClick={() => {
          close();
          s.openFriends();
        }}
      >
        {t('social.friends.title')}
        {asks > 0 && <b class="mmo-badge">{asks}</b>}
      </Btn>
      <Btn
        class="btn"
        id="touch-house-button"
        onClick={() => {
          close();
          void s.openHouse();
        }}
      >
        {t('social.house.title')}
      </Btn>
      <Btn class={`btn ${mode === 0 ? '' : 'danger'}`} id="touch-pk-button" onClick={() => open('pk')}>
        {t('social.pk.button', { mode: modeName(mode) })}
      </Btn>
      {ladders && (
        <Btn
          class="btn"
          id="touch-ladder-button"
          onClick={() => {
            close();
            ladders();
          }}
        >
          {t('endgame.ladder.title')}
        </Btn>
      )}
      <p class="mmo-touch-mail">
        ✉ {t('social.mail.title', { count: mail })}
        {mail > 0 && <b class="mmo-badge">{mail}</b>}
      </p>
    </div>
  );
}

// ---- Panels and dialogs ---------------------------------------------------------------------------

/** `cls`: more classes on the plate (`online` sizes the online list to its one-line rows). */
export function Panel({
  s,
  title,
  cls,
  children,
}: {
  s: Social;
  title: string;
  cls?: string;
  children: JSX.Element | JSX.Element[];
}) {
  return (
    <section class={cls ? `plate mmo-panel ${cls}` : 'plate mmo-panel'} role="dialog" aria-label={title}>
      <header>
        <h2>{title}</h2>
        <Btn class="btn small" aria-label={t('social.close')} onClick={() => (s.panel.value = '')}>
          ✕
        </Btn>
      </header>
      <div class="body">{children}</div>
    </section>
  );
}

function PkPanel({ s }: { s: Social }) {
  const mode = s.pk.mode.value;
  const pending = s.pk.pending.value;
  const points = s.pk.points.value;
  const timer = pkTimer(s);
  return (
    <Panel s={s} title={t('social.pk.title')}>
      <div class="mmo-modes">
        {PK_MODES.map((key, i) => (
          <Btn
            key={key}
            class={`btn ${i === mode ? 'on' : ''}`}
            data-mode={i}
            aria-pressed={i === mode}
            onClick={() => s.setPkMode(i)}
          >
            {t(key)}
            {i === pending ? ' …' : ''}
          </Btn>
        ))}
      </div>
      <p class="dim small">{timer || t('social.pk.hint')}</p>
      <p class="small">{t('social.pk.points', { points })}</p>
    </Panel>
  );
}

function NameForm({
  label,
  button,
  busy,
  run,
}: {
  label: string;
  button: string;
  busy: boolean;
  run(v: string): void;
}) {
  const [value, setValue] = useState('');
  return (
    <form
      class="mmo-form"
      onSubmit={(e) => {
        e.preventDefault();
        if (value.trim()) run(value.trim());
        setValue('');
      }}
    >
      <input
        value={value}
        placeholder={label}
        aria-label={label}
        maxLength={24}
        onInput={(e) => setValue(e.currentTarget.value)}
      />
      <button type="submit" class="btn small" disabled={busy}>
        {button}
      </button>
    </form>
  );
}

function GuildForm({ s }: { s: Social }) {
  const [name, setName] = useState('');
  const [tag, setTag] = useState('');
  return (
    <form
      class="mmo-form"
      onSubmit={(e) => {
        e.preventDefault();
        if (name.trim() && tag.trim()) void s.createGuild(name.trim(), tag.trim());
      }}
    >
      <input
        value={name}
        placeholder={t('social.guild.name')}
        aria-label={t('social.guild.name')}
        maxLength={24}
        onInput={(e) => setName(e.currentTarget.value)}
      />
      <input
        class="tag"
        value={tag}
        placeholder={t('social.guild.tag')}
        aria-label={t('social.guild.tag')}
        maxLength={4}
        onInput={(e) => setTag(e.currentTarget.value)}
      />
      <button type="submit" class="btn small" disabled={s.busy.value}>
        {t('social.guild.create')}
      </button>
    </form>
  );
}

function SocialPanel({ s, online }: { s: Social; online?: JSX.Element | null }) {
  const o = s.overview.value;
  const party = o?.party;
  const guild = o?.guild;
  const busy = s.busy.value;
  const leads = party?.leader === s.characterId;
  const dismissed = s.dismissed.value;
  return (
    <Panel s={s} title={t('social.title')}>
      {online ? <div class="mmo-actions">{online}</div> : <></>}
      <>
        {o?.invites
          .filter((i) => !dismissed.includes(i.id))
          .map((i) => (
            <InviteNotice s={s} invite={i} key={i.id} />
          ))}
      </>
      <h3>{t('social.party.title')}</h3>
      <div class="mmo-list">
        {party ? (
          party.members.map((m) => (
            <div class="row" key={m.characterId} data-name={m.name}>
              <span class={m.online ? '' : 'dim'}>
                {party.leader === m.characterId ? '★ ' : ''}
                {m.name} · {t('hud.level', { level: m.level })}
              </span>
              {m.characterId !== s.characterId && (
                <span class="mmo-actions">
                  {leads && (
                    <Btn class="btn small" data-act="kick" disabled={busy} onClick={() => void s.kick(m.characterId)}>
                      {t('social.party.kick')}
                    </Btn>
                  )}
                  <DetailsButton s={s} name={m.name} open={() => s.openPerson(memberPerson(m))} />
                </span>
              )}
            </div>
          ))
        ) : (
          <p class="dim small">{t('social.party.none')}</p>
        )}
        <NameForm
          label={t('social.player.name')}
          button={t('social.player.inviteParty')}
          busy={busy}
          run={(name) => void s.inviteToParty(name)}
        />
        {party && (
          <Btn class="btn small" disabled={busy} onClick={() => void s.leaveParty()}>
            {t('social.party.leave')}
          </Btn>
        )}
      </div>
      <h3>{t('social.guild.title')}</h3>
      <div class="mmo-list">
        {guild ? (
          <>
            <p>
              [{guild.tag}] {guild.name} · {t('social.guild.members', { count: guild.memberCount })}
            </p>
            <NameForm
              label={t('social.player.name')}
              button={t('social.player.inviteGuild')}
              busy={busy}
              run={(name) => void s.inviteToGuild(name)}
            />
            <Btn class="btn small" disabled={busy} onClick={() => void s.leaveGuild()}>
              {t('social.guild.leave')}
            </Btn>
          </>
        ) : (
          <>
            <p class="dim small">{t('social.guild.none')}</p>
            <GuildForm s={s} />
          </>
        )}
      </div>
      <h3>{t('social.mute.title')}</h3>
      <div class="mmo-list">
        {s.muted.value.length === 0 ? (
          <p class="dim small">{t('social.mute.none')}</p>
        ) : (
          s.muted.value.map((name) => (
            <div class="row" key={name}>
              <span>{name}</span>
              <Btn class="btn small" onClick={() => s.toggleMute(name)}>
                {t('social.player.unmute')}
              </Btn>
            </div>
          ))
        )}
        <NameForm
          label={t('social.player.name')}
          button={t('social.player.mute')}
          busy={false}
          run={(name) => {
            if (!s.isMuted(name)) s.toggleMute(name);
          }}
        />
      </div>
    </Panel>
  );
}

function FriendRow({ s, f, content }: { s: Social; f: Friend; content: ContentText }) {
  const zone = zoneLabel(content, f.zoneKey, f.zoneKey);
  const cls = content[`class.${f.class}.name`] ?? f.class;
  const busy = s.busy.value;
  const inParty = s.inParty(f.name);
  return (
    <div class={`row mmo-friend ${f.online ? 'on' : 'off'}`} data-name={f.name} data-online={f.online ? '1' : '0'}>
      <span class="who">
        <span>
          <i class="mmo-dot" aria-hidden="true" />
          {f.name}
          <span class="sr"> · {t(f.online ? 'social.friends.online' : 'social.friends.offline')}</span>
        </span>
        <span class="dim small">
          {t('hud.level', { level: f.level })} · {cls}
          {f.online ? ` · ${zone}` : ` · ${t('social.friends.offline')}`}
        </span>
      </span>
      <span class="mmo-actions">
        <Btn class="btn small" data-act="whisper" onClick={() => void s.whisper(f.name)}>
          {t('social.player.whisper')}
        </Btn>
        <Btn
          class="btn small"
          data-act="party"
          disabled={busy || !f.online || inParty}
          onClick={() => void s.inviteToParty(f.name)}
        >
          {t('social.player.inviteParty')}
        </Btn>
        <DetailsButton s={s} name={f.name} open={() => s.openPerson(friendPerson(f))} />
      </span>
    </div>
  );
}

/** A friend as the Details card's opener sees them. */
function friendPerson(f: Friend): Person {
  return {
    characterId: f.characterId,
    name: f.name,
    level: f.level,
    class: f.class,
    zoneKey: f.zoneKey,
    online: f.online,
  };
}

/** "Details" on a row (friends, the party tab, the online list): opens the person card (client.md §11.2). */
export function DetailsButton({ s, name, open }: { s: Social; name: string; open(): void }) {
  return (
    <Btn
      class="btn small mmo-details"
      data-act="details"
      title={t('person.detailsOf', { name })}
      aria-expanded={s.person.value?.name === name}
      onClick={open}
    >
      {t('person.details')}
    </Btn>
  );
}

/** Remove asks once more on the same button, so a stray tap does not end a friendship. */
export function RemoveFriend({ s, f }: { s: Social; f: Friend }) {
  const [sure, setSure] = useState(false);
  useEffect(() => {
    if (!sure) return;
    const id = window.setTimeout(() => setSure(false), 4000);
    return () => window.clearTimeout(id);
  }, [sure]);
  return (
    <Btn
      class={`btn small ${sure ? 'danger' : ''}`}
      data-act={sure ? 'remove-sure' : 'remove'}
      disabled={s.busy.value}
      onClick={() => {
        if (!sure) setSure(true);
        else void s.removeFriend(f);
      }}
    >
      {t(sure ? 'social.friends.removeSure' : 'social.friends.remove')}
    </Btn>
  );
}

function RequestRow({ s, r, incoming }: { s: Social; r: FriendRequest; incoming: boolean }) {
  const busy = s.busy.value;
  return (
    <div class="row mmo-friend-request" data-name={r.name}>
      <span class="who">
        <span>{r.name}</span>
        <span class="dim small">{t('hud.level', { level: r.level })}</span>
      </span>
      <span class="mmo-actions">
        {incoming ? (
          <>
            <Btn
              class="btn small primary"
              data-act="friend-accept"
              disabled={busy}
              onClick={() => void s.answerFriend(r, 'accept')}
            >
              {t('social.friends.accept')}
            </Btn>
            <Btn
              class="btn small"
              data-act="friend-decline"
              disabled={busy}
              onClick={() => void s.answerFriend(r, 'decline')}
            >
              {t('social.invite.decline')}
            </Btn>
          </>
        ) : (
          <Btn
            class="btn small"
            data-act="friend-cancel"
            disabled={busy}
            onClick={() => void s.answerFriend(r, 'cancel')}
          >
            {t('social.cancel')}
          </Btn>
        )}
      </span>
    </div>
  );
}

function FriendsPanel({ s, content }: { s: Social; content: ContentText }) {
  const list = s.friends.value;
  const friends = list?.friends ?? [];
  const online = friends.filter((f) => f.online).length;
  return (
    <Panel s={s} title={t('social.friends.title')}>
      <NameForm
        label={t('social.player.name')}
        button={t('social.friends.add')}
        busy={s.busy.value}
        run={(name) => void s.addFriend(name)}
      />
      {!list ? (
        <p class="dim small">{t('social.loading')}</p>
      ) : (
        <>
          {list.incoming.length > 0 && (
            <>
              <h3>{t('social.friends.incoming')}</h3>
              <div class="mmo-list" data-testid="friend-incoming">
                {list.incoming.map((r) => (
                  <RequestRow s={s} r={r} incoming key={r.id} />
                ))}
              </div>
            </>
          )}
          <h3>{t('social.friends.count', { online, count: friends.length })}</h3>
          <div class="mmo-list mmo-friends" data-testid="friend-list">
            {friends.length === 0 ? (
              <p class="dim small">{t('social.friends.none')}</p>
            ) : (
              friends.map((f) => <FriendRow s={s} f={f} content={content} key={f.characterId} />)
            )}
          </div>
          {list.outgoing.length > 0 && (
            <>
              <h3>{t('social.friends.outgoing')}</h3>
              <div class="mmo-list" data-testid="friend-outgoing">
                {list.outgoing.map((r) => (
                  <RequestRow s={s} r={r} incoming={false} key={r.id} />
                ))}
              </div>
            </>
          )}
        </>
      )}
    </Panel>
  );
}

function HousePanel({ s, content }: { s: Social; content: ContentText }) {
  const view = s.house.value;
  const houseName = (key: string): string => content[`house.${key}.name`] ?? key;
  const mine = view?.mine;
  return (
    <Panel s={s} title={t('social.house.title')}>
      {!view ? (
        <p class="dim">{t('social.loading')}</p>
      ) : (
        <>
          <p>
            {mine
              ? t('social.house.mine', { house: houseName(mine.house), reputation: mine.reputation })
              : t('social.house.none')}
          </p>
          <p class="dim">{t('social.house.applies')}</p>
          <div class="mmo-list">
            {HOUSES.map((key) => {
              const standing = view.cup.find((c) => c.house === key);
              return (
                <div class="offer" key={key}>
                  <strong>{houseName(key)}</strong>
                  <small>{content[`house.${key}.motto`] ?? ''}</small>
                  <small>
                    {t('social.house.standing', {
                      points: standing?.points ?? 0,
                      members: standing?.members ?? 0,
                    })}
                  </small>
                  {mine?.house !== key && (!mine || mine.canChangeThisSeason) && (
                    <Btn class="btn small" disabled={s.busy.value} onClick={() => void s.joinHouse(key)}>
                      {t(mine ? 'social.house.change' : 'social.house.join')}
                    </Btn>
                  )}
                </div>
              );
            })}
          </div>
        </>
      )}
    </Panel>
  );
}

function Dialog({ title, body, yes, no, onYes, onNo }: DialogProps) {
  return (
    <div class="mmo-dialog" role="alertdialog" aria-label={title}>
      <div class="plate mmo-death-card">
        <h2>{title}</h2>
        <p>{body}</p>
        <div class="mmo-actions">
          <Btn class="btn primary" data-act="yes" onClick={onYes}>
            {yes}
          </Btn>
          <Btn class="btn" data-act="no" onClick={onNo}>
            {no}
          </Btn>
        </div>
      </div>
    </div>
  );
}

interface DialogProps {
  title: string;
  body: string;
  yes: string;
  no: string;
  onYes(): void;
  onNo(): void;
}

function Dialogs({ s }: { s: Social }) {
  const offer = s.duelOffer.value;
  if (offer) {
    return (
      <Dialog
        title={t('social.duel.title')}
        body={t('social.duel.offer', { name: offer.name, seconds: s.duelOfferS.value })}
        yes={t('social.duel.accept')}
        no={t('social.duel.decline')}
        onYes={() => s.answerDuel(true)}
        onNo={() => s.answerDuel(false)}
      />
    );
  }
  const confirm = s.confirm.value;
  if (!confirm) return null;
  const duel = confirm.kind === 'duel';
  const name = confirm.pick.name;
  return (
    <Dialog
      title={t(duel ? 'social.duel.title' : 'pk.vendetta')}
      body={
        duel
          ? t('social.duel.ask', { name })
          : t('social.vendetta.ask', { name, gold: VENDETTA_GOLD, minutes: VENDETTA_MINUTES })
      }
      yes={t(duel ? 'social.duel.send' : 'social.vendetta.declare')}
      no={t('social.cancel')}
      onYes={() => s.confirmed()}
      onNo={() => (s.confirm.value = null)}
    />
  );
}

/** The panels and dialogs over the HUD, while a zone is on screen. */
export function SocialOverlays({
  s,
  content,
  online,
}: {
  s: Social;
  content: ContentText;
  online?: JSX.Element | null;
}) {
  if (hud.screen.value !== 'game') return null;
  const panel = s.panel.value;
  return (
    <>
      {panel === 'pk' && <PkPanel s={s} />}
      {panel === 'social' && <SocialPanel s={s} online={online} />}
      {panel === 'house' && <HousePanel s={s} content={content} />}
      <PlayerSheet s={s} />
      <MemberSheet s={s} />
      {panel === 'friends' && <FriendsPanel s={s} content={content} />}
      <Dialogs s={s} />
    </>
  );
}
