// The economy state of the open zone (mmo.md §9, §13; P29): the bag, worn gear, buy-back, vendor stock, material and
// gem counts, attributes and mastery ranks, decoded from the `OwnerGear` stream, and the calls that change them.
// `onGear` runs only when the server sent something new (never per frame), so decoding may allocate.
import { signal, batch, type ReadonlySignal } from '@preact/signals';
import { content } from '@repo/contract';
import {
  GEAR_CODEX_WORDS,
  GEAR_LOADOUTS,
  GEAR_RANKS,
  GEAR_SHEET,
  GEAR_TREE,
  ZONE_LOADOUT_WORDS,
  type ZoneAction,
} from '@repo/engine';

import { t } from '../../shared/i18n';
import { showToast } from '../world/hud-store';
import { NO_CHOICE, type BranchChoice } from './branch-rules';
import { COMPANION_GEAR } from './companion';
import { EconomyApi, economyErrorLine, type ListingView, type MailView } from './economy-api';
import { xpRule, type XpRule } from './story-text';

export const BAG_SLOTS = 33;
export const WORN_SLOTS = 11;
const WORN_AT = BAG_SLOTS;
const BUYBACK_AT = WORN_AT + WORN_SLOTS;
const BUYBACK_SLOTS = 12;
/** The story companion's gear slots (`SLOT_COMPANION`): its weapon and its relic. */
const COMPANION_AT = BUYBACK_AT + BUYBACK_SLOTS;
const SHOP_AT = 64;
const SHOP_SLOTS = 16;
/** The open trade table (`SLOT_TRADE_MINE`, `SLOT_TRADE_THEIRS`): what each side put on it, in offer order. */
const TRADE_MINE_AT = SHOP_AT + SHOP_SLOTS;
export const TRADE_SLOTS = 8;
const TRADE_THEIRS_AT = TRADE_MINE_AT + TRADE_SLOTS;
const ITEM_BYTES = 96;
const COUNT_AT = 5;
const MATERIALS = 64;
const GEMS = 64;
const ATTR_AT = COUNT_AT + MATERIALS + GEMS;
const POINTS_AT = ATTR_AT + 4;
const LEVEL_AT = POINTS_AT + 1;
const RANK_AT = LEVEL_AT + 1;
const BONUS_AT = RANK_AT + GEAR_RANKS;
const TREE_AT = BONUS_AT + 1;
const SHEET_AT = TREE_AT + GEAR_TREE;
const LOADOUT_AT = SHEET_AT + GEAR_SHEET;
const MEDITATION_AT = LOADOUT_AT + GEAR_LOADOUTS * ZONE_LOADOUT_WORDS;
const CODEX_AT = MEDITATION_AT + 3;
const BRANCHES_AT = CODEX_AT + GEAR_CODEX_WORDS;
/** The Sketch button's roster, a byte an entry (0xFF none). */
const ROSTER_AT = BRANCHES_AT + 2;

/** A saved loadout: the bar's skills (-1 empty) and how many worn items it remembers. */
export interface Loadout {
  saved: boolean;
  items: number;
  bar: readonly number[];
}

/** Meditation (`MMO_AFK_XP`): `allowed` false hides it. */
export interface Meditation {
  allowed: boolean;
  sitting: boolean;
  todayS: number;
  capS: number;
}
const NONE16 = 0xffff;

/** Indices of the sheet numbers (`rb_sim_netcode::zone::GearProgress::sheet`). */
export const SHEET = {
  weaponMin: 0,
  weaponMax: 1,
  mainMult: 2,
  critChance: 3,
  critMult: 4,
  attackSpeed: 5,
  cdr: 6,
  armor: 7,
  dodge: 8,
  block: 9,
  taken: 10,
  resist: 11,
  thorns: 12,
  lifeRegen: 13,
  moveSpeed: 14,
  goldFind: 15,
  magicFind: 16,
  xpMul: 17,
  maxLife: 18,
  maxResource: 19,
  xpToNext: 20,
  /** Might, grace, vigor, mind, with level and gear. */
  attrs: 21,
} as const;

/** `NpcRole` index order of content-ids `NPC_ROLE`. */
export const ROLE = {
  smith: 0,
  alchemist: 1,
  warden: 2,
  stash: 3,
  tinker: 4,
  sage: 5,
  jeweller: 6,
  clerk: 7,
} as const;

