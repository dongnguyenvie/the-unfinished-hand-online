// The quest state of the open zone (mmo.md §12): the active slots (`OwnerState`), the done and open quest sets
// (`Journal`), the open dialogue, and what they point the player to: the next giver, the places and folk of the
// current objectives, the tutorial prompt. Panels read the signals; the zone session calls the `on…` methods when the
// server sends something and `frame` every frame, which allocates nothing.
import { content, story } from '@repo/contract';
import {
  BOARD_SLOTS,
  JOURNAL_PAGE_WORDS,
  JOURNAL_SET_WORDS,
  JOURNAL_WAYS_WORDS,
  NOTEBOOK_PAGES,
  QUEST_SLOTS,
  ZONE_BOUNTY_WORDS,
  ZONE_OWNER,
  ZONE_QUEST_WORDS,
  type ZoneAction,
} from '@repo/engine';
import { batch, signal } from '@preact/signals';

import { t, type MessageKey } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { showToast } from '../world/hud-store';
import { NO_BOOK, readBook, rewardOf, type Book } from './book';
import { Cutscene } from './cutscene';
import { pickNpc } from './npc-pick';
import { cueKey, HINTS, SeenHints } from './quest-hints';
import { registerRewardSummary } from './register-text';
import type { Mending, StorySeen } from './story-props';
import {
  areaName,
  bountyReward,
  npcName,
  questTitle,
  rewardLines,
  type XpRule,
  text,
  type Objective,
  type Quest,
} from './story-text';

/** `quest_code` of a `Quest` zone event (rb_sim_world::zone::systems::quests). */
const CODE = {
  accepted: 0,
  ready: 3,
  done: 4,
  failed: 5,
  abandoned: 6,
  refused: 7,
  offer: 8,
  cue: 9,
  title: 13,
  puzzle: 20,
  page: 26,
  register: 31,
  achievement: 32,
} as const;

/** Refusal reasons (`refused` of the same module), by their number. */
const REFUSED: readonly MessageKey[] = [
  'quest.refused.unknown',
  'quest.refused.far',
  'quest.refused.requirements',
  'quest.refused.done',
  'quest.refused.cooldown',
  'quest.refused.full',
  'quest.refused.party',
  'quest.refused.notReady',
  'quest.refused.bagFull',
  'quest.refused.active',
  'quest.refused.notOffered',
];

const NO_QUEST = 0xffff;
const CLOSED = 0xffffffff;
const NONE16 = 0xffff;
/** `dialogue::TALK_RANGE`: the server refuses a talk or a choice from farther off. */
export const TALK_RANGE = 4;
/** `quests::USE_RANGE`, for a puzzle's elements. */
const USE_RANGE = 3;
/** `NpcRole` indices (content-ids `NPC_ROLE`) whose talk offers a counter of its own. */
export const SERVICE_ROLES: readonly number[] = [0, 1, 3, 4, 5, 6, 7];

export interface ActiveQuest {
  quest: number;
  stage: number;
  ready: boolean;
  /** Bit `i`: objective `i` of the stage is done. */
  done: number;
  counters: readonly number[];
}

/** How an NPC is marked: nothing, a quest to give, a quest waiting for them. */
export const NPC_MARK = { none: 0, offer: 1, waiting: 2 } as const;
/** Folk this close stand on one spot: a click or E reaches the one with a quest, the window lists the rest. */
const STACKED = 0.8;

/** A companion is no one to talk to by the prompt (a click on them still talks, when they have a dialogue). */
const isAlly = (def: number): boolean => !!story.NPCS[def]?.ally;

/** A dialogue window: who is speaking, the server's node, and a quest held out for the player's yes. */
export interface Talk {
  /** The NPC's content id. */
  npc: number;
  /** Its wire id, -1 for a dialogue a quest started. */
  slot: number;
  node: { dialogue: number; node: number; choices: number } | null;
  offer: number;
  /** The others standing on the same spot. */
  others: readonly { slot: number; npc: number }[];
  /** The bounty board is being read. */
  board?: boolean;
}

/** A bounty the board offers or the hero holds, as the board filled it in. */
export interface Bounty {
  /** The offer slot (`BOARD_SLOTS` on a held one). */
  slot: number;
  quest: number;
  /** A monster, a material or a place, by the bounty's kind. */
  target: number;
  need: number;
  xp: number;
  gold: number;
}

/** A place or person the map, the minimap and the guide arrow point to. */
export interface Mark {
  quest: number;
  x: number;
  z: number;
  /** The area's radius, 0 for a person or a thing. */
  r: number;
  /** The NPC's content id, or -1: its live position wins over the area's. */
  npc: number;
  label: string;
  /** The story zone it stands in (`story.ZONE_CELLS` index). */
  zone: number;
}

/** Something E does where the hero stands. */
export interface QuestUse {
  x: number;
  z: number;
  r: number;
  object: number;
  element: number;
  label: string;
}

export interface Prompt {
  key: string;
  line: string;
  /** True for a thing to use (an object, an element), false for a person to talk to: the touch button's picture. */
  use: boolean;
}

export interface Hint {
  id: string;
  line: MessageKey;
  points: string | undefined;
  /** The line and the pointer in touch mode. */
  touch: MessageKey;
  touchPoints: string | undefined;
  /** The lines while the camera keeps north up (camera-view.ts), when they differ. */
  locked: MessageKey | undefined;
  touchLocked: MessageKey | undefined;
  index: number;
  total: number;
}

