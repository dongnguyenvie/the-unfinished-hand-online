// The vendor, smith forge and jeweller panel (mmo.md §13.6).
import { content, story } from '@repo/contract';
import { useState } from 'preact/hooks';

import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { BagGrid, Detail } from './bag-panel';
import { Economy, ROLE, type GearItem, type ShopTab } from './economy';
import {
  affixLine,
  Btn,
  EPanel,
  gainDiff,
  gainName,
  gainValues,
  gemName,
  ItemIcon,
  ItemLines,
  MaterialList,
  matName,
  NONE16,
  text,
  WORN_AT,
} from './economy-shared';
import {
  addSocketCost,
  affords,
  type Cost,
  GEM_COMBINE_COUNT,
  imprintCost,
  MAX_UPGRADE,
  rerollCost,
  unsocketGold,
  UPGRADE_CHANCE,
  UPGRADE_DROP_AT,
  UPGRADE_GATE_AT,
  UPGRADE_GATE_CHAPTER,
  UPGRADE_STAT_PCT,
  upgradeCost,
  upgradeGains,
  wardId,
} from './forge-costs';

const SHOP_TABS: ShopTab[] = ['buy', 'sell', 'craft'];

function Stock({ e, c }: { e: Economy; c: ContentText }) {
  const stock = e.stock.value;
  const back = e.buyback.value;
  const rows = stock.flatMap((it, i) => (it ? [{ it, i }] : []));
  return (
    <>
      {rows.length === 0 && <p class="mmo-hint">{t('economy.shop.empty')}</p>}
      {rows.map(({ it, i }) => (
        <div class="offer" key={i}>
          <ItemLines item={it} c={c} worn={e.worn.value} />
          <Btn class="btn small primary" data-act="buy" data-slot={i} onClick={() => e.vendor(0, i)}>
            {t('economy.buy', { gold: it.price })}
          </Btn>
        </div>
      ))}
      {back.some(Boolean) && <h3>{t('economy.buyback')}</h3>}
      {back.flatMap((it, i) =>
        it
          ? [
              <div class="offer" key={`b${i}`}>
                <ItemLines item={it} c={c} worn={e.worn.value} />
                <Btn class="btn small" onClick={() => e.vendor(4, i)}>
                  {t('economy.buy', { gold: it.price })}
                </Btn>
              </div>,
            ]
          : [],
      )}
    </>
  );
}

function SellTab({ e, c }: { e: Economy; c: ContentText }) {
  return (
    <>
      <BagGrid e={e} c={c} />
      <Detail e={e} c={c} shop />
      <div class="mmo-actions">
        <Btn class="btn small" data-act="sell-junk" onClick={() => e.vendor(2)}>
          {t('economy.sellJunk')}
        </Btn>
        <Btn class="btn small" onClick={() => e.vendor(3)}>
          {t('economy.sellMaterials')}
        </Btn>
        <Btn class="btn small" data-act="repair-all" onClick={() => e.vendor(6)}>
          {t('economy.repairAll')}
        </Btn>
      </div>
    </>
  );
}

// ---- Forge (smith) and gems (jeweller), mmo.md §13.6 --------------------------------------------------

/** A price in gold and materials, each part marked short when the purse or the bag lacks it. */
function CostLine({ cost, e, c }: { cost: Cost; e: Economy; c: ContentText }) {
  const have = e.counts.value.materials;
  const parts = cost.mats.filter((m) => m.n > 0);
  return (
    <small class="mmo-cost">
      <span class={e.gold.value < cost.gold ? 'short' : ''}>{t('economy.cost.gold', { gold: cost.gold })}</span>
      {parts.map((m) => (
        <span key={m.id} class={(have[m.id] ?? 0) < m.n ? 'short' : ''}>
          {matName(m.id, c)} {have[m.id] ?? 0}/{m.n}
        </span>
      ))}
    </small>
  );
}

/** Rarity rows that take an imprint (Rare, Legendary), as the server's `run_imprint`. */
const RARE = 2;
const LEGENDARY = 3;