/** `ROLE` of each `SiteNpcRole` index, the roles a generated town's NPCs have. */
const SITE_ROLE: readonly number[] = [ROLE.alchemist, ROLE.warden, ROLE.smith, ROLE.stash, ROLE.tinker];

export const RARITY_CLASS = ['common', 'magic', 'rare', 'legendary', 'unique'] as const;
export const ATTR_KEYS = ['might', 'grace', 'vigor', 'mind'] as const;

export interface GearAffix {
  id: number;
  greater: boolean;
  value: number;
}

export interface GearItem {
  /** The bag, worn, buy-back or stock index the server uses. */
  slot: number;
  uid: string;
  flags: number;
  rarity: number;
  quality: number;
  upgrade: number;
  base: number;
  ilvl: number;
  durability: number;
  sockets: number;
  gems: readonly number[];
  affixes: readonly GearAffix[];
  aspect: number;
  /** The aspect's value, or a unique's power value, and how it reads (`ValueFormat`: pct, int, sec, num). */
  aspectValue: number;
  valueFormat: number;
  unique: number;
  price: number;
  repair: number;
  /** The affix slot the first reroll locked, -1 none, and how many rerolls the item took. */
  rerollSlot: number;
  rerollCount: number;
}

/** What the last upgrade at the smith did: the level before and after, or none yet. */
export interface ForgeNote {
  uid: string;
  before: number;
  after: number;
}

/** `CraftOp::Upgrade` in an `OpResult` event. */
const OP_UPGRADE = 0x0404;

/** The house a recipe asks for, as the house panel reads it. */
export interface HouseStanding {
  house: string;
  reputation: number;
}

/** The one sheet open over the zone; `tier`, `rift` and `ladder` are the endgame's (endgame-ui.tsx). */
export type Panel =
  | ''
  | 'bag'
  | 'character'
  | 'sage'
  | 'skills'
  | 'journal'
  | 'shop'
  | 'market'
  | 'tier'
  | 'rift'
  | 'ladder'
  | 'companion'
  | 'book';
export type ShopTab = 'buy' | 'sell' | 'craft';
export type MarketTab = 'browse' | 'sell' | 'mine' | 'mail';

export interface Counts {
  materials: readonly number[];
  gems: readonly number[];
}

const f32 = new Float32Array(1);
const u32 = new Uint32Array(f32.buffer);

/** Uuid text (hyphenated) to the four LE words the wire carries. */
export function uuidWords(id: string): [number, number, number, number] {
  const hex = id.replace(/-/g, '');
  const out: [number, number, number, number] = [0, 0, 0, 0];
  for (let w = 0; w < 4; w++) {
    let v = 0;
    for (let b = 3; b >= 0; b--) v = v * 256 + Number.parseInt(hex.slice((w * 4 + b) * 2, (w * 4 + b) * 2 + 2), 16);
    out[w] = v >>> 0;
  }
  return out;
}

/** A branch word of the gear block: `NO_BRANCH` (0xff) and an absent word are -1. */
const branchRow = (word: number | undefined): number => (word === undefined || word >= 0xff ? -1 : word);

function decodeItem(items: Uint8Array, slot: number): GearItem | null {
  const at = slot * ITEM_BYTES;
  if (at + ITEM_BYTES > items.length) return null;
  const flags = items[at] as number;
  if ((flags & 1) === 0) return null;
  const dv = new DataView(items.buffer, items.byteOffset + at, ITEM_BYTES);
  const affixes: GearAffix[] = [];
  const n = Math.min(4, dv.getUint8(18));
  for (let i = 0; i < n; i++) {
    const o = 32 + i * 10;
    const id = dv.getUint16(o, true);
    if (id === NONE16) continue;
    affixes.push({ id, greater: (dv.getUint8(o + 4) & 1) !== 0, value: dv.getFloat32(o + 6, true) });
  }
  const gems: number[] = [];
  const sockets = Math.min(3, dv.getUint8(17));
  for (let i = 0; i < sockets; i++) gems.push(dv.getUint16(72 + i * 2, true));
  let uid = '';
  for (let i = 0; i < 8; i++)
    uid += dv
      .getUint8(4 + i)
      .toString(16)
      .padStart(2, '0');
  return {
    slot,
    uid,
    flags,
    rarity: dv.getUint8(1),
    quality: dv.getUint8(2),
    upgrade: dv.getUint8(3),
    base: dv.getUint16(12, true),
    ilvl: dv.getUint16(14, true),
    durability: dv.getUint8(16),
    sockets,
    gems,
    affixes,
    aspect: (flags & 32) !== 0 ? dv.getUint16(20, true) : NONE16,
    aspectValue: dv.getFloat32(24, true),
    valueFormat: dv.getUint8(83),
    unique: (flags & 64) !== 0 ? dv.getUint16(28, true) : NONE16,
    price: dv.getUint32(84, true),
    repair: dv.getUint32(88, true),
    rerollSlot: dv.getUint8(19) === 0xff ? -1 : dv.getUint8(19),
    rerollCount: dv.getUint8(82),
  };
}

