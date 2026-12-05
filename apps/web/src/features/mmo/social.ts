// The social and PK state of one character (mmo.md §11, §15; P30): chat, mutes, party, guild, invites, houses, the
// PK switch, duels and vendettas, as signals for `social-ui.tsx`. It lives across zone transfers; the zone session
// binds itself with `bind`. Party, guild, invites and mail are polled from the REST API.
//
// `frame` and the party pair (`seeMember`, `endFrame`) run every frame and do not allocate: countdowns are whole
// seconds, so a signal changes (and the HUD redraws) at most once a second.
import { FACEBOOK_GROUP_NAME, FACEBOOK_GROUP_URL } from '../../shared/community';
import { CommunityNotices } from './community-notices';
import { batch, signal, type Signal } from '@preact/signals';
import { ZONE_OWNER, type ZoneAction, type ZoneChatLine } from '@repo/engine';

import type { ContentText } from '../../shared/i18n/content-load';
import { t, type MessageKey } from '../../shared/i18n';
import { showToast } from '../world/hud-store';
import { canShareIn, cellOf, SHARE_EVERY_MS, shareCommand, splitShare, type SharedLoc } from './chat-share';
import { NEWS_TAG, parseNews, type NewsItemRarity } from './news';
import { duelLine, killLine, modeLine, pvpRefusedLine } from './pk';
import {
  SocialApi,
  socialErrorLine,
  type CharacterHouse,
  type ChatHistoryLine,
  type Friend,
  type FriendList,
  type FriendRequest,
  type HouseStanding,
  type SocialInvite,
  type SocialMember,
  type SocialOverview,
} from './social-api';
import { Trade } from './trade';

/** Set once the player has been shown how to open a player's menu (per browser). */
const HINT_KEY = 'mmo.hint.player-menu';
/** How long that hint stays up. */
const HINT_MS = 7000;

/** `ChatChannel` numbers (rb_sim_netcode::chat). */
export const CHANNEL = {
  say: 0,
  yell: 1,
  zone: 2,
  party: 3,
  raid: 4,
  guild: 5,
  whisper: 7,
  system: 8,
  world: 9,
  offline: 10,
} as const;

/** 'all' (the default) shows every channel in time order; the others are filters. */
export type ChatTab = 'all' | 'say' | 'party' | 'guild' | 'whisper' | 'world';
export const CHAT_TABS: readonly ChatTab[] = ['all', 'say', 'party', 'guild', 'whisper', 'world'];
/** The channels the 'all' tab's picker sends on (a whisper goes by `/w` or a speaker's name). */
export type SendTab = 'say' | 'party' | 'guild' | 'world';
export const SEND_TABS: readonly SendTab[] = ['say', 'party', 'guild', 'world'];
/** The picker's last choice, per device. */
const SEND_KEY = 'mmo.chat.send';

/** The channel a line typed in each tab goes to. Players cannot post on the world channel: that tab speaks to the
 *  zone and also shows the server's world lines. */
const SEND_ON: Record<Exclude<ChatTab, 'all'>, number> = {
  say: CHANNEL.say,
  party: CHANNEL.party,
  guild: CHANNEL.guild,
  whisper: CHANNEL.whisper,
  world: CHANNEL.zone,
};

/** Bit i: `CHAT_TABS[i]` shows the line. */
/** The bits (`1 << CHAT_TABS.indexOf(tab)`) of the tabs a channel's lines show in: always 'all' (bit 0). */
function tabMask(channel: number): number {
  switch (channel) {
    case CHANNEL.say:
    case CHANNEL.yell:
      return 0b11;
    case CHANNEL.party:
    case CHANNEL.raid:
      return 0b101;
    case CHANNEL.guild:
      return 0b1001;
    case CHANNEL.whisper:
    case CHANNEL.offline:
      return 0b10001;
    case CHANNEL.system:
      return 0b111111;
    default:
      return 0b100001;
  }
}
/** The 'all' tab's bit: it never shows an unread dot. */
const ALL_BIT = 1;

function loadSendTab(): SendTab {
  try {
    const v = localStorage.getItem(SEND_KEY);
    return SEND_TABS.find((x) => x === v) ?? 'say';
  } catch {
    return 'say'; // Storage off: Gần.
  }
}

export interface ChatEntry {
  id: number;
  channel: number;
  tabs: number;
  /** The speaker, or the target of a line we whispered; empty for a system line. */
  name: string;
  guildTag: string;
  text: string;
  /** A whisper of ours. */
  sent: boolean;
  /** When it was said, Unix milliseconds (the server's for a kept line, ours for a live one). */
  at: number;
  /** A notice about `name` (a login line): shown as `text` alone. */
  notice: boolean;
  /** A shared location (issue 305): the chip before `text` (the speaker's own words, maybe empty). */
  loc: SharedLoc | null;
  /** A client-made line about the community group: the link after `text`, labelled `linkLabel` (never from players). */
  link?: string;
  linkLabel?: string;
  /** From the game itself (the welcome whisper): `name` is not a player, so it is not a whisper target. */
  official?: boolean;
  /** Highlighted item name in a server news rare-find line (mmo.md §11.1). */
  item?: string;
  itemRarity?: NewsItemRarity;
}

export interface PartyRow {
  member: SocialMember;
  /** 0..1 of the member's health, two decimals; -1 while they are out of sight. */
  hp: Signal<number>;
  /** What this frame saw. */
  seen: number;
  /** The member's wire slot in this zone while in sight (as of the last published frame), else -1. */
  slot: number;
  /** The slot this frame saw. */
  seenSlot: number;
}

/** Party size (mmo.md §11.2). */
export const PARTY_MAX = 5;
/** The party frame's health bars are written every this many frames (about 10 Hz at 60 fps), not every frame. */
const PARTY_HP_EVERY = 6;
/** While in a party the overview is read this often, so the frame sees joins, leaves and zone changes. */
const PARTY_POLL_MS = 10_000;
/** A party flag in sight that the frame does not know (a join, a leave) reads the overview, at most this often; a
 *  disagreement the read did not settle waits twice as long each time, up to `PARTY_STALE_MAX_MS`. */
const PARTY_STALE_MS = 5_000;
const PARTY_STALE_MAX_MS = 60_000;

export interface PkView {
  mode: Signal<number>;
  /** The mode on its channel, or -1. */
  pending: Signal<number>;
  points: Signal<number>;
  /** Whole seconds left, 0 when not running. */
  channelS: Signal<number>;
  cooldownS: Signal<number>;
  quietS: Signal<number>;
  /** 0 none, 1 we invited, 2 countdown, 3 fighting. */
  duelPhase: Signal<number>;
  duelName: Signal<string>;
  duelS: Signal<number>;
}