/** Whether codex aspect `aspect` fits item base `base` for class row `cls` (the server's slot and class checks). */
function aspectFits(aspect: number, base: number, cls: number): boolean {
  const fit = content.ASPECT_FIT[aspect];
  const slot = content.ITEM_BASE_ART[base]?.slot;
  return !!fit && !!slot && fit.slots.includes(slot) && (fit.classes.length === 0 || fit.classes.includes(cls));
}

function aspectName(aspect: number, c: ContentText): string {
  return text(c, `aspect.${content.ASPECT_KEYS[aspect] ?? ''}.name`);
}

/** The bag item the forge works on; a worn pick asks to take it off first. */
function forgeItem(e: Economy): { slot: number; item: GearItem | null; worn: boolean } {
  const slot = e.picked.value;
  if (slot >= WORN_AT) return { slot, item: null, worn: true };
  return { slot, item: slot >= 0 ? (e.bag.value[slot] ?? null) : null, worn: false };
}

/** Whether this character finished chapter row `chapter`: the quest that sets its done flag is in the journal. */
function chapterDone(e: Economy, chapter: number): boolean {
  const quest = content.CHAPTER_DONE_QUEST[chapter] ?? -1;
  return quest >= 0 && e.storyDone.value.has(quest);
}

/** The chapter row whose done flag opens re-inking to `UPGRADE_GATE_AT`, or -1 (then the gate is open, as the sim). */
const UPGRADE_GATE_ROW = story.CHAPTER_NUMBERS.indexOf(UPGRADE_GATE_CHAPTER - 1);

/** What the next level adds: each level scales the base numbers (damage, armor, implicits), not the affixes. */
function UpgradeGains({ c, item }: { c: ContentText; item: GearItem }) {
  const gains = upgradeGains(item.base, item.ilvl, item.upgrade);
  if (gains.length === 0) return null;
  return (
    <>
      <small>{t('economy.forge.gainHint', { p: Math.round(UPGRADE_STAT_PCT * 100) })}</small>
      <ul class="mmo-forge-gains">
        {gains.map((g) => (
          <li key={String(g.stat)}>
            <small>
              {gainName(g, c)}
              {': '}
              {gainValues(g, g.now)} → <b>{gainValues(g, g.next)}</b> ({gainDiff(g, g.now, g.next)})
            </small>
          </li>
        ))}
      </ul>
    </>
  );
}

function UpgradeBox({ e, c, slot, item }: { e: Economy; c: ContentText; slot: number; item: GearItem }) {
  const note = e.forgeNote.value;
  const last = note && note.uid === item.uid ? note : null;
  const lastLine = last
    ? t(
        last.after > last.before
          ? 'economy.forge.held'
          : last.after < last.before
            ? 'economy.forge.dropped'
            : 'economy.forge.failed',
        {
          n: last.after,
        },
      )
    : '';
  if (item.upgrade >= MAX_UPGRADE) {
    return (
      <div class="mmo-forge-box">
        <h4>{t('economy.upgrade')}</h4>
        {last && <small class="mmo-forge-note held">{lastLine}</small>}
        <small>{t('economy.forge.max')}</small>
      </div>
    );
  }
  const next = item.upgrade + 1;
  const cost = upgradeCost(next, item.ilvl);
  const risky = item.upgrade >= UPGRADE_DROP_AT;
  const ward = wardId();
  const wards = e.counts.value.materials[ward] ?? 0;
  const gated = next >= UPGRADE_GATE_AT && UPGRADE_GATE_ROW >= 0 && !chapterDone(e, UPGRADE_GATE_ROW);
  const can = !gated && affords(cost, e.gold.value, e.counts.value.materials);
  return (
    <div class="mmo-forge-box">
      <h4>
        {t('economy.forge.upgradeTo', { n: next })}{' '}
        <span class={`mmo-chance ${(UPGRADE_CHANCE[item.upgrade] ?? 0) < 100 ? 'risk' : ''}`}>
          {t('economy.forge.chance', { p: UPGRADE_CHANCE[item.upgrade] ?? 0 })}
        </span>
      </h4>
      {last && <small class={`mmo-forge-note ${last.after > last.before ? 'held' : 'lost'}`}>{lastLine}</small>}
      <UpgradeGains c={c} item={item} />
      <CostLine cost={cost} e={e} c={c} />
      {gated && <small class="mmo-warn">{t('economy.forge.gate')}</small>}
      {risky && <small class="mmo-warn">{t('economy.forge.dropWarn', { n: item.upgrade - 1 })}</small>}
      {risky && <small>{t('economy.forge.wardHint', { name: matName(ward, c), n: wards })}</small>}
      <div class="mmo-actions">
        <Btn class="btn small primary" data-act="upgrade" disabled={!can} onClick={() => e.craft(4, slot, 0)}>
          {t('economy.upgrade')}
        </Btn>
        {risky && (
          <Btn
            class="btn small"
            data-act="upgrade-ward"
            disabled={!can || wards < 1}
            onClick={() => e.craft(4, slot, 1)}
          >
            {t('economy.upgradeWard')}
          </Btn>
        )}
      </div>
    </div>
  );
}