function range(items: Uint8Array, from: number, len: number): (GearItem | null)[] {
  const out: (GearItem | null)[] = [];
  for (let i = 0; i < len; i++) out.push(decodeItem(items, from + i));
  return out;
}

export interface EconomyZone {
  send(action: ZoneAction): void;
  /** The NPC's content id (`NPC_KEYS` index), -1 before its info came. */
  npcDef(slot: number): number;
  /** A generated site's NPC: its `SiteNpcRole` index (alchemist, warden, smith, stash, tinker); else -1. */
  siteRole(slot: number): number;
  npcName(slot: number): string;
}

export class Economy {
  readonly panel = signal<Panel>('');
  readonly bag = signal<readonly (GearItem | null)[]>([]);
  readonly worn = signal<readonly (GearItem | null)[]>([]);
  readonly buyback = signal<readonly (GearItem | null)[]>([]);
  /** The story companion's weapon and relic. */
  readonly companionGear = signal<readonly (GearItem | null)[]>([]);
  readonly stock = signal<readonly (GearItem | null)[]>([]);
  /** The items on the open trade table: ours and the partner's (empty when none is open). */
  readonly tradeMine = signal<readonly (GearItem | null)[]>([]);
  readonly tradeTheirs = signal<readonly (GearItem | null)[]>([]);
  readonly counts = signal<Counts>({ materials: [], gems: [] });
  readonly attrs = signal<readonly number[]>([0, 0, 0, 0]);
  readonly points = signal(0);
  readonly masteryLevel = signal(0);
  readonly ranks = signal<readonly number[]>([]);
  /** Rank per skill tree node, and the skill points beyond what the level earns. */
  readonly tree = signal<readonly number[]>([]);
  readonly bonusPoints = signal(0);
  /** The chosen class branches (`BRANCHES` rows). */
  readonly branches = signal<BranchChoice>(NO_CHOICE);
  /** The companions the Sketch button draws (`PET_KEYS` rows), -1 none. */
  readonly roster = signal<readonly number[]>([-1, -1, -1]);
  /** The character sheet's numbers, indexed by `SHEET`. */
  readonly sheet = signal<readonly number[]>([]);
  readonly loadouts = signal<readonly Loadout[]>([]);
  readonly meditation = signal<Meditation>({ allowed: false, sitting: false, todayS: 0, capS: 0 });
  /** The skills changed and the points came back for free; false again once a skill is learned. */
  readonly treeRefunded = signal(false);
  /** The hero dealt or took damage in the last few seconds: the server refuses a branch choice and a loadout now. */
  readonly inCombat = signal(false);
  private refundTold = false;
  /** The aspect codex (the Commonplace Book, mmo.md §13.6): learned `ASPECT_KEYS` rows, ascending. */
  readonly codex = signal<readonly number[]>([]);
  readonly level = signal(1);
  readonly xp = signal(0);
  /** The skill id of each bar slot, -1 empty. */
  readonly bar = signal<readonly number[]>([-1, -1, -1, -1, -1, -1]);
  /** The class's content key. */
  classKey = '';
  readonly gold = signal(0);
  readonly worldTier = signal(0);
  /** The bag or worn slot picked for the detail line, -1 none. */
  readonly picked = signal(-1);
  readonly npc = signal(-1);
  readonly role = signal(-1);
  readonly shopTab = signal<ShopTab>('buy');
  readonly marketTab = signal<MarketTab>('browse');
  readonly listings = signal<readonly ListingView[]>([]);
  readonly mail = signal<readonly MailView[]>([]);
  readonly busy = signal(false);
  readonly price = signal('');
  readonly sage = signal(false);
  readonly mailCount = signal(0);
  /** The last upgrade's outcome, shown at the forge until the item or the panel changes. */
  readonly forgeNote = signal<ForgeNote | null>(null);
  private upgrading: { uid: string; before: number } | null = null;
  /** The quests this character finished (the journal's set, wired at boot): a recipe of a chapter opens with the
   *  quest that sets the chapter's done flag (`CHAPTER_DONE_QUEST`). */
  storyDone: ReadonlySignal<ReadonlySet<number>> = signal(new Set<number>());
  /** This character's house and reputation (wired at boot), null with none, undefined while not read. */
  myHouse: ReadonlySignal<HouseStanding | null | undefined> = signal(undefined);
  /** Called when a smith opens, so the house and reputation are read again. */
  onSmith: () => void = () => {};