/** Another player the user clicked. `slot` is the avatar's wire id in this zone. */
export interface PlayerPick {
  slot: number;
  name: string;
  level: number;
}

export type Confirm = { kind: 'duel' | 'vendetta'; pick: PlayerPick };

/** The person a "Details" card is open on (a friend, a party member, a hero in the online list), as the row that
 *  opened it knew them; the card reads the newer lists for the rest (`person-ui.tsx`). */
export interface Person {
  characterId: string;
  name: string;
  level: number;
  /** The class key, or '' when the row did not say. */
  class: string;
  /** The zone of their last save, or '' when unknown. */
  zoneKey: string;
  online: boolean;
}

export interface DuelOffer {
  slot: number;
  name: string;
}

export interface HouseView {
  mine: CharacterHouse | null;
  cup: HouseStanding[];
}

/** What a zone session gives the social state. */
export interface ZoneLink {
  send(action: ZoneAction): void;
  nameOf(slot: number): string;
  ownId(): number;
}

const LOG_LINES = 60;
/** A slow fallback: the host pushes a marker line when an invite arrives (`INVITE_TAG`). */
const POLL_MS = 30_000;
/** The tag of the marker chat frame the host sends when an invite reached the character. */
const INVITE_TAG = '\u0001invite';
/** The tag of a World line saying the speaker came online; its text is the level (`LOGIN_TAG`, rb_game_ticket). */
const LOGIN_TAG = '\u0001online';
/** The bus channel names of kept lines (`channel_name`, rb_game_app). */
const BUS_CHANNEL: Record<string, number> = {
  zone: CHANNEL.zone,
  party: CHANNEL.party,
  raid: CHANNEL.raid,
  guild: CHANNEL.guild,
  world: CHANNEL.world,
};
/** A kept line matching a line already shown within this long (clock skew) is the same line. */
const SAME_LINE_MS = 60_000;
const DUEL_OFFER_MS = 30_000;
/** How long a vendetta runs (`pvp::VENDETTA_MS`, mmo.md §15.10). */
const VENDETTA_MS = 30 * 60_000;
const CHAT_BYTES = 800;
/** Bytes a shared location's token takes from a line (`CHAT_SHARE_BYTES`, rb_sim_netcode). */
const SHARE_BYTES = 48;
/** How often a typing flag is refreshed while the say field keeps text: under the room's timeout (`typing.rs`). */
const TYPING_REFRESH_MS = 3_000;
const utf8 = new TextEncoder();

export class Social {
  readonly chat = signal<readonly ChatEntry[]>([]);
  readonly tab = signal<ChatTab>('all');
  /** Where a line typed in the 'all' tab goes (its picker), kept on this device. */
  readonly sendTab = signal<SendTab>(loadSendTab());
  /** `tabMask` bits of the tabs with lines not read ('all' never). */
  readonly unread = signal(0);
  readonly draft = signal('');
  /** The next line goes with the hero's location (the pin button, the map's Share, `/pos`; issue 305). */
  readonly shareArmed = signal(false);
  /** The lines of the log in a tab a share's chip... no */
  readonly whisperTo = signal<{ id: string; name: string } | null>(null);
  /** Names whose lines are hidden, lower case. Kept on this device. */
  readonly muted = signal<readonly string[]>([]);
  readonly overview = signal<SocialOverview | null>(null);
  readonly partyRows = signal<readonly PartyRow[]>([]);
  /** The bound zone's key: a member whose last save is elsewhere is "in another zone". */
  readonly zoneKey = signal('');
  /** The party member whose actions are open (the HUD party frame), or null. */
  readonly memberPick = signal<SocialMember | null>(null);
  /** Touch mode: the party frame is unfolded from its pill. */
  readonly partyOpen = signal(false);
  /** Invites the player put aside for now. */
  readonly dismissed = signal<readonly string[]>([]);
  readonly panel = signal<'' | 'social' | 'house' | 'pk' | 'online' | 'friends'>('');
  /** The friends list (mmo.md §11.8), read when the panel opens and after each change; null before the first read. */
  readonly friends = signal<FriendList | null>(null);
  /** Friend requests the player put aside for now (the notice hides; the panel still lists them). */
  readonly friendDismissed = signal<readonly string[]>([]);
  readonly house = signal<HouseView | null>(null);
  /** This character's house alone (the smith's house recipes), undefined until read. */
  readonly myHouse = signal<CharacterHouse | null | undefined>(undefined);
  /** Content strings for server news (monster and item names). */
  contentText: () => ContentText = () => ({});
  /** Whether boss-kill and rare-find news also flash a short toast. */
  newsToasts: () => boolean = () => true;
  /** The player whose menu is open. */
  readonly pick = signal<PlayerPick | null>(null);
  /** The person whose Details card is open (client.md §11.2), or null. */
  readonly person = signal<Person | null>(null);
  /** The player the hero has targeted, for the target frame's menu button; null for none or a monster. */
  readonly targeted = signal<PlayerPick | null>(null);
  /** The first-time hint on how to open a player's menu: which wording, '' when none shows. */
  readonly hint = signal<'' | 'mouse' | 'touch'>('');
  readonly confirm = signal<Confirm | null>(null);
  readonly duelOffer = signal<DuelOffer | null>(null);
  readonly duelOfferS = signal(0);
  readonly busy = signal(false);
  /** Direct trade with another hero here (P20). */
  readonly trade = new Trade();
  readonly pk: PkView = {
    mode: signal(0),
    pending: signal(-1),
    points: signal(0),
    channelS: signal(0),
    cooldownS: signal(0),
    quietS: signal(0),
    duelPhase: signal(0),
    duelName: signal(''),
    duelS: signal(0),
  };