function RerollBox({ e, c, slot, item }: { e: Economy; c: ContentText; slot: number; item: GearItem }) {
  const cost = item.unique === NONE16 ? rerollCost(item.rarity, item.ilvl, item.rerollCount) : null;
  if (!cost || item.affixes.length === 0) {
    return (
      <div class="mmo-forge-box">
        <h4>{t('economy.forge.reroll')}</h4>
        <small>{t('economy.forge.noReroll')}</small>
      </div>
    );
  }
  const can = affords(cost, e.gold.value, e.counts.value.materials);
  return (
    <div class="mmo-forge-box">
      <h4>{t('economy.forge.reroll')}</h4>
      <small>{t('economy.forge.rerollHint')}</small>
      <CostLine cost={cost} e={e} c={c} />
      {item.affixes.map((a, i) => {
        const locked = item.rerollSlot >= 0 && item.rerollSlot !== i;
        return (
          <div class="mmo-affix-row" key={i}>
            <small class={a.greater ? 'greater' : ''}>{affixLine(a, c)}</small>
            {locked ? (
              <small class="off">{t('economy.forge.locked')}</small>
            ) : (
              <Btn class="btn small" data-act="reroll" disabled={!can} onClick={() => e.craft(3, slot, i)}>
                {t('economy.forge.reroll')}
              </Btn>
            )}
          </div>
        );
      })}
    </div>
  );
}

/** A recipe's craft button, or one per fitting codex aspect when the recipe takes one. */
function RecipeCraft({ e, c, id, can }: { e: Economy; c: ContentText; id: number; can: boolean }) {
  if (!content.RECIPE_ASPECT[id]) {
    return (
      <Btn class="btn small" data-act="craft" disabled={!can} onClick={() => e.craft(1, id, NONE16)}>
        {t('economy.craft')}
      </Btn>
    );
  }
  const base = content.RECIPE_BASE[id] ?? -1;
  const fits = e.codex.value.filter((a) => aspectFits(a, base, e.classRow));
  if (fits.length === 0) return <small class="mmo-hint">{t('economy.codex.needs')}</small>;
  return (
    <div class="mmo-actions">
      {fits.map((a) => (
        <Btn class="btn small" key={a} data-act="craft" disabled={!can} onClick={() => e.craft(1, id, a)}>
          {t('economy.craftWith', { aspect: aspectName(a, c) })}
        </Btn>
      ))}
    </div>
  );
}

type RecipeRow = (typeof content.RECIPE_COST)[number];

/** Why recipe `r` cannot be crafted yet (the chapter it waits for, its house or reputation), or null. The server
 *  checks the same in `crafting.rs`; a house not read yet locks nothing here. */