/** An NPC in view: the zone session fills the pool, `frame` reads it. */
export interface NpcSeen {
  slot: number;
  def: number;
  x: number;
  z: number;
}

export interface QuestZone {
  send(action: ZoneAction): void;
  /** Opens the counter (shop, market, sage) of the NPC in wire slot `slot`; true when there is one. */
  openNpc(slot: number): boolean;
  /** Puts away the open sheet: a dialogue takes its place. */
  closePanels(): void;
}

const sameSet = (a: ReadonlySet<number>, b: ReadonlySet<number>): boolean =>
  a.size === b.size && [...a].every((v) => b.has(v));

function readSet(words: Uint32Array, from: number, count = JOURNAL_SET_WORDS): Set<number> {
  const out = new Set<number>();
  for (let i = 0; i < count; i++) {
    const w = words[from + i] ?? 0;
    for (let b = 0; w !== 0 && b < 32; b++) if ((w >>> b) & 1) out.add(i * 32 + b);
  }
  return out;
}

function readBounties(words: Uint32Array, from: number, count: number): Bounty[] {
  const out: Bounty[] = [];
  for (let i = 0; i < count; i++) {
    const at = from + i * ZONE_BOUNTY_WORDS;
    const head = words[at] ?? 0;
    const need = words[at + 1] ?? 0;
    out.push({
      slot: head & 0xff,
      quest: head >>> 16,
      target: need & 0xffff,
      need: need >>> 16,
      xp: words[at + 2] ?? 0,
      gold: words[at + 3] ?? 0,
    });
  }
  return out;
}

const QUEST_KEYS: readonly string[] = content.QUEST_KEYS;
const questAt = (id: number): Quest | undefined => story.QUESTS[id];
const byKey = (a: number, b: number): number =>
  (content.QUEST_KEYS[a] ?? '').localeCompare(content.QUEST_KEYS[b] ?? '');
/** Main quests before side ones, each by key (the story's order). */
const mainFirst = (a: number, b: number): number =>
  Number(questAt(a)?.kind !== 'main') - Number(questAt(b)?.kind !== 'main') || byKey(a, b);
const hash = (s: string): number => {
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 0x01000193) >>> 0;
  return h >>> 0;
};

export interface RegisterState {
  boxCount: number;
  presentToday: boolean;
  minsLeft: number;
}

export class Quests {
  readonly active = signal<readonly ActiveQuest[]>([]);
  readonly done = signal<ReadonlySet<number>>(new Set());
  readonly open = signal<ReadonlySet<number>>(new Set());
  /** Torn pages found (issue #195): bit `notebook * NOTEBOOK_PAGES + page`. */
  readonly pages = signal<ReadonlySet<number>>(new Set());
  /** Attuned zones, by zone bit (`rb_sim_content::zone_bit`): their waystones can be travelled to (issue #239). */
  readonly ways = signal<ReadonlySet<number>>(new Set());
  /** The Register daily attendance state, updated from `Journal`. */
  readonly register = signal<RegisterState>({ boxCount: 0, presentToday: false, minsLeft: 10 });
  /** Active tab in `JournalPanel` so NPCs (Clerk Mottram) can open straight to `'register'`. */
  readonly journalTab = signal<string>('active');
  /** The achievements and the collection book (mmo.md §12.8), read by the panel alone. */
  readonly book = signal<Book>(NO_BOOK);
  readonly talk = signal<Talk | null>(null);
  readonly picked = signal(-1);
  readonly prompt = signal<Prompt | null>(null);
  readonly hint = signal<Hint | null>(null);
  readonly level = signal(1);
  readonly cutscene = new Cutscene();
  /** What the bounty board the hero stands at offers (empty away from a board). */
  readonly offers = signal<readonly Bounty[]>([]);
  /** The bounties held, by quest. A turned-in one stays until its quest is taken again. */
  readonly bounties = signal<ReadonlyMap<number, Bounty>>(new Map());
  /** Where the guide points and what the maps mark; rebuilt when the quests move. */
  readonly marks = signal<readonly Mark[]>([]);
  /** `NPC_MARK` per NPC content id, kept with the quests. */
  readonly npcMarks = new Uint8Array(story.NPCS.length);
  /** The folk in view, from the last `frame`. */
  private npcs: readonly NpcSeen[] = [];
  private npcCount = 0;
  /** The mark of the tracked quest the guide arrow follows. */
  goal: Mark | null = null;
  /** The quests' marks in other zones, in the same order (auto-walk takes a gate towards them). */
  away: readonly Mark[] = [];
  /** The marks again as a list the minimap reads every frame (rewritten in place). */
  readonly minimap: { x: number; z: number; r: number }[] = [];

  /** The class's content id and the content zone the hero stands in (-1: none known). */
  classId = -1;
  private zoneId = -1;
  private zone: QuestZone | null = null;
  private readonly slots = new Uint32Array(QUEST_SLOTS * ZONE_QUEST_WORDS);
  private seeded = false;
  private uses: QuestUse[] = [];
  private readonly seen: SeenHints;
  /** What the prompt shows: 0 nothing, 1 an object or element, 2 a talk; and which. */
  private promptKind = 0;
  private promptAt = -1;
  private nearNpc: NpcSeen | null = null;
  private nearUse: QuestUse | null = null;
  private readonly trackedKey: string;
  /** Runs `show` once the zone is on the screen: what a login gives may come under the loading screen. */
  whenSeen: (show: () => void) => void = (show) => show();