  private readonly api: SocialApi;
  private readonly muteKey: string;
  private zone: ZoneLink | null = null;
  /** The typing flag the room holds for us, and when it was last sent. */
  private typingOn = false;
  private typingAt = 0;
  /** A say line from a player not muted: the zone shows it over the speaker's head (`chat-bubbles.ts`). */
  onSay: ((name: string, text: string) => void) | null = null;
  /**
   * True when the say lines of player `name` are hidden, as a muted player's are: the zone binds it for the Scrapers
   * whose taunts are hidden (mmo.md §11.9). The line and its bubble are dropped alike.
   */
  hidesSay: ((name: string) => boolean) | null = null;
  /** The player menu's Follow (issue 115): the zone walks to the picked avatar and follows it. */
  onFollow: ((p: PlayerPick) => void) | null = null;
  /** The party frame's tap on a member in sight: the zone targets the avatar in wire slot `slot`. */
  onTargetMember: ((slot: number) => void) | null = null;
  /** Follow a hero by name through the online list (out of sight, or in another zone): its "Go to". */
  onGoToMember: ((name: string) => void) | null = null;
  /** The zone's avatar of the hero `name` in view, or null: one scan of the slots, on a click only. */
  findAvatar: ((name: string) => PlayerPick | null) | null = null;
  /** The card's "Go to" on a hero in view: walk to where their avatar stands, and stop there. */
  onWalkToAvatar: ((p: PlayerPick) => void) | null = null;
  /** The card's "Go to" on a hero out of sight in this zone: to their place in the online list, and stop there. */
  onWalkToName: ((name: string) => void) | null = null;
  /** The hero's position in this zone (whole metres), or null when the zone has not drawn it yet. */
  heroAt: (() => { x: number; z: number } | null) | null = null;
  /** A shared location's Go there / Show the way (auto-walk `walk` or `guide`). */
  onShareWalk: ((loc: SharedLoc, label: string, mode: 'walk' | 'guide') => void) | null = null;
  /** A shared location's chip, one click (issue 305): the map opens on it. In this zone the walk pin goes there; in
   *  another zone the map draws only this one, so `label`'s way there is shown (a `guide` walk, gate by gate) and the
   *  map opens on the route. */
  onShareMap: ((loc: SharedLoc, label: string) => void) | null = null;
  /** Where the hero last stood in the overworld (the door of the instance it is in now), from `leftOverworld`. */
  private doorKey = '';
  private doorX = 0;
  private doorZ = 0;
  /** When this character last shared a location (`performance.now()`), for the node's one per 10 s. */
  private sharedAt = -Infinity;
  /** A party flag in sight disagreed with the frame's members; when the overview was last read for it. */
  private partyStale = false;
  private staleAt = 0;
  private staleWait = PARTY_STALE_MS;
  private hpFrame = 0;
  private lastPoll = 0;
  private readonly ids = new Map<string, string>();
  private lineId = 0;
  /** The zone whose kept lines were read last; '' before the first bind. */
  private historyZone = '';
  private historyRead = false;
  private timer = 0;
  private polling = false;
  private disposed = false;
  private offerUntil = 0;
  // The PK timers of the last owner state, in server ticks, and when it arrived.
  private tick = 0;
  private tickAt = 0;
  private hz = 20;
  private channelEnd = 0;
  private cooldownEnd = 0;
  private quietEnd = 0;
  private duelEnd = 0;
  private duelWith = 0xffff;
  /** The characters this one declared a vendetta on in this session, by name, with when it runs out
   *  (`performance.now()` ms): auto-target counts them as hostile. Kept across zones, as the server keeps the pair. */
  private hunted: { name: string; until: number }[] = [];
  private hintUntil = 0;
  private hintShown = false;
  /** Ids of the friend requests already announced, and of the sent ones still waiting at the last read. */
  private friendSeen: Set<string> | null = null;
  private friendSent = new Map<string, string>();

  constructor(
    api: SocialApi,
    readonly characterId: string,
    readonly name: string,
  ) {
    this.api = api;
    this.trade.notice = (line) => this.notice(line);
    this.muteKey = `mmo.muted.${characterId}`;
    try {
      const saved: unknown = JSON.parse(localStorage.getItem(this.muteKey) ?? '[]');
      if (Array.isArray(saved)) this.muted.value = saved.filter((n): n is string => typeof n === 'string');
    } catch {
      // Storage off or damaged: nobody is muted.
    }
    // In a party the frame reads the overview more often (joins, leaves, zones); alone every POLL_MS.
    this.timer = window.setInterval(() => {
      const wait = this.overview.peek()?.party ? PARTY_POLL_MS : POLL_MS;
      if (performance.now() - this.lastPoll >= wait - 500) void this.refresh();
    }, PARTY_POLL_MS);
    void this.refresh();
  }

  /** The slot of the duel opponent while the fight runs, else -1. */
  duelFoe(): number {
    return this.pk.duelPhase.value === 3 ? this.duelWith : -1;
  }

  /** True while a vendetta this character declared on `name` runs (as far as this session saw it declared). */
  hunts(name: string, now: number): boolean {
    for (let i = 0; i < this.hunted.length; i++) {
      const h = this.hunted[i] as { name: string; until: number };
      if (h.name === name) return h.until > now;
    }
    return false;
  }

  /** True when a vendetta this character declared still runs. */
  hunting(now: number): boolean {
    for (let i = 0; i < this.hunted.length; i++) if ((this.hunted[i] as { until: number }).until > now) return true;
    return false;
  }

  /** True when `name` is in our party: a swing at them would only miss. */
  inParty(name: string): boolean {
    const rows = this.partyRows.value;
    for (let i = 0; i < rows.length; i++) if ((rows[i] as PartyRow).member.name === name) return true;
    return false;
  }

  /** The zone targeted a player (`null`: not any more). The first time per browser it also shows the hint. */
  noteTarget(p: PlayerPick | null, touch: boolean): void {
    this.targeted.value = p;
    if (!p || this.hintSeen()) return;
    this.hint.value = touch ? 'touch' : 'mouse';
    this.hintUntil = performance.now() + HINT_MS;
    try {
      localStorage.setItem(HINT_KEY, '1');
    } catch {
      // Storage is off: the hint shows again after a reload.
    }
    this.hintShown = true;
  }

  private hintSeen(): boolean {
    if (this.hintShown) return true;
    try {
      return localStorage.getItem(HINT_KEY) === '1';
    } catch {
      return false;
    }
  }

  /** Opens the menu of `p`, or of the targeted player when none is given. */
  openMenu(p: PlayerPick | null = this.targeted.value): void {
    if (!p) return;
    batch(() => {
      this.pick.value = p;
      this.person.value = null;
      this.hint.value = '';
    });
  }

  dispose(): void {
    this.disposed = true;
    this.community.stop();
    window.clearInterval(this.timer);
    this.zone = null;
    this.trade.unbind();
  }