function recipeLock(e: Economy, c: ContentText, r: RecipeRow): string | null {
  if (r.chapter >= 0) {
    if (!chapterDone(e, r.chapter)) {
      return t('economy.forge.chapter', {
        n: story.CHAPTER_NUMBERS[r.chapter] ?? 0,
        name: text(c, `chapter.${content.CHAPTER_KEYS[r.chapter] ?? ''}.name`),
      });
    }
  }
  const house = r.house >= 0 ? content.HOUSE_KEYS[r.house] : undefined;
  const mine = e.myHouse.value;
  if (house && mine !== undefined && (mine?.house !== house || mine.reputation < r.minRep)) {
    return t('economy.forge.house', { house: text(c, `house.${house}.name`), rep: r.minRep });
  }
  return null;
}

function RecipeList({ e, c }: { e: Economy; c: ContentText }) {
  return (
    <div class="mmo-list">
      {content.RECIPE_KEYS.map((key, id) => {
        const r = content.RECIPE_COST[id];
        if (!r) return null;
        const cost: Cost = { gold: r.gold, mats: r.materials.map(([m, n]) => ({ id: m, n })) };
        const house = r.house >= 0 ? content.HOUSE_KEYS[r.house] : undefined;
        const lock = recipeLock(e, c, r);
        return (
          <div class="offer mmo-recipe-row" key={key} data-recipe={key}>
            <div class="mmo-item">
              <strong class="mmo-recipe">
                <ItemIcon item={{ base: content.RECIPE_BASE[id] ?? -1, unique: -1, tier: 0 }} rarity={0} />
                {text(c, `recipe.${key}.name`)}
              </strong>
              <CostLine cost={cost} e={e} c={c} />
              {lock ? (
                <small class="off" data-lock="">
                  {lock}
                </small>
              ) : (
                house && (
                  <small class="mmo-hint">
                    {t('economy.forge.house', { house: text(c, `house.${house}.name`), rep: r.minRep })}
                  </small>
                )
              )}
            </div>
            {lock ? (
              <small class="off">{t('economy.forge.locked')}</small>
            ) : (
              <RecipeCraft e={e} c={c} id={id} can={affords(cost, e.gold.value, e.counts.value.materials)} />
            )}
          </div>
        );
      })}
    </div>
  );
}

/** One button per codex aspect the picked rare or legendary can take; nothing when none fits. */
function ImprintBox({ e, c, slot, item }: { e: Economy; c: ContentText; slot: number; item: GearItem }) {
  if (item.unique !== NONE16 || (item.rarity !== RARE && item.rarity !== LEGENDARY)) return null;
  const fits = e.codex.value.filter((a) => a !== item.aspect && aspectFits(a, item.base, e.classRow));
  if (fits.length === 0) return null;
  const cost = imprintCost(item.rarity, item.ilvl);
  const can = affords(cost, e.gold.value, e.counts.value.materials);
  return (
    <div class="mmo-forge-box">
      <h4>{t('economy.imprint')}</h4>
      <CostLine cost={cost} e={e} c={c} />
      <div class="mmo-actions">
        {fits.map((a) => (
          <Btn class="btn small" key={a} data-act="imprint" disabled={!can} onClick={() => e.craft(2, slot, a)}>
            {aspectName(a, c)}
          </Btn>
        ))}
      </div>
    </div>
  );
}