  constructor(
    readonly content: ContentText,
    readonly characterId: string,
    readonly heroName: string,
  ) {
    this.seen = new SeenHints(characterId);
    this.trackedKey = `mmo.tracked.${characterId}`;
    try {
      const key = localStorage.getItem(this.trackedKey);
      // `content` here is the constructor's text bundle, not the ids.
      if (key) this.picked.value = QUEST_KEYS.indexOf(key);
    } catch {
      // Storage is off: nothing is remembered.
    }
  }

  bind(zone: QuestZone, classKey: string, zoneKey: string): void {
    this.zone = zone;
    this.classId = (content.CLASS_KEYS as readonly string[]).indexOf(classKey);
    const cell = /^ow:(-?\d+):(-?\d+)$/.exec(zoneKey);
    // An overworld cell, else the jail (the one story zone with no cell), else none: a dungeon, a rift, an arena.
    this.zoneId = cell
      ? story.ZONE_CELLS.findIndex((at) => at?.[0] === Number(cell[1]) && at[1] === Number(cell[2]))
      : zoneKey === 'jail'
        ? story.ZONE_CELLS.indexOf(null)
        : -1;
    this.seeded = false;
    this.talk.value = null;
    this.prompt.value = null;
    this.promptKind = 0;
  }

  dispose(): void {
    this.zone = null;
    this.cutscene.skip();
    this.uses = [];
    this.minimap.length = 0;
    batch(() => {
      this.talk.value = null;
      this.prompt.value = null;
      this.hint.value = null;
    });
  }

  // ---- What the server sends ----------------------------------------------------------------------

  /** The quest slots of the owner state. Allocates only when a slot changed. */
  onOwner(words: Uint32Array): void {
    const level = Math.max(1, words[ZONE_OWNER.LEVEL] ?? 1);
    const levelled = level !== this.level.peek();
    let changed = !this.seeded;
    for (let i = 0; i < this.slots.length; i++) {
      const w = words[ZONE_OWNER.QUESTS + i] ?? 0;
      if (this.slots[i] !== w) {
        this.slots[i] = w;
        changed = true;
      }
    }
    if (!changed && !levelled) return;
    this.seeded = true;
    this.level.value = level;
    if (changed) {
      const active: ActiveQuest[] = [];
      for (let s = 0; s < QUEST_SLOTS; s++) {
        const at = s * ZONE_QUEST_WORDS;
        const head = this.slots[at] ?? 0;
        const quest = head & 0xffff;
        if (quest === NO_QUEST || !questAt(quest)) continue;
        const a = this.slots[at + 2] ?? 0;
        const b = this.slots[at + 3] ?? 0;
        active.push({
          quest,
          stage: (head >>> 16) & 0xff,
          ready: head >>> 24 === 1,
          done: this.slots[at + 1] ?? 0,
          counters: [a & 0xffff, a >>> 16, b & 0xffff, b >>> 16],
        });
      }
      this.active.value = active;
    }
    this.refresh();
  }

  onJournal(words: Uint32Array): void {
    const done = readSet(words, 1);
    const open = readSet(words, 1 + JOURNAL_SET_WORDS);
    const at = 1 + 2 * JOURNAL_SET_WORDS;
    const offers = readBounties(words, at + 2, words[at] ?? 0);
    const held = readBounties(words, at + 2 + BOARD_SLOTS * ZONE_BOUNTY_WORDS, words[at + 1] ?? 0);
    const pagesAt = at + 2 + (BOARD_SLOTS + QUEST_SLOTS) * ZONE_BOUNTY_WORDS;
    const pages = readSet(words, pagesAt, JOURNAL_PAGE_WORDS);
    const ways = readSet(words, pagesAt + JOURNAL_PAGE_WORDS, JOURNAL_WAYS_WORDS);
    const regWord = words[pagesAt + JOURNAL_PAGE_WORDS + JOURNAL_WAYS_WORDS] ?? 0;
    const regNext: RegisterState = {
      boxCount: regWord & 0xffff,
      presentToday: ((regWord >>> 16) & 1) !== 0,
      minsLeft: regWord >>> 24,
    };
    const regCur = this.register.peek();
    if (
      regCur.boxCount !== regNext.boxCount ||
      regCur.presentToday !== regNext.presentToday ||
      regCur.minsLeft !== regNext.minsLeft
    ) {
      this.register.value = regNext;
    }
    if (!sameSet(ways, this.ways.peek())) this.ways.value = ways;
    if (!sameSet(pages, this.pages.peek())) this.pages.value = pages;
    this.offers.value = offers;
    if (held.length > 0) {
      const next = new Map(this.bounties.peek());
      for (const b of held) next.set(b.quest, b);
      this.bounties.value = next;
    }
    if (sameSet(done, this.done.peek()) && sameSet(open, this.open.peek())) return;
    batch(() => {
      this.done.value = done;
      this.open.value = open;
    });
    this.refresh();
  }

  onBook(words: Uint32Array): void {
    this.book.value = readBook(words);
  }