  bind(zone: ZoneLink, tickHz: number, zoneKey = ''): void {
    this.zone = zone;
    this.trade.bind(zone);
    this.zoneKey.value = zoneKey;
    this.community.enter();
    if (!this.historyRead || zoneKey !== this.historyZone) void this.loadHistory(zoneKey);
    this.typingOn = false;
    this.hz = tickHz;
    this.tick = 0;
    this.channelEnd = this.cooldownEnd = this.quietEnd = this.duelEnd = 0;
    this.duelWith = 0xffff;
    batch(() => {
      this.pick.value = null;
      this.person.value = null;
      this.targeted.value = null;
      this.hint.value = '';
      this.confirm.value = null;
      this.duelOffer.value = null;
      this.pk.duelPhase.value = 0;
    });
  }

  tickRate(hz: number): void {
    this.hz = hz;
  }

  // ---- Chat -----------------------------------------------------------------------------------

  private push(
    entry: Omit<ChatEntry, 'id' | 'tabs' | 'at' | 'notice' | 'loc'> & { notice?: boolean; loc?: SharedLoc | null },
  ): void {
    const tabs = tabMask(entry.channel);
    const log = this.chat.value;
    const next = log.length >= LOG_LINES ? log.slice(log.length - LOG_LINES + 1) : log.slice();
    next.push({
      ...entry,
      notice: entry.notice ?? false,
      loc: entry.loc ?? null,
      at: Date.now(),
      id: ++this.lineId,
      tabs,
    });
    const here = 1 << CHAT_TABS.indexOf(this.tab.value);
    batch(() => {
      this.chat.value = next;
      if ((tabs & here) === 0 && !entry.sent) this.unread.value |= tabs & ~ALL_BIT;
    });
  }

  /** A line of the game's own in the chat log (the ink flood's announcement, mmo.md §14.11). */
  announce(line: string): void {
    this.system(line);
  }

  private readonly community = new CommunityNotices(
    () =>
      this.push({
        channel: CHANNEL.whisper,
        name: t('social.chat.systemName'),
        guildTag: '',
        text: t('social.community.welcome'),
        sent: false,
        official: true,
        link: FACEBOOK_GROUP_URL,
        linkLabel: FACEBOOK_GROUP_NAME,
      }),
    () =>
      this.push({
        channel: CHANNEL.system,
        name: '',
        guildTag: '',
        text: t('social.community.remind'),
        sent: false,
        link: FACEBOOK_GROUP_URL,
        linkLabel: FACEBOOK_GROUP_NAME,
      }),
  );

  private system(text: string): void {
    this.push({ channel: CHANNEL.system, name: '', guildTag: '', text, sent: false });
  }

  onChat(line: ZoneChatLine): void {
    if (line.channel === CHANNEL.offline) {
      const to = this.whisperTo.value;
      const name = to && to.id === line.from ? to.name : '';
      this.push({ channel: CHANNEL.offline, name, guildTag: '', text: t('social.chat.offline'), sent: false });
      return;
    }
    if (line.guildTag === INVITE_TAG) {
      void this.refresh();
      return;
    }
    if (line.name) this.ids.set(line.name.toLowerCase(), line.from);
    if (this.isMuted(line.name)) return;
    // A Scraper's taunts while they are hidden (mmo.md §11.9): dropped as a muted player's line is.
    if (line.channel === CHANNEL.say && this.hidesSay?.(line.name)) return;
    if (line.guildTag === LOGIN_TAG) {
      this.push({
        channel: line.channel,
        name: line.name,
        guildTag: '',
        text: onlineLine(line.name, line.text),
        sent: false,
        notice: true,
      });
      return;
    }
    if (line.guildTag === NEWS_TAG) {
      const news = parseNews(line.name, line.text, this.contentText(), t);
      if (!news) return;
      this.push({
        channel: line.channel,
        name: line.name,
        guildTag: '',
        text: news.text,
        sent: false,
        notice: true,
        item: news.item,
        itemRarity: news.itemRarity,
      });
      if (news.toast && this.newsToasts()) showToast(news.text, '', 4);
      return;
    }
    const { loc, words } = splitShare(line.text);
    if (line.channel === CHANNEL.say && line.name) this.onSay?.(line.name, words || (loc ? '📍' : ''));
    this.push({ channel: line.channel, name: line.name, guildTag: line.guildTag, text: words, sent: false, loc });
  }

  /** Reads the kept public lines (World, this zone, party, guild; mmo.md §11.1) once per character and again for
   *  each new zone, and puts the ones not shown yet into the log by time. Muted names stay hidden. */
  private async loadHistory(zoneKey: string): Promise<void> {
    this.historyZone = zoneKey;
    this.historyRead = true;
    let kept: ChatHistoryLine[];
    try {
      kept = await this.api.chatHistory(this.characterId, zoneKey);
    } catch {
      return; // History is a convenience: live chat still works.
    }
    if (this.disposed || kept.length === 0) return;
    const log = this.chat.value;
    const add: ChatEntry[] = [];
    for (const k of kept) {
      const channel = BUS_CHANNEL[k.channel];
      if (channel === undefined || this.isMuted(k.from)) continue;
      if (k.from && k.fromCharacter) this.ids.set(k.from.toLowerCase(), k.fromCharacter);
      const login = k.guildTag === LOGIN_TAG;
      const isNews = k.guildTag === NEWS_TAG;
      let text: string;
      let loc: SharedLoc | null = null;
      let item: string | undefined;
      let itemRarity: NewsItemRarity | undefined;
      if (login) {
        text = onlineLine(k.from, k.text);
      } else if (isNews) {
        const news = parseNews(k.from, k.text, this.contentText(), t);
        if (!news) continue;
        text = news.text;
        item = news.item;
        itemRarity = news.itemRarity;
      } else {
        const split = splitShare(k.text);
        loc = split.loc;
        text = split.words;
      }
      const notice = login || isNews;
      const guildTag = notice ? '' : k.guildTag;
      const seen = (l: ChatEntry): boolean =>
        l.channel === channel &&
        l.name === k.from &&
        l.text === text &&
        (l.loc === null) === (loc === null) &&
        Math.abs(l.at - k.unixMs) < SAME_LINE_MS;
      if (log.some(seen) || add.some(seen)) continue;
      add.push({
        id: 0,
        channel,
        tabs: tabMask(channel),
        name: k.from,
        guildTag,
        text,
        sent: false,
        at: k.unixMs,
        notice,
        loc,
        item,
        itemRarity,
      });
    }
    if (add.length === 0) return;
    const next = [...log, ...add].sort((a, b) => a.at - b.at);
    for (const l of next) if (l.id === 0) l.id = ++this.lineId;
    this.chat.value = next.length > LOG_LINES ? next.slice(next.length - LOG_LINES) : next;
  }