function ForgeTab({ e, c }: { e: Economy; c: ContentText }) {
  const { slot, item, worn } = forgeItem(e);
  const codex = e.codex.value;
  // Salvage breaks the item for good: the first click asks, the second (on the same item) does it.
  const [armed, setArmed] = useState('');
  const asking = !!item && armed === item.uid;
  return (
    <>
      <BagGrid e={e} c={c} />
      {item ? (
        <div class="offer mmo-detail mmo-forge">
          <ItemLines item={item} c={c} worn={e.worn.value} />
          <UpgradeBox e={e} c={c} slot={slot} item={item} />
          <RerollBox e={e} c={c} slot={slot} item={item} />
          <ImprintBox e={e} c={c} slot={slot} item={item} />
          <div class="mmo-forge-box">
            <h4>{t('economy.salvage')}</h4>
            {item.gems.some((g) => g !== NONE16) && <small>{t('economy.forge.salvageGems')}</small>}
            {asking && <small class="mmo-warn">{t('economy.forge.salvageAsk')}</small>}
            <div class="mmo-actions">
              <Btn
                class={`btn small ${asking ? 'primary' : ''}`}
                data-act={asking ? 'salvage-confirm' : 'salvage'}
                onClick={() => {
                  if (!asking) return setArmed(item.uid);
                  setArmed('');
                  e.craft(0, slot);
                }}
              >
                {t(asking ? 'economy.forge.salvageConfirm' : 'economy.salvage')}
              </Btn>
              {asking && (
                <Btn class="btn small" data-act="salvage-cancel" onClick={() => setArmed('')}>
                  {t('economy.forge.salvageCancel')}
                </Btn>
              )}
            </div>
          </div>
        </div>
      ) : (
        <p class="mmo-hint">{t(worn ? 'economy.forge.wornHint' : 'economy.forge.pickHint')}</p>
      )}
      <h3>{t('economy.recipes')}</h3>
      <RecipeList e={e} c={c} />
      <h3>{t('economy.codex')}</h3>
      <p class="mmo-hint" data-codex={codex.length}>
        {codex.length === 0 ? t('economy.codex.empty') : codex.map((a) => aspectName(a, c)).join(' · ')}
      </p>
      <MaterialList e={e} c={c} />
    </>
  );
}

function GemList({ e, c }: { e: Economy; c: ContentText }) {
  const owned = e.counts.value.gems.flatMap((n, id) => (n > 0 ? [{ id, n }] : []));
  if (owned.length === 0) return <p class="mmo-hint">{t('economy.jewel.noGems')}</p>;
  return (
    <div class="mmo-list">
      {owned.map(({ id, n }) => {
        const g = content.GEM_COMBINE[id];
        const next = g && g.next >= 0 ? g.next : -1;
        return (
          <div class="offer mmo-recipe-row" key={id}>
            <div class="mmo-item">
              <strong>
                {gemName(id, c)} ×{n}
              </strong>
              {next >= 0 && g && (
                <small class="mmo-cost">
                  <span class={e.gold.value < g.gold ? 'short' : ''}>{t('economy.cost.gold', { gold: g.gold })}</span>
                  <span class={n < GEM_COMBINE_COUNT ? 'short' : ''}>
                    {gemName(id, c)} {n}/{GEM_COMBINE_COUNT}
                  </span>
                </small>
              )}
            </div>
            {next >= 0 && g && (
              <Btn
                class="btn small"
                data-act="combine"
                disabled={n < GEM_COMBINE_COUNT || e.gold.value < g.gold}
                onClick={() => e.craft(8, id)}
              >
                {t('economy.jewel.combine', { name: gemName(next, c) })}
              </Btn>
            )}
          </div>
        );
      })}
    </div>
  );
}