  onDialogue(npcWire: number, node: number, choices: number): void {
    const talk = this.talk.peek();
    if (node === CLOSED) {
      if (!talk?.node) return;
      // A closing choice that offers a quest leaves the window up for the answer.
      this.talk.value = talk.offer >= 0 ? { ...talk, node: null } : null;
      return;
    }
    const dialogue = node >>> 8;
    const at = node & 0xff;
    const row = story.DIALOGUES[dialogue]?.[at];
    if (!row) return;
    const slot = npcWire === NONE16 ? -1 : npcWire;
    const npc = talk && talk.slot === slot && slot >= 0 ? talk.npc : this.npcOfDialogue(dialogue, row.speaker);
    const others = talk && talk.slot === slot ? talk.others : [];
    this.talk.value = { npc, slot, node: { dialogue, node: at, choices }, offer: talk?.offer ?? -1, others };
  }

  private npcOfDialogue(dialogue: number, speaker: number): number {
    if (speaker >= 0) return speaker;
    return story.NPCS.findIndex((n) => n.dialogue === dialogue);
  }

  /** A `Quest` zone event of this avatar: `a` the stage or step, `b` a detail, `flags` a refusal. */
  onEvent(code: number, quest: number, a: number, b: number, flags: number, xp: XpRule): void {
    const q = questAt(quest);
    const title = q ? questTitle(this.content, quest) : '';
    switch (code) {
      // `detail` is the cue id; a cue with beats is a cutscene, the rest are hints and sounds.
      case CODE.cue:
        this.cutscene.play(b);
        break;
      case CODE.accepted:
        if (q?.kind === 'main') this.track(quest);
        showToast(t('quest.toast.accepted'), title, 3);
        break;
      case CODE.ready:
        if (q && q.turnIn >= 0) {
          showToast(t('quest.toast.ready', { name: npcName(this.content, q.turnIn) }), title, 3.5);
        }
        break;
      case CODE.done: {
        const bounty = this.bounties.peek().get(quest);
        const lines =
          q?.bounty && bounty ? bountyReward(bounty) : q ? rewardLines(this.content, q, xp).join(' · ') : '';
        showToast(t('quest.toast.done', { title }), lines, 5);
        if (this.picked.peek() === quest) this.picked.value = -1;
        break;
      }
      case CODE.failed:
        showToast(t('quest.toast.failed'), title, 4);
        break;
      case CODE.abandoned:
        showToast(t('quest.toast.abandoned'), title, 3);
        break;
      case CODE.refused:
        showToast(t(REFUSED[flags] ?? 'quest.refused.unknown'), title, 3);
        break;
      case CODE.offer: {
        const talk = this.talk.peek();
        if (!q) break;
        if (talk) this.talk.value = { ...talk, offer: quest };
        else this.talk.value = { npc: q.giverNpc, slot: -1, node: null, offer: quest, others: [] };
        break;
      }
      case CODE.title:
        showToast(
          t('quest.toast.title', { name: text(this.content, `title.${content.TITLE_KEYS[b] ?? ''}.name`) }),
          '',
          4,
        );
        break;
      // `quest` is the achievement's row, `a` how many more achievements and pages came with it.
      case CODE.achievement: {
        const key = content.ACHIEVEMENT_KEYS[quest] ?? '';
        const lines = rewardOf(this.content, quest);
        if (a > 0) lines.push(t('book.toast.more', { count: a }));
        const name = t('book.toast', { name: text(this.content, `achievement.${key}.name`) });
        this.whenSeen(() => showToast(name, lines.join(' · '), 5));
        break;
      }
      case CODE.register: {
        const sheet = a === 0 ? story.REGISTER.firstSheet : story.REGISTER.repeatSheet;
        const box = sheet[quest];
        const reward = box ? registerRewardSummary(this.content, box.rewards, this.level.peek()) : '';
        showToast(t('register.toast', { box: quest + 1 }), reward, 5);
        break;
      }
      // `quest` is the notebook row, `a` the page, `b` 1 when it completed the notebook.
      case CODE.page: {
        const key = content.NOTEBOOK_KEYS[quest] ?? '';
        const page = content.NOTEBOOK_INFO[quest]?.pages[a] ?? '';
        const next = new Set(this.pages.peek());
        next.add(quest * NOTEBOOK_PAGES + a);
        this.pages.value = next;
        showToast(
          t(b === 1 ? 'notebook.toast.full' : 'notebook.toast.page', {
            name: text(this.content, `notebook.${key}.name`),
          }),
          text(this.content, `notebook.${key}.page.${page}`),
          b === 1 ? 6 : 5,
        );
        break;
      }
      case CODE.puzzle:
        showToast(t(b === 1 ? 'quest.toast.puzzleRight' : 'quest.toast.puzzleWrong', { n: a }), title, 2);
        break;
    }
  }

  // ---- What the player does ------------------------------------------------------------------------

  /** The folk standing on the spot of wire slot `slot`, the one with the most to say first. */
  private spotOf(slot: number): NpcSeen[] {
    const seen = this.npcs.slice(0, this.npcCount);
    const at = seen.find((n) => n.slot === slot);
    if (!at) return [];
    return seen
      .filter((n) => n.def >= 0 && Math.hypot(n.x - at.x, n.z - at.z) <= STACKED)
      .sort((a, b) => (this.npcMarks[b.def] ?? 0) - (this.npcMarks[a.def] ?? 0) || Number(b === at) - Number(a === at));
  }

  /** A click on, or E beside, the figure in wire slot `slot`, `distance` away: talks to whoever there has a quest. */
  talkAt(slot: number, npc: number, distance: number): void {
    const first = this.spotOf(slot)[0];
    if (first) this.talkTo(first.slot, first.def, distance);
    else this.talkTo(slot, npc, distance);
  }