  openTab(tab: ChatTab): void {
    if (tab !== 'say' && !(tab === 'all' && this.sendTab.peek() === 'say')) this.typing(false);
    batch(() => {
      this.tab.value = tab;
      this.unread.value &= ~(1 << CHAT_TABS.indexOf(tab));
    });
  }

  /** Sends the typed line on the open tab. `/w Name text` whispers from any tab. */
  async say(): Promise<void> {
    let text = this.draft.value.trim();
    // `/pos words` (or `/loc`) sends the words with the hero's location, as the pin button does.
    const command = shareCommand(text);
    if (command !== null) {
      text = command;
      this.shareArmed.value = true;
    }
    const share = this.shareArmed.value;
    if ((!text && !share) || !this.zone) return;
    const tab = this.tab.value;
    let channel = SEND_ON[tab === 'all' ? this.sendTab.value : tab];
    const whisper = /^\/w\s+(\S+)\s*([\s\S]*)$/i.exec(text);
    if (whisper) {
      if (!(await this.whisper(whisper[1] as string))) return;
      channel = CHANNEL.whisper;
      text = (whisper[2] as string).trim();
      this.draft.value = text;
      if (!text && !share) return;
    }
    if (utf8.encode(text).length > (share ? CHAT_BYTES - SHARE_BYTES : CHAT_BYTES)) {
      showToast(t('social.chat.tooLong'), '', 3);
      return;
    }
    let loc: { x: number; z: number } | null = null;
    if (share) {
      loc = this.sharePoint();
      if (!loc) {
        showToast(t('social.share.cannot'), '', 3);
        return;
      }
      const now = performance.now();
      if (now - this.sharedAt < SHARE_EVERY_MS) {
        showToast(
          t('social.share.wait', { s: String(Math.ceil((SHARE_EVERY_MS - (now - this.sharedAt)) / 1000)) }),
          '',
          3,
        );
        return;
      }
    }
    let target: string | null = null;
    if (channel === CHANNEL.whisper) {
      const to = this.whisperTo.value;
      if (!to) {
        this.system(t('social.chat.whisperHint'));
        return;
      }
      target = to.id;
      // The server sends a whisper to its target only: show our copy.
      this.push({ channel, name: to.name, guildTag: '', text, sent: true, loc: loc && this.ownLoc(loc) });
    } else if (channel === CHANNEL.party && !this.overview.value?.party) {
      this.system(t('social.chat.noParty'));
      return;
    } else if (channel === CHANNEL.guild && !this.overview.value?.guild) {
      this.system(t('social.chat.noGuild'));
      return;
    }
    this.zone.send({ kind: 'chat', channel, target, text, loc });
    if (loc) this.sharedAt = performance.now();
    batch(() => {
      this.draft.value = '';
      this.shareArmed.value = false;
    });
    this.typing(false);
  }

  /** The pin button and the map's Share: the next line goes with the hero's location (again: it does not). */
  armShare(on = !this.shareArmed.peek()): void {
    if (on && !canShareIn(this.zoneKey.peek())) {
      showToast(t('social.share.cannot'), '', 3);
      return;
    }
    this.shareArmed.value = on;
  }

  /** The zone is left: from the overworld, the hero's last spot there is the door of an instance entered next. */
  leftZone(zoneKey: string, x: number, z: number): void {
    if (!zoneKey.startsWith('ow:')) return;
    this.doorKey = zoneKey;
    this.doorX = Math.round(x);
    this.doorZ = Math.round(z);
  }

  /** The point a share sends: the hero's, or in an instance the door it came in by (else its town's cell middle). */
  private sharePoint(): { x: number; z: number } | null {
    const key = this.zoneKey.peek();
    if (!canShareIn(key)) return null;
    if (key.startsWith('ow:')) return this.heroAt?.() ?? null;
    const cell = cellOf(key);
    if (!cell) return null;
    if (this.doorKey === `ow:${cell.zx}:${cell.zz}`) return { x: this.doorX, z: this.doorZ };
    return { x: cell.zx * 1024, z: cell.zz * 1024 };
  }

  /** Our own copy of a whispered share, as the node words it (the node clamps it into the zone alike). */
  private ownLoc(p: { x: number; z: number }): SharedLoc | null {
    const key = this.zoneKey.peek();
    const cell = cellOf(key);
    if (!cell) return null;
    return { ...cell, x: p.x, z: p.z, instance: !key.startsWith('ow:'), key: `ow:${cell.zx}:${cell.zz}` };
  }

  /**
   * The chat field changed, took focus or lost it (`on`: it holds a say line being written). Others nearby see a
   * bubble over our head while the room holds the flag. Only a say line tells (the say tab, or 'all' with Gần
   * picked): party, guild, world and whisper lines stay private, and so does a command (`/w`).
   */
  typing(on: boolean): void {
    const zone = this.zone;
    if (!zone) return;
    const now = performance.now();
    if (on && this.sendsSay() && !this.draft.peek().startsWith('/')) {
      if (this.typingOn && now - this.typingAt < TYPING_REFRESH_MS) return;
      this.typingOn = true;
      this.typingAt = now;
      zone.send({ kind: 'typing', on: true });
    } else if (this.typingOn) {
      this.typingOn = false;
      zone.send({ kind: 'typing', on: false });
    }
  }

  /** A line typed now goes to Gần: the say tab, or 'all' with Gần picked. */
  private sendsSay(): boolean {
    const tab = this.tab.peek();
    return tab === 'say' || (tab === 'all' && this.sendTab.peek() === 'say');
  }

  /** The 'all' tab's picker changed: lines go there from now on, and on this device next time. */
  pickSendTab(tab: SendTab): void {
    if (tab !== 'say') this.typing(false);
    this.sendTab.value = tab;
    try {
      localStorage.setItem(SEND_KEY, tab);
    } catch {
      // Storage off: kept until the page closes.
    }
    if (tab === 'say' && this.draft.peek().trim() !== '') this.typing(true);
  }

  /** Opens the whisper tab on `name`. */
  async whisper(name: string): Promise<boolean> {
    try {
      let id = this.ids.get(name.toLowerCase());
      let exact = name;
      if (!id) {
        const found = await this.api.lookup(name);
        id = found.characterId;
        exact = found.name;
        this.ids.set(exact.toLowerCase(), id);
      }
      this.whisperTo.value = { id, name: exact };
      this.openTab('whisper');
      return true;
    } catch (e) {
      showToast(socialErrorLine(e), '', 4);
      return false;
    }
  }