  /** The hero's `CLASS_KEYS` row: it decides which mastery boards the hero may spend on. */
  readonly classRow: number;
  private zone: EconomyZone | null = null;
  private seq = -1;

  constructor(
    private readonly api: EconomyApi,
    readonly characterId: string,
    readonly ownName: string,
    classKey: string,
  ) {
    this.classKey = classKey;
    this.classRow = (content.CLASS_KEYS as readonly string[]).indexOf(classKey);
  }

  bind(zone: EconomyZone): void {
    this.zone = zone;
    this.seq = -1;
  }

  dispose(): void {
    this.zone = null;
  }

  /** Called for every `zone-gear` message; the engine posts one only after the server changed something. */
  onGear(words: Uint32Array, items: Uint8Array): void {
    const touched = (words[1] ?? 0) | (words[2] ?? 0) | (words[3] ?? 0) | (words[4] ?? 0);
    const seq = words[0] ?? 0;
    if (seq === this.seq && touched === 0) return;
    this.seq = seq;
    const materials: number[] = [];
    const gems: number[] = [];
    for (let i = 0; i < MATERIALS; i++) materials.push(words[COUNT_AT + i] ?? 0);
    for (let i = 0; i < GEMS; i++) gems.push(words[COUNT_AT + MATERIALS + i] ?? 0);
    const attrs: number[] = [];
    for (let i = 0; i < 4; i++) attrs.push(words[ATTR_AT + i] ?? 0);
    const ranks: number[] = [];
    for (let i = 0; i < content.MASTERY_NODE_INFO.length; i++) ranks.push(words[RANK_AT + i] ?? 0);
    const tree: number[] = [];
    for (let i = 0; i < GEAR_TREE; i++) tree.push(words[TREE_AT + i] ?? 0);
    const sheet: number[] = [];
    for (let i = 0; i < GEAR_SHEET; i++) sheet.push(f32Of(words[SHEET_AT + i] ?? 0));
    const loadouts: Loadout[] = [];
    for (let i = 0; i < GEAR_LOADOUTS; i++) {
      const at = LOADOUT_AT + i * ZONE_LOADOUT_WORDS;
      const bar: number[] = [];
      for (let k = 2; k < ZONE_LOADOUT_WORDS; k++) {
        const skill = words[at + k] ?? 0xffff;
        bar.push(skill === 0xffff ? -1 : skill);
      }
      loadouts.push({ saved: words[at] === 1, items: words[at + 1] ?? 0, bar });
    }
    const flags = words[MEDITATION_AT] ?? 0;
    const meditation: Meditation = {
      allowed: (flags & 1) !== 0,
      sitting: (flags & 2) !== 0,
      todayS: words[MEDITATION_AT + 1] ?? 0,
      capS: words[MEDITATION_AT + 2] ?? 0,
    };
    // A spare bit of the meditation byte (`meditation_flags::TREE_REFUNDED`).
    const treeRefunded = (flags & 4) !== 0;
    // Another spare bit (`meditation_flags::IN_COMBAT`).
    const inCombat = (flags & 8) !== 0;
    if (treeRefunded && !this.refundTold) {
      this.refundTold = true;
      showToast(t('skills.respec.free'), '', 7);
    }
    const codex: number[] = [];
    for (let k = 0; k < GEAR_CODEX_WORDS; k++) {
      const bits = words[CODEX_AT + k] ?? 0;
      for (let b = 0; b < 32; b++) if ((bits >>> b) & 1) codex.push(k * 32 + b);
    }
    const main = branchRow(words[BRANCHES_AT]);
    const second = branchRow(words[BRANCHES_AT + 1]);
    const oldBranches = this.branches.value;
    const packed = words[ROSTER_AT] ?? 0xffffff;
    const roster = [0, 8, 16].map((at) => {
      const row = (packed >>> at) & 0xff;
      return row === 0xff ? -1 : row;
    });
    const rosterChanged = roster.some((v, i) => v !== this.roster.value[i]);
    const oldCodex = this.codex.value;
    const codexChanged = codex.length !== oldCodex.length || codex.some((v, i) => v !== oldCodex[i]);
    batch(() => {
      this.loadouts.value = loadouts;
      this.meditation.value = meditation;
      this.treeRefunded.value = treeRefunded;
      this.inCombat.value = inCombat;
      if (codexChanged) this.codex.value = codex;
      if (main !== oldBranches.main || second !== oldBranches.second) this.branches.value = { main, second };
      if (rosterChanged) this.roster.value = roster;
      this.bag.value = range(items, 0, BAG_SLOTS);
      this.worn.value = range(items, WORN_AT, WORN_SLOTS);
      this.buyback.value = range(items, BUYBACK_AT, BUYBACK_SLOTS);
      this.companionGear.value = range(items, COMPANION_AT, COMPANION_GEAR);
      this.stock.value = range(items, SHOP_AT, SHOP_SLOTS);
      this.tradeMine.value = range(items, TRADE_MINE_AT, TRADE_SLOTS);
      this.tradeTheirs.value = range(items, TRADE_THEIRS_AT, TRADE_SLOTS);
      this.counts.value = { materials, gems };
      this.attrs.value = attrs;
      this.points.value = words[POINTS_AT] ?? 0;
      this.masteryLevel.value = words[LEVEL_AT] ?? 0;
      this.ranks.value = ranks;
      this.tree.value = tree;
      this.bonusPoints.value = words[BONUS_AT] ?? 0;
      this.sheet.value = sheet;
    });
  }