  /** Talks to the NPC in wire slot `slot`, `distance` away. */
  talkTo(slot: number, npc: number, distance: number): void {
    const zone = this.zone;
    if (!zone || npc < 0) return;
    // A companion with nothing to say is not a window to open.
    if (story.NPCS[npc]?.ally && (story.NPCS[npc]?.dialogue ?? -1) < 0) return;
    if (distance > TALK_RANGE) {
      showToast(t('quest.tooFar', { name: npcName(this.content, npc) }), '', 2.5);
      return;
    }
    zone.send({ kind: 'interact', entity: slot });
    zone.closePanels();
    const row = story.NPCS[npc];
    const role = content.NPC_ROLE[npc] ?? -1;
    // A counter with nothing to say and no quest of its own opens at once.
    const others = this.spotOf(slot).flatMap((n) => (n.slot === slot ? [] : [{ slot: n.slot, npc: n.def }]));
    const quiet = row !== undefined && row.dialogue < 0 && this.questsAt(npc).length === 0;
    if (quiet && others.length === 0 && SERVICE_ROLES.includes(role) && zone.openNpc(slot)) return;
    const talk = this.talk.peek();
    if (talk?.node && talk.slot !== slot) zone.send({ kind: 'closeDialogue' });
    this.talk.value = { npc, slot, node: null, offer: -1, others };
  }

  /** The quests NPC `npc` can take or hand over outside its dialogue lines. */
  questsAt(npc: number): readonly { quest: number; ready: boolean }[] {
    const out: { quest: number; ready: boolean }[] = [];
    for (const a of this.active.value) {
      if (a.ready && questAt(a.quest)?.turnIn === npc) out.push({ quest: a.quest, ready: true });
    }
    for (const id of this.open.value) {
      const q = questAt(id);
      if (q && !q.offered && q.giver === 'npc' && q.giverNpc === npc) out.push({ quest: id, ready: false });
    }
    return out;
  }

  choose(choice: number): void {
    const talk = this.talk.peek();
    if (!talk?.node) return;
    const row = story.DIALOGUES[talk.node.dialogue]?.[talk.node.node];
    const offer = row?.choices[choice]?.offer ?? -1;
    if (offer >= 0) this.talk.value = { ...talk, offer };
    this.zone?.send({ kind: 'choose', node: talk.node.node, choice });
  }

  /** What of the story decides the objects standing in Hearthmere (story-props.ts). Reads the signals. */
  storySeen(mended: Mending): StorySeen {
    const done = this.done.value;
    const active = this.active.value;
    const playing = this.cutscene.now.value;
    const cue = playing ? (content.CUE_KEYS[playing.cue] ?? '') : '';
    const idOf = (q: content.QuestKey): number => (content.QUEST_KEYS as readonly string[]).indexOf(q);
    const areaOf = (a: content.AreaKey): number => (content.AREA_KEYS as readonly string[]).indexOf(a);
    const slotOf = (q: content.QuestKey): ActiveQuest | undefined => active.find((a) => a.quest === idOf(q));
    // The mend: told by its cutscene, and by the robe stage that follows it (named after the studio).
    const mend = slotOf('m2_09_the_mending');
    const robes = mend ? (story.QUESTS[mend.quest]?.stages[mend.stage]?.objectives[0]?.area ?? -1) : -1;
    const line =
      cue === 'mend_ink' || robes === areaOf('scriptorium')
        ? 1
        : cue === 'mend_beside' || robes === areaOf('tracing_loft')
          ? 2
          : cue === 'mend_wipe' || robes === areaOf('slate_yard')
            ? 3
            : 0;
    if (line) mended.set(line);
    const past = (q: content.QuestKey, area: content.AreaKey): boolean => {
      if (done.has(idOf(q))) return true;
      const slot = slotOf(q);
      const stages = slot ? story.QUESTS[slot.quest]?.stages : undefined;
      const at = stages?.findIndex((s) => s.objectives.some((o) => o.area === areaOf(area))) ?? -1;
      return !!slot && at >= 0 && slot.stage > at;
    };
    return {
      done: (q) => done.has(idOf(q)),
      started: (q) => done.has(idOf(q)) || slotOf(q) !== undefined,
      past,
      cue,
      mended: mended.line,
    };
  }

  /** Opens or leaves the bounty board in the dialogue window. */
  readBoard(on: boolean): void {
    const talk = this.talk.peek();
    if (talk) this.talk.value = { ...talk, board: on };
  }

  /** Takes the board's offer `slot`. */
  takeBounty(slot: number): void {
    this.zone?.send({ kind: 'boardTake', slot });
  }

  /** Holds quest `quest` out for the player's yes or no. */
  offer(quest: number): void {
    const talk = this.talk.peek();
    if (talk) this.talk.value = { ...talk, offer: quest };
  }

  accept(quest: number): void {
    this.zone?.send({ kind: 'quest', op: 0, quest, pick: 0 });
    this.answered();
  }

  decline(): void {
    this.answered();
  }

  private answered(): void {
    const talk = this.talk.peek();
    if (!talk) return;
    this.talk.value = talk.node ? { ...talk, offer: -1 } : null;
  }

  turnIn(quest: number, pick: number): void {
    this.zone?.send({ kind: 'quest', op: 2, quest, pick });
  }