  isMuted(name: string): boolean {
    return name !== '' && this.muted.value.includes(name.toLowerCase());
  }

  toggleMute(name: string): void {
    const key = name.toLowerCase();
    const was = this.muted.value.includes(key);
    this.muted.value = was ? this.muted.value.filter((n) => n !== key) : [...this.muted.value, key];
    if (!was) this.chat.value = this.chat.value.filter((l) => l.sent || l.name.toLowerCase() !== key);
    try {
      localStorage.setItem(this.muteKey, JSON.stringify(this.muted.value));
    } catch {
      // Storage off: muted until the page closes.
    }
    showToast(t(was ? 'social.mute.off' : 'social.mute.on', { name }), '', 2.5);
  }

  // ---- Party, guild, invites ------------------------------------------------------------------

  async refresh(): Promise<void> {
    if (this.polling || this.disposed) return;
    this.polling = true;
    this.lastPoll = performance.now();
    try {
      const next = await this.api.overview(this.characterId);
      if (!this.disposed) this.apply(next);
    } catch {
      // The next poll tries again; actions report their own failures.
    } finally {
      this.polling = false;
    }
  }

  private apply(next: SocialOverview): void {
    const members = next.party?.members.filter((m) => m.characterId !== this.characterId) ?? [];
    const old = this.partyRows.value;
    for (const m of members) this.ids.set(m.name.toLowerCase(), m.characterId);
    this.noteFriendRequests(next.friendRequests ?? [], next.friendRequestsSent ?? []);
    batch(() => {
      this.overview.value = next;
      // A "not in a party" / "not in a guild" hint is stale once we are in one.
      const stale = (next.party ? [t('social.chat.noParty')] : []).concat(next.guild ? [t('social.chat.noGuild')] : []);
      if (stale.length > 0 && this.chat.value.some((c) => c.channel === CHANNEL.system && stale.includes(c.text))) {
        this.chat.value = this.chat.value.filter((c) => !(c.channel === CHANNEL.system && stale.includes(c.text)));
      }
      // A new member list settles the disagreement that asked for it: the next one is read soon again.
      if (members.length !== old.length || members.some((m, i) => old[i]?.member.characterId !== m.characterId)) {
        this.staleWait = PARTY_STALE_MS;
      }
      this.partyRows.value = members.map((member) => {
        const was = old.find((r) => r.member.characterId === member.characterId);
        return { member, hp: was?.hp ?? signal(-1), seen: -1, slot: was?.slot ?? -1, seenSlot: -1 };
      });
      // The open member actions follow the new list: gone from the party (or the party gone), they close.
      const picked = this.memberPick.value;
      if (picked) {
        const still = next.party?.members.find((m) => m.characterId === picked.characterId) ?? null;
        this.memberPick.value = still;
      }
      if (!next.party) this.partyOpen.value = false;
    });
  }

  /** Runs one REST action, words its failure and re-reads the overview. */
  private async act(run: () => Promise<unknown>, done?: string): Promise<boolean> {
    if (this.busy.value) return false;
    this.busy.value = true;
    try {
      await run();
      if (done) showToast(done, '', 3);
      return true;
    } catch (e) {
      showToast(socialErrorLine(e), '', 4);
      return false;
    } finally {
      this.busy.value = false;
      await this.refresh();
    }
  }

  inviteToParty(name: string): Promise<boolean> {
    return this.act(
      async () => {
        const party = this.overview.value?.party ?? (await this.api.createParty(this.characterId));
        await this.api.inviteToParty(party.id, this.characterId, name);
      },
      t('social.invite.sent', { name }),
    );
  }

  leaveParty(): Promise<boolean> {
    const party = this.overview.value?.party;
    return this.act(async () => {
      if (party) await this.api.leaveParty(party.id, this.characterId);
    });
  }

  kick(characterId: string): Promise<boolean> {
    const party = this.overview.value?.party;
    return this.act(async () => {
      if (party) await this.api.kickFromParty(party.id, this.characterId, characterId);
    });
  }

  createGuild(name: string, tag: string): Promise<boolean> {
    return this.act(() => this.api.createGuild(this.characterId, name, tag));
  }

  inviteToGuild(name: string): Promise<boolean> {
    const guild = this.overview.value?.guild;
    if (!guild) {
      showToast(t('social.chat.noGuild'), '', 3);
      return Promise.resolve(false);
    }
    return this.act(() => this.api.inviteToGuild(guild.id, this.characterId, name), t('social.invite.sent', { name }));
  }

  leaveGuild(): Promise<boolean> {
    const guild = this.overview.value?.guild;
    return this.act(async () => {
      if (guild) await this.api.leaveGuild(guild.id, this.characterId);
    });
  }

  accept(invite: SocialInvite): Promise<boolean> {
    return this.act(() => this.api.acceptInvite(invite));
  }

  dismiss(invite: SocialInvite): void {
    this.dismissed.value = [...this.dismissed.value, invite.id];
  }

  /** Declines the invite on the server, so the inviter sees it gone; a failed call only hides it here. */
  async decline(invite: SocialInvite): Promise<void> {
    this.dismiss(invite);
    try {
      await this.api.declineInvite(invite);
    } catch {
      // It expires on its own.
    }
    void this.refresh();
  }

  async openHouse(): Promise<void> {
    this.panel.value = 'house';
    try {
      const [mine, cup] = await Promise.all([this.api.house(this.characterId), this.api.houseCup()]);
      this.house.value = { mine, cup };
      this.myHouse.value = mine;
    } catch (e) {
      showToast(socialErrorLine(e), '', 4);
    }
  }

  /** Reads this character's house quietly (no panel, no toast): a failure keeps the last answer. */
  async loadHouse(): Promise<void> {
    try {
      this.myHouse.value = await this.api.house(this.characterId);
    } catch {
      // The server still checks the house when crafting.
    }
  }

  async joinHouse(house: string): Promise<void> {
    const op = this.house.value?.mine ? 'change' : 'sort';
    await this.act(() => this.api.joinHouse(op, this.characterId, house));
    await this.openHouse();
  }

  // ---- Friends (mmo.md §11.8) --------------------------------------------------------------------