  /** What the next level costs; the server's number, or the curve until it came. */
  xpToNext(): number {
    return this.sheet.value[SHEET.xpToNext] || Math.round(36 * this.level.value ** 1.55);
  }

  /** How a quest's xp reward counts for this hero. */
  xpRule(): XpRule {
    return xpRule(this.level.value, this.xpToNext());
  }

  /** Level, xp and bar come with the owner state; a signal changes only when they do. */
  setOwner(level: number, xp: number, bar: Int32Array): void {
    if (this.level.peek() !== level) this.level.value = level;
    if (this.xp.peek() !== xp) this.xp.value = xp;
    const had = this.bar.peek();
    for (let i = 0; i < had.length; i++) {
      if (had[i] !== bar[i]) {
        this.bar.value = Array.from(bar.subarray(0, had.length));
        return;
      }
    }
  }

  /** Gold and the world tier come with the owner state and the character list. */
  setGold(gold: number): void {
    if (this.gold.value !== gold) this.gold.value = gold;
  }

  // ---- Panels ---------------------------------------------------------------------------------

  toggle(panel: Panel): void {
    if (this.panel.value === panel) this.close();
    else {
      // At a sage, the sheet and the skill tree both offer its refunds.
      const sage = this.sage.value && (panel === 'character' || panel === 'skills') ? this.npc.value : -1;
      this.close();
      if (sage >= 0) {
        this.npc.value = sage;
        this.sage.value = true;
      }
      this.picked.value = -1;
      this.panel.value = panel;
    }
  }

  close(): void {
    if (this.panel.value === 'shop') this.zone?.send({ kind: 'shop', npc: 0xffff });
    this.panel.value = '';
    this.npc.value = -1;
    this.role.value = -1;
    this.sage.value = false;
  }

  /** From the sage panel to the skill tree with the sage still at hand, so the per-node refunds work. */
  openSkillsAtSage(): void {
    if (this.sage.value) this.panel.value = 'skills';
  }

  /** Back from the skill tree to the sage panel it was opened from. */
  backToSage(): void {
    if (this.sage.value && this.npc.value >= 0) this.panel.value = 'sage';
  }

  /** Away from a sage: shows the way to the nearest one (wired at boot: the map opens with a pin or a guide). */
  onFindSage: () => void = () => {};