function JewelTab({ e, c }: { e: Economy; c: ContentText }) {
  const { slot, item, worn } = forgeItem(e);
  const gems = e.counts.value.gems;
  const owned = gems.flatMap((n, id) => (n > 0 ? [{ id, n }] : []));
  // The sim's `max_sockets_for`, capped at the item's three socket words.
  const socketCap = item ? Math.min(3, content.ITEM_BASE_SOCKETS[item.base] ?? 0) : 0;
  const full = !!item && item.sockets >= socketCap;
  return (
    <>
      <BagGrid e={e} c={c} />
      {item ? (
        <div class="offer mmo-detail mmo-forge">
          <ItemLines item={item} c={c} worn={e.worn.value} />
          <div class="mmo-forge-box">
            <h4>{t('economy.addSocket')}</h4>
            <small>{t('economy.jewel.sockets', { n: item.sockets, max: socketCap })}</small>
            {full ? (
              <small class="mmo-warn">{t('economy.jewel.full')}</small>
            ) : (
              <CostLine cost={addSocketCost(item.ilvl)} e={e} c={c} />
            )}
            <div class="mmo-actions">
              <Btn
                class="btn small primary"
                data-act="add-socket"
                disabled={full || !affords(addSocketCost(item.ilvl), e.gold.value, e.counts.value.materials)}
                onClick={() => e.craft(5, slot)}
              >
                {t('economy.addSocket')}
              </Btn>
            </div>
          </div>
          {item.gems.map((g, s) => (
            <div class="mmo-forge-box" key={s}>
              <h4>
                {t('economy.socket.n', { n: s + 1 })}: {gemName(g, c)}
              </h4>
              {g !== NONE16 ? (
                <>
                  <small class="mmo-cost">
                    <span class={e.gold.value < unsocketGold(content.GEM_COMBINE[g]?.grade ?? 1) ? 'short' : ''}>
                      {t('economy.cost.gold', { gold: unsocketGold(content.GEM_COMBINE[g]?.grade ?? 1) })}
                    </span>
                  </small>
                  <div class="mmo-actions">
                    <Btn
                      class="btn small"
                      data-act="unsocket"
                      disabled={e.gold.value < unsocketGold(content.GEM_COMBINE[g]?.grade ?? 1)}
                      onClick={() => e.craft(7, slot, s)}
                    >
                      {t('economy.unsocket')}
                    </Btn>
                  </div>
                </>
              ) : owned.length === 0 ? (
                <small class="off">{t('economy.jewel.noGems')}</small>
              ) : (
                <div class="mmo-actions">
                  {owned.map((o) => (
                    <Btn class="btn small" key={o.id} data-act="socket" onClick={() => e.craft(6, slot, s, o.id)}>
                      {gemName(o.id, c)} ×{o.n}
                    </Btn>
                  ))}
                </div>
              )}
            </div>
          ))}
        </div>
      ) : (
        <p class="mmo-hint">{t(worn ? 'economy.forge.wornHint' : 'economy.jewel.pickHint')}</p>
      )}
      <h3>{t('economy.jewel.gems')}</h3>
      <GemList e={e} c={c} />
      <MaterialList e={e} c={c} />
    </>
  );
}

export function ShopPanel({ e, c }: { e: Economy; c: ContentText }) {
  const tab = e.shopTab.value;
  const role = e.role.value;
  // Only the smith forges and only the jeweller sets gems; the others buy and sell.
  const tabs = SHOP_TABS.filter((k) =>
    k === 'buy' ? role !== ROLE.jeweller : k !== 'craft' || role === ROLE.smith || role === ROLE.jeweller,
  );
  const tabLabel = (k: ShopTab): string =>
    k !== 'craft'
      ? t(`economy.tab.${k}` as 'economy.tab.buy')
      : t(role === ROLE.jeweller ? 'economy.tab.jewel' : 'economy.tab.forge');
  return (
    <EPanel e={e} title={e.npcName() || t('economy.shop.title')}>
      <p class="mmo-hint">{t('economy.gold', { gold: e.gold.value })}</p>
      <div class="mmo-tabs">
        {tabs.map((k) => (
          <Btn key={k} class={`btn small ${k === tab ? 'on' : ''}`} data-tab={k} onClick={() => (e.shopTab.value = k)}>
            {tabLabel(k)}
          </Btn>
        ))}
      </div>
      {tab === 'buy' && <Stock e={e} c={c} />}
      {tab === 'sell' && <SellTab e={e} c={c} />}
      {tab === 'craft' && role === ROLE.smith && <ForgeTab e={e} c={c} />}
      {tab === 'craft' && role === ROLE.jeweller && <JewelTab e={e} c={c} />}
      {role === ROLE.alchemist && (
        <div class="mmo-actions">
          <Btn class="btn small" onClick={() => e.vendor(8)}>
            {t('economy.refill')}
          </Btn>
          <Btn class="btn small" onClick={() => e.vendor(9)}>
            {t('economy.brew')}
          </Btn>
        </div>
      )}
    </EPanel>
  );
}