  abandon(quest: number): void {
    this.zone?.send({ kind: 'quest', op: 1, quest, pick: 0 });
  }

  closeTalk(): void {
    const talk = this.talk.peek();
    if (!talk) return;
    if (talk.node) this.zone?.send({ kind: 'closeDialogue' });
    this.talk.value = null;
  }

  openCounter(): void {
    const talk = this.talk.peek();
    if (!talk || talk.slot < 0) return;
    const slot = talk.slot;
    this.closeTalk();
    this.zone?.openNpc(slot);
  }

  /** E: uses the thing or talks to the person the prompt names. True when there was one. */
  interact(hx: number, hz: number): boolean {
    if (this.promptKind === 1 && this.nearUse) {
      this.zone?.send({ kind: 'useObject', object: this.nearUse.object, element: this.nearUse.element });
      return true;
    }
    const n = this.nearNpc;
    if (this.promptKind === 2 && n) {
      this.talkAt(n.slot, n.def, Math.hypot(n.x - hx, n.z - hz));
      return true;
    }
    return false;
  }

  /**
   * The quest use a click or a tap at world (x, z) means (issue 122): the one whose spot is nearest within `reach` of
   * the point plus the spot's own range when `widen`, else within `reach` or the spot's ring (the ring drawn on the
   * ground), whichever is larger; or null. Input rate. A board or a book stands a step behind its spot, so a click on
   * the prop passes the prop's place and `widen`; a click on the ground passes a small reach.
   */
  useAt(x: number, z: number, reach: number, widen: boolean): QuestUse | null {
    let best: QuestUse | null = null;
    let bestD = Infinity;
    for (const u of this.uses) {
      const d = Math.hypot(u.x - x, u.z - z);
      if (d <= (widen ? reach + u.r : Math.max(reach, u.r)) && d < bestD) {
        bestD = d;
        best = u;
      }
    }
    return best;
  }

  /**
   * Whether `u` is still something the quests ask for (a walk to it may outlive it). By value: the list is built anew
   * on every quest refresh, so the object a walk began with is not in it any more.
   */
  stillWanted(u: QuestUse): boolean {
    for (const w of this.uses) {
      if (w.object === u.object && w.element === u.element && w.x === u.x && w.z === u.z) return true;
    }
    return false;
  }

  /** Uses `u` now, as E would where it stands. */
  useNow(u: QuestUse): void {
    this.zone?.send({ kind: 'useObject', object: u.object, element: u.element });
  }

  track(quest: number): void {
    this.picked.value = quest;
    try {
      localStorage.setItem(this.trackedKey, content.QUEST_KEYS[quest] ?? '');
    } catch {
      // Storage is off: nothing is remembered.
    }
    this.refresh();
  }

  dismissHint(): void {
    const h = this.hint.peek();
    if (!h) return;
    this.seen.add(h.id);
    this.refresh();
  }

  // ---- What it adds up to --------------------------------------------------------------------------

  /** Where auto-walk goes for `quest`: its first mark in this zone, else its first in another; null when none. */
  targetOf(quest: number): Mark | null {
    return this.marks.peek().find((m) => m.quest === quest) ?? this.away.find((m) => m.quest === quest) ?? null;
  }

  /** The quest the tracker leads with: the player's pick, else the main story's, else any. */
  trackedQuest(): ActiveQuest | null {
    const active = this.active.value;
    return (
      active.find((a) => a.quest === this.picked.value) ??
      active.find((a) => questAt(a.quest)?.kind === 'main') ??
      active.find((a) => questAt(a.quest)?.chapter !== -1) ??
      active[0] ??
      null
    );
  }

  /** The story quests of chapter `chapter` this class plays, in their order: main quests, then side ones. */
  chapterQuests(chapter: number): number[] {
    const out: number[] = [];
    story.QUESTS.forEach((q, id) => {
      if (q.chapter === chapter && (q.classId < 0 || q.classId === this.classId)) out.push(id);
    });
    return out.sort(mainFirst);
  }

  /** The first chapter with a quest still to do, or the last one with quests. */
  currentChapter(): number {
    const order = story.CHAPTER_NUMBERS.map((n, id) => [n, id] as const).sort((a, b) => a[0] - b[0]);
    let last = -1;
    for (const [, id] of order) {
      const list = this.chapterQuests(id);
      if (list.length === 0) continue;
      if (list.some((q) => !this.done.value.has(q))) return id;
      last = id;
    }
    return last;
  }

  /** The story step to go and fetch when no story quest is being worked on, or -1. */
  nextStory(): number {
    const chapter = this.currentChapter();
    if (chapter < 0) return -1;
    const active = this.active.value;
    const list = this.chapterQuests(chapter);
    if (list.some((id) => active.some((a) => a.quest === id))) return -1;
    const left = list.filter((id) => !this.done.value.has(id));
    return left.find((id) => this.open.value.has(id)) ?? left[0] ?? -1;
  }

  /** Where to go for the next story step, in words. */
  nextLine(id: number): string {
    const q = questAt(id);
    if (!q) return '';
    if (!this.open.value.has(id)) {
      if (this.level.value < q.levelReq) return t('quest.next.locked', { level: q.levelReq });
      const [from, to] = q.hours;
      if (from !== undefined && to !== undefined) return t('quest.next.hours', { from, to });
      return t('quest.next.wait');
    }
    if (q.giver === 'npc') return t('quest.next.talk', { name: npcName(this.content, q.giverNpc) });
    if (q.giver === 'area' && q.giverArea >= 0)
      return t('quest.next.go', { place: areaName(this.content, q.giverArea) });
    return t('quest.next.wait');
  }

