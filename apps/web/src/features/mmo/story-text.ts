// Words for quests: names of content rows from the content text bundle, and objective and reward lines phrased from
// their kind and target (content/README.md: the client may phrase an objective itself). Called when a panel or the
// tracker is built, never per frame.
import { content, story } from '@repo/contract';

import { t, type MessageKey } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';

export type Quest = (typeof story.QUESTS)[number];
export type Objective = Quest['stages'][number]['objectives'][number];
export type Reward = Quest['rewards'][number];

export const text = (c: ContentText, key: string): string => c[key] ?? key;

export const questKey = (id: number): string => content.QUEST_KEYS[id] ?? '';
export const questTitle = (c: ContentText, id: number): string => text(c, `quest.${questKey(id)}.title`);
export const questSummary = (c: ContentText, id: number): string => text(c, `quest.${questKey(id)}.summary`);
export const npcName = (c: ContentText, npc: number): string => text(c, `npc.${content.NPC_KEYS[npc] ?? ''}.name`);
export const areaName = (c: ContentText, area: number): string => text(c, `area.${content.AREA_KEYS[area] ?? ''}.name`);
export const classKey = (id: number): string => content.CLASS_KEYS[id] ?? '';

/** The words that fill the `{…}` slots of dialogue lines (content/README.md). */
export interface Slots {
  hero: string;
  under: string;
  trade: string;
}

export function fillSlots(line: string, s: Slots): string {
  return line
    .replaceAll('{player_name}', s.hero)
    .replaceAll('{under_name}', s.under)
    .replaceAll('{under_trade}', s.trade);
}

const known = <T extends string>(key: string, list: readonly T[]): T | null =>
  (list as readonly string[]).includes(key) ? (key as T) : null;

const SKILL_TAGS = ['basic', 'core'] as const;
const DIRS = ['n', 'ne', 'e', 'se', 's', 'sw', 'w', 'nw'] as const;

/** An area's name, and which way it lies from its zone's town when it is out of town ("The Orchard Wall, south-west
 * of Hearthmere"). */
export function placeName(c: ContentText, area: number): string {
  const name = areaName(c, area);
  const row = story.AREAS[area];
  const dir = row ? known(row.dir, DIRS) : null;
  if (!row || !dir) return name;
  const zone = text(c, `zone.${content.ZONE_KEYS[row.zone] ?? ''}.name`);
  return t('quest.obj.where', { place: name, dir: t(`quest.dir.${dir}`), zone });
}

/** Where a talk or hand-in finds its NPC: the area the quest stood them up in, else their home. */
const npcPlace = (o: Objective): number => (o.spawn >= 0 ? o.spawn : (story.NPCS[o.npc]?.area ?? -1));

/** The stage's authored hint (`quest.<quest>.hint.<stage>`, content/README.md), else ''. */
export function stageHint(c: ContentText, quest: number, stage: number): string {
  const id = story.QUESTS[quest]?.stages[stage]?.id;
  return id ? (c[`quest.${questKey(quest)}.hint.${id}`] ?? '') : '';
}

/** What the objective asks and where, without its count. */
export function objectiveLine(c: ContentText, o: Objective): string {
  const npc = o.npc >= 0 ? npcName(c, o.npc) : '';
  // A collect or kill tied to no area still names where its foes are (`near`).
  const area = o.area >= 0 ? o.area : o.near;
  const place = area >= 0 ? placeName(c, area) : '';
  const target = o.target ? text(c, `${o.table}.${o.target}.name`) : '';
  const at = (line: string): string => (place ? t('quest.obj.at', { what: line, place }) : line);
  const atNpc = (line: string): string => {
    const home = npcPlace(o);
    return home >= 0 ? t('quest.obj.at', { what: line, place: placeName(c, home) }) : line;
  };
  // The monster that drops a collected material, nearest the place first.
  const source = o.foes.length > 0 ? text(c, `monster.${content.MONSTER_KEYS[o.foes[0] ?? -1] ?? ''}.name`) : '';
  switch (o.kind) {
    case 'talk':
      return atNpc(t('quest.obj.talk', { name: npc }));
    case 'kill': {
      if (o.table === 'rank') return at(t('quest.obj.killElite'));
      return at(t(o.table === 'tag' ? 'quest.obj.killKind' : 'quest.obj.kill', { target }));
    }
    case 'collect': {
      const line = t('quest.obj.collect', { item: target });
      return at(source && o.table === 'material' ? t('quest.obj.from', { what: line, source }) : line);
    }
    case 'deliver':
      return atNpc(t('quest.obj.deliver', { item: target, name: npc }));
    case 'reach':
      return t('quest.obj.reach', { place });
    case 'interact': {
      const object = t(`quest.object.${o.object}` as MessageKey);
      return at(t('quest.obj.interact', { object }));
    }
    case 'discover':
      return at(target ? t('quest.obj.discover', { site: target }) : t('quest.obj.other'));
    case 'puzzle':
      return at(t('quest.obj.puzzle', { name: text(c, `puzzle.${content.PUZZLE_KEYS[o.puzzle] ?? ''}.name`) }));
    case 'escort':
      return t('quest.obj.escort', { name: npc, place });
    case 'kill_player':
      return at(t(o.enemyHouse ? 'quest.obj.killRivals' : 'quest.obj.killPlayers'));
    case 'carry':
      // The line names the place itself.
      return t('quest.obj.carry', { item: target, place });
    case 'contribute':
      return at(t('quest.obj.contribute', { event: target }));
    case 'reputation':
      return t('quest.obj.reputation', { level: o.target });
    case 'defend':
      return at(t('quest.obj.defend'));
    case 'survive':
      return at(t('quest.obj.survive'));
    case 'hold':
      return at(t('quest.obj.hold'));
    case 'use_skill': {
      if (o.table === 'skill') return t('quest.obj.useSkill', { skill: target });
      const tag = known(o.target, SKILL_TAGS);
      return t(tag ? `quest.obj.useTag.${tag}` : 'quest.obj.useAny');
    }
    case 'signal':
      return t('quest.obj.signal');
    case 'clear_dungeon':
      return t('quest.obj.dungeon');
    case 'clear_rift':
      return t('quest.obj.rift');
    case 'bounty':
      return t('quest.obj.bounty');
    case 'quests_done':
      return t('quest.obj.questsDone');
    case 'reach_level':
      return t(o.table === 'mastery' ? 'quest.obj.reachMastery' : 'quest.obj.reachLevel', { level: o.target });
    default:
      return at(t('quest.obj.other'));
  }
}