  findSage(): void {
    this.onFindSage();
  }

  /** A click on NPC `slot`. Opens the panel its role asks for; true when it did. */
  openNpc(slot: number): boolean {
    const zone = this.zone;
    if (!zone) return false;
    const def = zone.npcDef(slot);
    const role = def >= 0 ? (content.NPC_ROLE[def] ?? -1) : (SITE_ROLE[zone.siteRole(slot)] ?? -1);
    if (role === ROLE.clerk || role === ROLE.stash) {
      this.beginNpc(slot, role);
      this.marketTab.value = 'browse';
      this.panel.value = 'market';
      void this.loadMarket();
      void this.loadMail();
      return true;
    }
    if (role === ROLE.smith || role === ROLE.alchemist || role === ROLE.tinker || role === ROLE.jeweller) {
      this.beginNpc(slot, role);
      this.shopTab.value = role === ROLE.jeweller ? 'craft' : 'buy';
      this.panel.value = 'shop';
      if (role !== ROLE.jeweller) zone.send({ kind: 'shop', npc: slot });
      if (role === ROLE.smith) this.onSmith();
      return true;
    }
    if (role === ROLE.sage) {
      this.beginNpc(slot, role);
      this.panel.value = 'sage';
      return true;
    }
    return false;
  }

  private beginNpc(slot: number, role: number): void {
    if (this.panel.value === 'shop') this.zone?.send({ kind: 'shop', npc: 0xffff });
    batch(() => {
      this.npc.value = slot;
      this.role.value = role;
      this.sage.value = role === ROLE.sage;
      this.picked.value = -1;
      this.forgeNote.value = null;
    });
  }

  npcName(): string {
    return this.zone?.npcName(this.npc.value) ?? '';
  }

  // ---- Inventory ------------------------------------------------------------------------------

  private send(action: ZoneAction): void {
    this.zone?.send(action);
  }

  equip(bag: number): void {
    this.send({ kind: 'inventory', op: 0, a: bag, b: 0xff });
    this.picked.value = -1;
  }

  unequip(slot: number): void {
    this.send({ kind: 'inventory', op: 1, a: slot - WORN_AT, b: 0xffff });
    this.picked.value = -1;
  }

  /** A story companion step: 6 role, 7 learn node, 8 reset, 9 give bag item, 10 take back gear slot. */
  companion(op: number, a = 0): void {
    this.send({ kind: 'inventory', op, a, b: 0 });
  }

  sort(): void {
    this.send({ kind: 'inventory', op: 3, a: 0, b: 0 });
  }

  junk(bag: number, on: boolean): void {
    this.send({ kind: 'inventory', op: 4, a: bag, b: on ? 1 : 0 });
  }

  discard(bag: number): void {
    this.send({ kind: 'inventory', op: 5, a: bag, b: 0 });
    this.picked.value = -1;
  }

  // ---- Vendor and crafting --------------------------------------------------------------------

  vendor(op: number, a = 0): void {
    this.send({ kind: 'vendor', npc: this.npc.value, op, a });
  }

  craft(op: number, a = 0, b = 0, c = 0): void {
    if (op === 4) {
      const it = this.bag.peek()[a];
      this.upgrading = it ? { uid: it.uid, before: it.upgrade } : null;
    }
    this.send({ kind: 'craft', npc: this.npc.value, op, a, b, c });
  }

  /** A done `OpResult` of ours: an upgrade's `detail` is the level the item ended at (mmo.md §13.6). */
  onOpDone(op: number, detail: number): void {
    if (op !== OP_UPGRADE || !this.upgrading) return;
    const { uid, before } = this.upgrading;
    this.upgrading = null;
    const after = Math.round(detail);
    this.forgeNote.value = { uid, before, after };
    if (after > before) showToast(t('economy.forge.held', { n: after }), '', 2.5);
    else if (after < before) showToast(t('economy.forge.dropped', { n: after }), '', 3.5);
    else showToast(t('economy.forge.failed', { n: after }), '', 3);
  }

  // ---- Progression ----------------------------------------------------------------------------

  spendStat(attr: number, points = 1): void {
    this.send({ kind: 'progress', op: 1, a: attr, b: points });
  }

  spendMastery(node: number): void {
    this.send({ kind: 'progress', op: 3, a: node, b: 0 });
  }