  /**
   * Whether a mark is in the zone the hero is in. In a zone no story zone names (a dungeon, a rift) none is: an
   * overworld mark's x, z mean nothing on that ground, so the map, the minimap and the guide arrow leave it out.
   */
  private here(m: Mark): boolean {
    return this.zoneId >= 0 && m.zone === this.zoneId;
  }

  private npcMark(quest: number, npc: number, label: string): Mark | null {
    const row = story.NPCS[npc];
    const area = story.AREAS[row?.area ?? -1];
    if (!row || !area?.placed) return null;
    return { quest, x: area.x + (row.at[0] ?? 0), z: area.z + (row.at[1] ?? 0), r: 0, npc, label, zone: area.zone };
  }

  private areaMark(quest: number, area: number, label: string): Mark | null {
    const a = story.AREAS[area];
    if (!a?.placed) return null;
    return { quest, x: a.x, z: a.z, r: a.r, npc: -1, label, zone: a.zone };
  }

  private objectiveMarks(quest: number, o: Objective, marks: Mark[], uses: QuestUse[]): void {
    const push = (m: Mark | null): void => {
      if (m) marks.push(m);
    };
    const name = o.npc >= 0 ? npcName(this.content, o.npc) : '';
    // A kill or collect that counts anywhere is still marked where the stage puts its foes (`near`).
    const area = o.area >= 0 ? o.area : o.near;
    const place = area >= 0 ? areaName(this.content, area) : '';
    // Someone the quest stood up is where it put them, not at home.
    const person = (): Mark | null => {
      if (o.spawn < 0) return this.npcMark(quest, o.npc, name);
      const m = this.areaMark(quest, o.spawn, name);
      return m && { ...m, r: 0, npc: o.npc };
    };
    if (o.kind === 'talk' || o.kind === 'deliver') {
      push(person());
      return;
    }
    if (o.kind === 'puzzle') {
      const puzzle = story.PUZZLES[o.puzzle];
      const at = puzzle ? story.AREAS[puzzle.area] : undefined;
      if (!puzzle || !at?.placed) return;
      puzzle.elements.forEach(([object, dx, dz], element) => {
        uses.push({
          x: at.x + dx,
          z: at.z + dz,
          r: USE_RANGE,
          object,
          element,
          label: t('quest.prompt.element', { object: t(`quest.object.${object}` as MessageKey), n: element + 1 }),
        });
      });
      push(this.areaMark(quest, puzzle.area, areaName(this.content, puzzle.area)));
      return;
    }
    if (area < 0) return;
    const mark = this.areaMark(quest, area, place);
    push(mark);
    if (o.kind === 'interact' && mark && this.here(mark)) {
      const label = t('quest.prompt.use', { object: t(`quest.object.${o.object}` as MessageKey) });
      uses.push({ x: mark.x, z: mark.z, r: mark.r, object: o.object, element: 0xff, label });
    }
    if (o.kind === 'escort') push(person());
  }

  /** Rebuilds the marks, the things E can use and the tutorial prompt. */
  private refresh(): void {
    const tracked = this.trackedQuest();
    const marks: Mark[] = [];
    const uses: QuestUse[] = [];
    // The tracked quest first: the guide arrow follows the first mark.
    const list = [...this.active.peek()].sort((a, b) => Number(b === tracked) - Number(a === tracked));
    for (const a of list) {
      const q = questAt(a.quest);
      if (!q) continue;
      if (a.ready) {
        const m = q.turnIn >= 0 ? this.npcMark(a.quest, q.turnIn, npcName(this.content, q.turnIn)) : null;
        if (m) marks.push(m);
        continue;
      }
      const stage = q.stages[a.stage];
      if (!stage) continue;
      const left = stage.objectives.map((o, i) => [o, i] as const).filter(([, i]) => ((a.done >> i) & 1) === 0);
      for (const [o] of stage.mode === 'in_order' ? left.slice(0, 1) : left) {
        this.objectiveMarks(a.quest, o, marks, uses);
      }
    }
    const next = this.nextStory();
    const q = next >= 0 ? questAt(next) : undefined;
    if (q && this.open.peek().has(next)) {
      const m =
        q.giver === 'npc'
          ? this.npcMark(next, q.giverNpc, npcName(this.content, q.giverNpc))
          : q.giver === 'area' && q.giverArea >= 0
            ? this.areaMark(next, q.giverArea, areaName(this.content, q.giverArea))
            : null;
      // The next story step leads the guide: side work waits its turn.
      if (m) marks.unshift(m);
    }
    this.uses = uses;
    this.markFolk();
    // Marks in another zone are kept apart: only auto-walk reads them, to take the gate towards them.
    const here = marks.filter((m) => this.here(m));
    this.away = marks.filter((m) => !this.here(m));
    this.goal = here[0] ?? null;
    this.minimap.length = 0;
    for (const m of here) this.minimap.push({ x: m.x, z: m.z, r: m.r });
    this.promptKind = 0;
    this.prompt.value = null;
    this.marks.value = here;
    this.hint.value = this.currentHint(list);
  }