  /** A new request toasts once; a sent request gone from the list was answered: a friend now, if accepted. The first
   *  read only remembers what waits, so a reload does not announce old requests again. */
  private noteFriendRequests(incoming: readonly FriendRequest[], outgoing: readonly FriendRequest[]): void {
    for (const r of incoming) this.ids.set(r.name.toLowerCase(), r.characterId);
    const first = this.friendSeen === null;
    const seen = this.friendSeen ?? new Set<string>();
    this.friendSeen = seen;
    // Once per character: the list, so the player menu knows who is a friend already.
    if (first) void this.loadFriends();
    for (const r of incoming) {
      if (seen.has(r.id)) continue;
      seen.add(r.id);
      if (!first) this.system(t('social.friends.requestFrom', { name: r.name }));
    }
    let answered = false;
    for (const id of this.friendSent.keys()) if (!outgoing.some((r) => r.id === id)) answered = true;
    const before = this.friendSent;
    this.friendSent = new Map(outgoing.map((r) => [r.id, r.name]));
    if (answered) void this.checkAccepted(before);
  }

  /** Some sent requests were answered: reads the list and names the ones who said yes. */
  private async checkAccepted(before: ReadonlyMap<string, string>): Promise<void> {
    const list = await this.loadFriends();
    if (!list) return;
    for (const [id, name] of before) {
      if (this.friendSent.has(id)) continue;
      const key = name.toLowerCase();
      if (list.friends.some((f) => f.name.toLowerCase() === key)) this.notice(t('social.friends.accepted', { name }));
    }
  }

  /** Reads the friends list; failures keep the last one. */
  async loadFriends(): Promise<FriendList | null> {
    try {
      const list = await this.api.friends(this.characterId);
      if (this.disposed) return null;
      for (const f of list.friends) this.ids.set(f.name.toLowerCase(), f.characterId);
      this.friends.value = list;
      return list;
    } catch (e) {
      if (this.panel.value === 'friends') showToast(socialErrorLine(e), '', 4);
      return null;
    }
  }

  openFriends(): void {
    this.panel.value = 'friends';
    void this.loadFriends();
  }

  /** Runs one friend action, then reads the list again. */
  private async friendAct(run: () => Promise<unknown>, done?: string): Promise<boolean> {
    const ok = await this.act(run, done);
    await this.loadFriends();
    return ok;
  }

  /** Asks `name` to be friends; when they had asked us first, we are friends at once. */
  async addFriend(name: string): Promise<boolean> {
    if (name.toLowerCase() === this.name.toLowerCase()) {
      showToast(t('social.friends.self'), '', 3);
      return false;
    }
    let friends = false;
    const ok = await this.friendAct(async () => {
      friends = (await this.api.sendFriendRequest(this.characterId, name)).friends;
    });
    if (ok) showToast(t(friends ? 'social.friends.nowFriends' : 'social.friends.sent', { name }), '', 3);
    return ok;
  }

  answerFriend(req: FriendRequest, answer: 'accept' | 'decline' | 'cancel'): Promise<boolean> {
    this.friendDismissed.value = [...this.friendDismissed.value, req.id];
    return this.friendAct(
      () => this.api.answerFriendRequest(req.id, answer),
      answer === 'accept' ? t('social.friends.nowFriends', { name: req.name }) : undefined,
    );
  }

  dismissFriendRequest(req: FriendRequest): void {
    this.friendDismissed.value = [...this.friendDismissed.value, req.id];
  }

  removeFriend(f: Friend): Promise<boolean> {
    return this.friendAct(
      () => this.api.removeFriend(this.characterId, f.characterId),
      t('social.friends.removed', { name: f.name }),
    );
  }

  // ---- PK -------------------------------------------------------------------------------------

  setPkMode(mode: number): void {
    this.zone?.send({ kind: 'pvp', op: 0, a: mode });
    this.panel.value = '';
  }

  /** Sends what the confirm dialog asked about. */
  confirmed(): void {
    const c = this.confirm.value;
    if (!c) return;
    this.zone?.send({ kind: 'pvp', op: c.kind === 'duel' ? 1 : 4, a: c.pick.slot });
    this.confirm.value = null;
  }

  answerDuel(accept: boolean): void {
    // The answer names the challenger's wire id: the server looks the duel up by it.
    const from = this.duelOffer.value?.slot ?? 0;
    this.zone?.send({ kind: 'pvp', op: accept ? 2 : 3, a: from });
    this.duelOffer.value = null;
  }

  onOwner(w: Uint32Array): void {
    this.tick = w[ZONE_OWNER.TICK] ?? 0;
    this.tickAt = performance.now();
    this.channelEnd = w[ZONE_OWNER.PK_CHANNEL_END] ?? 0;
    this.cooldownEnd = w[ZONE_OWNER.PK_COOLDOWN_END] ?? 0;
    this.quietEnd = w[ZONE_OWNER.PK_QUIET_END] ?? 0;
    this.duelEnd = w[ZONE_OWNER.PK_DUEL_END] ?? 0;
    const modes = w[ZONE_OWNER.PK_MODE] ?? 0;
    const duel = w[ZONE_OWNER.PK_DUEL] ?? 0xffff;
    const phase = (duel >>> 16) & 0xff;
    this.duelWith = duel & 0xffff;
    const pending = (modes >>> 8) & 0xff;
    this.pk.mode.value = modes & 0xff;
    this.pk.pending.value = pending === 0xff ? -1 : pending;
    this.pk.points.value = (w[ZONE_OWNER.PK_POINTS] ?? 0) | 0;
    this.pk.duelPhase.value = phase;
    if (phase === 0) this.pk.duelName.value = '';
  }

  /** Whole seconds until server tick `end`, from the last owner state and the time since. */
  private left(end: number, now: number): number {
    if (end === 0) return 0;
    const ticks = end - this.tick - ((now - this.tickAt) * this.hz) / 1000;
    return ticks > 0 ? Math.ceil(ticks / this.hz) : 0;
  }

  /** Per frame: the countdowns. */
  frame(now: number): void {
    if (this.hint.value !== '' && now > this.hintUntil) this.hint.value = '';
    this.trade.frame(now);
    this.pk.channelS.value = this.left(this.channelEnd, now);
    this.pk.cooldownS.value = this.left(this.cooldownEnd, now);
    this.pk.quietS.value = this.left(this.quietEnd, now);
    this.pk.duelS.value = this.left(this.duelEnd, now);
    if (this.pk.duelPhase.value !== 0 && this.pk.duelName.value === '' && this.zone) {
      this.pk.duelName.value = this.zone.nameOf(this.duelWith);
    }
    if (this.duelOffer.value) {
      const s = Math.ceil((this.offerUntil - now) / 1000);
      if (s > 0) this.duelOfferS.value = s;
      else this.duelOffer.value = null;
    }
  }