  respec(kind: 'skills' | 'stats' | 'mastery'): void {
    const op = kind === 'skills' ? 5 : kind === 'stats' ? 6 : 7;
    this.send({ kind: 'progress', op, a: this.npc.value, b: 0 });
  }

  learnSkill(node: number): void {
    this.send({ kind: 'progress', op: 0, a: node, b: 0 });
  }

  refundSkill(node: number): void {
    this.send({ kind: 'progress', op: 4, a: this.npc.value, b: node });
  }

  /** Chooses or changes the class branches (`BRANCHES` rows, second -1 for none), at the sage if one is open. */
  chooseBranches(to: BranchChoice): void {
    const second = to.second < 0 ? NONE16 : to.second;
    const npc = this.sage.value && this.npc.value >= 0 ? this.npc.value : NONE16;
    this.send({ kind: 'progress', op: 11, a: npc, b: (to.main | (second << 16)) >>> 0 });
  }

  /** Chooses the companions the Sketch button draws (`PET_KEYS` rows, -1 none). */
  setRoster(roster: readonly number[]): void {
    const packed = roster.reduce((all, row, i) => all | ((row < 0 ? 0xff : row) << (8 * i)), 0);
    this.send({ kind: 'progress', op: 12, a: packed >>> 0, b: 0 });
  }

  setBar(slot: number, skill: number): void {
    this.send({ kind: 'progress', op: 2, a: slot, b: skill });
  }

  /** Stores the skill bar and the worn gear in loadout `slot`. */
  saveLoadout(slot: number): void {
    this.send({ kind: 'progress', op: 8, a: slot, b: 0 });
  }

  /** Puts loadout `slot` on: free, out of combat. */
  switchLoadout(slot: number): void {
    this.send({ kind: 'progress', op: 9, a: slot, b: 0 });
  }

  meditate(on: boolean): void {
    this.send({ kind: 'progress', op: 10, a: on ? 1 : 0, b: 0 });
  }

  // ---- Market and mail ------------------------------------------------------------------------

  async loadMarket(): Promise<void> {
    try {
      this.listings.value = await this.api.market();
    } catch (e) {
      showToast(economyErrorLine(e), '', 4);
    }
  }

  async loadMail(): Promise<void> {
    try {
      const mail = await this.api.mail(this.characterId);
      batch(() => {
        this.mail.value = mail;
        this.mailCount.value = mail.length;
      });
    } catch (e) {
      showToast(economyErrorLine(e), '', 4);
    }
  }

  list(bag: number): void {
    const price = Math.floor(Number(this.price.value));
    if (!Number.isFinite(price) || price < 1) {
      showToast(t('economy.market.priceHint'), '', 3);
      return;
    }
    this.send({ kind: 'market', op: 0, npc: this.npc.value, a: bag, price, id: [0, 0, 0, 0] });
    this.price.value = '';
    this.refreshSoon();
  }

  buy(l: ListingView): void {
    // Browse must not keep showing what was just bought (a refused buy comes back with the refresh).
    this.listings.value = this.listings.value.filter((x) => x.id !== l.id);
    this.send({ kind: 'market', op: 1, npc: this.npc.value, a: 0, price: l.price, id: uuidWords(l.id) });
    this.refreshSoon();
  }

  cancel(l: ListingView): void {
    this.send({ kind: 'market', op: 2, npc: this.npc.value, a: 0, price: 0, id: uuidWords(l.id) });
    this.refreshSoon();
  }

  claim(m: MailView): void {
    this.send({ kind: 'mailTake', npc: this.npc.value, id: uuidWords(m.id) });
    this.refreshSoon();
  }

  private refreshSoon(): void {
    // The save that settles a market step or a claim lands a moment after the action.
    for (const ms of [1500, 4000]) {
      window.setTimeout(() => {
        if (this.zone && this.panel.value === 'market') {
          void this.loadMarket();
          void this.loadMail();
        }
      }, ms);
    }
  }

  /** Mail waiting, for the HUD badge (the social overview counts it too). */
  async refreshMailCount(): Promise<void> {
    try {
      this.mailCount.value = (await this.api.mail(this.characterId)).length;
    } catch {
      // The badge stays as it was.
    }
  }
}

export function f32Of(bits: number): number {
  u32[0] = bits >>> 0;
  return f32[0] as number;
}