  private markFolk(): void {
    this.npcMarks.fill(NPC_MARK.none);
    for (const id of this.open.peek()) {
      const q = questAt(id);
      if (q?.giver === 'npc' && q.giverNpc >= 0) this.npcMarks[q.giverNpc] = NPC_MARK.offer;
    }
    for (const a of this.active.peek()) {
      const q = questAt(a.quest);
      if (!q) continue;
      if (a.ready) {
        if (q.turnIn >= 0) this.npcMarks[q.turnIn] = NPC_MARK.waiting;
        continue;
      }
      q.stages[a.stage]?.objectives.forEach((o, i) => {
        if ((o.kind === 'talk' || o.kind === 'deliver') && ((a.done >> i) & 1) === 0) {
          this.npcMarks[o.npc] = NPC_MARK.waiting;
        }
      });
    }
  }

  private currentHint(active: readonly ActiveQuest[]): Hint | null {
    for (const a of active) {
      const stage = questAt(a.quest)?.stages[a.stage];
      if (!stage) continue;
      const cues = stage.cues.map(cueKey).filter((c) => HINTS[c]);
      for (let i = 0; i < cues.length; i++) {
        const cue = cues[i] as string;
        const id = `${content.QUEST_KEYS[a.quest] ?? ''}:${a.stage}:${cue}`;
        const hint = HINTS[cue];
        if (!hint || this.seen.has(id)) continue;
        return {
          id,
          line: hint.line,
          points: hint.points,
          touch: hint.touch,
          touchPoints: hint.touchPoints,
          locked: hint.locked,
          touchLocked: hint.touchLocked,
          index: i,
          total: cues.length,
        };
      }
    }
    return null;
  }

  /** What the hero is near: the prompt follows it, and a dialogue left behind closes. */
  frame(hx: number, hz: number, npcs: readonly NpcSeen[], count: number): void {
    this.npcs = npcs;
    this.npcCount = count;
    let use: QuestUse | null = null;
    let useAt = -1;
    let best = Infinity;
    for (let i = 0; i < this.uses.length; i++) {
      const u = this.uses[i] as QuestUse;
      const d = (u.x - hx) * (u.x - hx) + (u.z - hz) * (u.z - hz);
      if (d <= u.r * u.r && d < best) {
        best = d;
        use = u;
        useAt = i;
      }
    }
    // Who E and the touch Talk button name (npc-pick.ts): the one with a quest first, the one right beside next.
    const pick = pickNpc(hx, hz, npcs, count, this.npcMarks, isAlly, this.nearNpc?.slot ?? -1);
    const npc: NpcSeen | null = pick >= 0 ? (npcs[pick] as NpcSeen) : null;
    this.nearUse = use;
    this.nearNpc = npc;

    const talk = this.talk.peek();
    if (talk && talk.slot >= 0) {
      for (let i = 0; i < count; i++) {
        const n = npcs[i] as NpcSeen;
        if (n.slot === talk.slot && (n.x - hx) ** 2 + (n.z - hz) ** 2 > (TALK_RANGE + 0.5) ** 2) this.closeTalk();
      }
    }

    const kind = talk ? 0 : use ? 1 : npc ? 2 : 0;
    const at = kind === 1 ? useAt : kind === 2 && npc ? npc.slot : -1;
    if (kind === this.promptKind && at === this.promptAt) return;
    this.promptKind = kind;
    this.promptAt = at;
    // Only when what is near changes: the line may allocate.
    this.prompt.value =
      kind === 1 && use
        ? { key: 'E', line: use.label, use: true }
        : kind === 2 && npc
          ? { key: 'E', line: t('quest.prompt.talk', { name: npcName(this.content, npc.def) }), use: false }
          : null;
  }

  /** The seeded names of the hero's under-figure (dialogue slots, docs/story/quests/npc-chains.md). */
  slotsText(): { hero: string; under: string; trade: string } {
    const h = hash(this.characterId);
    return {
      hero: this.heroName,
      under: t(`quest.under.name.${h % 6}` as MessageKey),
      trade: t(`quest.under.trade.${(h >>> 8) % 6}` as MessageKey),
    };
  }

  /** For headless runs and the debug kit: what the panels hold now. */
  state(): object {
    const key = (id: number): string => content.QUEST_KEYS[id] ?? '';
    const talk = this.talk.peek();
    const tracked = this.trackedQuest();
    const next = this.nextStory();
    const playing = this.cutscene.now.peek();
    return {
      active: this.active.peek().map((a) => ({ ...a, key: key(a.quest) })),
      done: [...this.done.peek()].map(key),
      open: [...this.open.peek()].map(key),
      tracked: tracked ? key(tracked.quest) : null,
      next: next >= 0 ? key(next) : null,
      talk: talk && {
        npc: content.NPC_KEYS[talk.npc] ?? '',
        slot: talk.slot,
        node: talk.node,
        offer: talk.offer >= 0 ? key(talk.offer) : null,
      },
      marks: this.marks.peek(),
      prompt: this.prompt.peek(),
      hint: this.hint.peek()?.id ?? null,
      offers: this.offers.peek().map((b) => ({ ...b, key: key(b.quest) })),
      bounties: [...this.bounties.peek().values()].map((b) => ({
        ...b,
        key: key(b.quest),
        monster: content.MONSTER_KEYS[b.target] ?? '',
      })),
      cutscene: playing && { cue: content.CUE_KEYS[playing.cue] ?? '', index: playing.index },
    };
  }
}