  /** Per frame, for each other avatar in sight: its name, health, wire slot and whether the zone marks it as in our
   *  party. A party mark the frame does not know (a join) or a member without it (a leave) reads the overview. */
  seeMember(name: string, hpFrac: number, slot: number, partyFlag: boolean): void {
    if (name === '') return;
    const rows = this.partyRows.peek();
    let known = false;
    for (let i = 0; i < rows.length; i++) {
      const r = rows[i] as PartyRow;
      if (r.member.name !== name) continue;
      r.seen = hpFrac;
      r.seenSlot = slot;
      known = true;
    }
    if (known !== partyFlag) this.partyStale = true;
  }

  /** Per frame, after the last `seeMember`. The bars and slots are published every `PARTY_HP_EVERY` frames, and a
   *  bar's signal changes only when its value moves by 2 %, so the frame redraws a row at most about 10 times a
   *  second while that member fights. */
  endFrame(now: number): void {
    const rows = this.partyRows.peek();
    const publish = ++this.hpFrame >= PARTY_HP_EVERY;
    if (publish) this.hpFrame = 0;
    for (let i = 0; i < rows.length; i++) {
      const r = rows[i] as PartyRow;
      if (publish) {
        r.hp.value = r.seen < 0 ? -1 : Math.round(r.seen * 50) / 50;
        r.slot = r.seen < 0 ? -1 : r.seenSlot;
      }
      r.seen = -1;
      r.seenSlot = -1;
    }
    if (this.partyStale) {
      this.partyStale = false;
      if (now - this.staleAt >= this.staleWait) {
        this.staleAt = now;
        this.staleWait = Math.min(this.staleWait * 2, PARTY_STALE_MAX_MS);
        void this.refresh();
      }
    }
  }

  /** The party frame's tap on a member: target them while in sight (a second tap, or out of sight: their card). */
  tapMember(m: SocialMember): void {
    const row = this.partyRows.peek().find((r) => r.member.characterId === m.characterId);
    const slot = row && row.hp.peek() >= 0 ? row.slot : -1;
    if (slot >= 0 && this.targeted.peek()?.slot !== slot && this.onTargetMember) {
      this.memberPick.value = null;
      this.onTargetMember(slot);
      return;
    }
    this.openPerson(memberPerson(m));
  }

  /** Opens the Details card on `p` (the player menu and the party's own actions close). */
  openPerson(p: Person): void {
    batch(() => {
      this.memberPick.value = null;
      this.pick.value = null;
      this.person.value = p;
    });
  }

  /** "Follow" (the card, the party): in view, the player menu's Follow; else the online list's Go to, which takes
   *  the gates to another zone and follows once there. */
  followPerson(name: string): void {
    this.memberPick.value = null;
    const seen = this.findAvatar?.(name) ?? null;
    if (seen && this.onFollow) this.onFollow(seen);
    else this.onGoToMember?.(name);
  }

  /** The card's "Go to": walk to where they stand in this zone and stop there. */
  walkToPerson(name: string): void {
    const seen = this.findAvatar?.(name) ?? null;
    if (seen && this.onWalkToAvatar) this.onWalkToAvatar(seen);
    else this.onWalkToName?.(name);
  }

  /** Is `m` in a zone other than ours (by their last save)? Unknown zones count as ours. */
  elsewhere(m: SocialMember): boolean {
    const own = this.zoneKey.value;
    return m.online && !!m.zoneKey && !!own && m.zoneKey !== own;
  }

  /** The `PkMode`, `PvpRefused`, `PkKill`, `Duel` and `Vendetta` zone events. */
  onPvpEvent(kind: number, flags: number, actor: number, other: number, value: number): void {
    const zone = this.zone;
    if (!zone) return;
    const own = zone.ownId();
    if (actor !== own && other !== own) return;
    if (kind === ZEV.pkMode && actor === own) {
      this.notice(modeLine(value, flags));
    } else if (kind === ZEV.refused && actor === own) {
      this.notice(pvpRefusedLine(flags));
    } else if (kind === ZEV.pkKill && actor === own) {
      this.notice(killLine(value));
    } else if (kind === ZEV.duel) {
      this.onDuel(value, actor, other, own, zone);
    } else if (kind === ZEV.vendetta) {
      const name = zone.nameOf(actor === own ? other : actor);
      if (actor === own) this.noteHunt(name, value === 0);
      let key: MessageKey = 'pk.vendetta.done';
      if (value === 0) key = actor === own ? 'social.vendetta.youDeclared' : 'social.vendetta.onYou';
      this.notice(t(key, { name }));
    }
  }

  /** A vendetta of ours on `name` began (`on`) or ended. */
  private noteHunt(name: string, on: boolean): void {
    this.hunted = this.hunted.filter((h) => h.name !== name && h.until > performance.now());
    if (on && name) this.hunted.push({ name, until: performance.now() + VENDETTA_MS });
  }

  private onDuel(code: number, actor: number, other: number, own: number, zone: ZoneLink): void {
    const name = zone.nameOf(actor === own ? other : actor);
    if (code === 0) {
      if (other === own) {
        this.offerUntil = performance.now() + DUEL_OFFER_MS;
        this.duelOfferS.value = DUEL_OFFER_MS / 1000;
        this.duelOffer.value = { slot: actor, name };
        this.system(t('social.duel.offerFrom', { name }));
      } else {
        this.notice(t('social.duel.youOffered', { name }));
      }
      return;
    }
    this.duelOffer.value = null;
    if (code === 4) this.notice(t(actor === own ? 'social.duel.youWon' : 'social.duel.youLost', { name }));
    else this.notice(duelLine(code));
  }

  /** A toast that also stays in the chat log. */
  /** A blow in PK at `name` that the level floor stops (mmo.md §15.2). */
  tooLow(name: string): void {
    this.notice(t('pk.belowLevel', { name }));
  }

  private notice(line: string): void {
    showToast(line, '', 3);
    this.system(line);
  }
}

/** `ZoneEventKind` codes of the PK events. */
/** "<name> (level N) has come online". */
function onlineLine(name: string, level: string): string {
  return t('social.chat.online', { name, level: Number(level) || 0 });
}

export const ZEV = { pkMode: 37, refused: 38, pkKill: 39, duel: 40, vendetta: 41 } as const;

/** A party member as the Details card's person. */
export function memberPerson(m: SocialMember): Person {
  return {
    characterId: m.characterId,
    name: m.name,
    level: m.level,
    class: m.class ?? '',
    zoneKey: m.zoneKey ?? '',
    online: m.online,
  };
}