/** A count no player reaches (a house war's `contribute`: the war ends at its time). */
const ENDLESS = 0xffff;

/** " (have/count)" behind an objective's line; '' for a single thing or a count nobody reaches. */
export const countText = (have: number, count: number): string =>
  count > 1 && count < ENDLESS ? ` (${have}/${count})` : '';

/** What a bounty of template kind `kind` asks, the board's target filled in. */
export function bountyLine(c: ContentText, kind: string, target: number): string {
  switch (kind) {
    case 'cull':
      return t('quest.bounty.cull', { target: text(c, `monster.${content.MONSTER_KEYS[target] ?? ''}.name`) });
    case 'gather':
      return t('quest.bounty.gather', { item: text(c, `material.${content.MATERIAL_KEYS[target] ?? ''}.name`) });
    case 'elder':
      return t('quest.bounty.elder');
    case 'scout':
      return t('quest.bounty.scout');
    case 'delve':
      return t('quest.bounty.delve');
    default:
      return t('quest.obj.bounty');
  }
}

/** What a bounty pays now, as the server says: no xp once the board's xp of the day is used up. */
export const bountyReward = (b: { xp: number; gold: number }): string => {
  const gold = t('quest.reward.gold', { n: b.gold });
  return b.xp > 0 ? `${t('quest.reward.xp', { n: b.xp })} · ${gold}` : gold;
};

/** What turns a quest's xp reward into the number this hero gets. */
export interface XpRule {
  /** The xp the hero's next level costs (`xp_pct` is a share of it). */
  next: number;
  /** The hero's band multiplier on the xp of repeatable quests (`content/progression.json` `repeat_xp`). */
  repeat: number;
  /** The same for one-time quests. */
  once: number;
}

/** The xp rule of a hero of `level`, whose next level costs `next`. */
export function xpRule(level: number, next: number): XpRule {
  const band = content.REPEAT_XP.find(([last]) => level <= last) ?? content.REPEAT_XP.at(-1);
  return { next, repeat: band?.[1] ?? 1, once: band?.[2] ?? 1 };
}

/** One reward line of quest `q`, for the preview. */
export function rewardLine(c: ContentText, q: Quest, r: Reward, xp: XpRule): string {
  const mul = q.repeat === 'once' ? xp.once : xp.repeat;
  const name = r.target ? text(c, `${r.table}.${r.target}.name`) : '';
  let line: string;
  switch (r.kind) {
    case 'xp':
      line = t('quest.reward.xp', { n: Math.round(r.n * mul) });
      break;
    case 'xp_pct':
      line = t('quest.reward.xp', { n: Math.round(r.n * xp.next * mul) });
      break;
    case 'gold':
      line = t('quest.reward.gold', { n: r.n });
      break;
    case 'item':
      line = r.n > 1 ? t('quest.reward.items', { item: name, n: r.n }) : name;
      break;
    case 'roll': {
      const rarity = t(`quest.rarity.${r.rarity}` as MessageKey);
      const slot = t(`quest.slot.${r.slot || 'any'}` as MessageKey);
      line = t('quest.reward.roll', { rarity, slot });
      break;
    }
    case 'title':
      line = t('quest.reward.title', { name });
      break;
    case 'faction_rep':
      line = t('quest.reward.rep', { n: r.n });
      break;
    case 'pk_points':
      line = t('quest.reward.pk', { n: r.n });
      break;
    case 'boon':
      line = t('quest.reward.boon', { name });
      break;
    default:
      return '';
  }
  return r.chance < 100 ? t('quest.reward.chance', { what: line, pct: r.chance }) : line;
}

/** The reward lines a quest shows up front (flags are not said; `choose` lists are offered apart). */
export function rewardLines(c: ContentText, q: Quest, xp: XpRule): string[] {
  return q.rewards.flatMap((r) => {
    const line = rewardLine(c, q, r, xp);
    return line ? [line] : [];
  });
}

export const choiceRewards = (q: Quest): readonly Reward[] => q.rewards.find((r) => r.kind === 'choose')?.choose ?? [];
