// The story companion's HUD frame and sheet (mmo.md §13.10): the frame shows its role, life and whether it keeps out
// of it, and opens the sheet, where the role is picked, tree points are spent and the two gear slots are filled from
// the bag. One sheet for desktop and phones (the shared economy panel).
import { content } from '@repo/contract';

import type { ContentText } from '../../shared/i18n/content-text';
import { t } from '../../shared/i18n';
import type { Companion } from './companion';
import type { Economy, GearItem } from './economy';
import { Btn, Cell, EPanel, ItemLines } from './economy-ui';

/** Resolved once, so a re-render looks nothing up. */
const TEXT = {
  open: t('companion.open'),
  away: t('companion.away'),
  awayHint: t('companion.awayHint'),
  roles: t('companion.roles'),
  tree: t('companion.tree'),
  gear: t('companion.gear'),
  learn: t('companion.learn'),
  taken: t('companion.taken'),
  needs: t('companion.needs'),
  reset: t('companion.reset'),
  weapon: t('companion.weapon'),
  relic: t('companion.relic'),
  empty: t('companion.slotEmpty'),
  take: t('companion.take'),
  give: t('companion.give'),
  fromBag: t('companion.fromBag'),
  noItems: t('companion.noItems'),
  gearHint: t('companion.gearHint'),
};

/** `InvAction` steps of `ZoneSim::zone_inventory`. */
const OP = { role: 6, learn: 7, reset: 8, equip: 9, unequip: 10 } as const;
const WEAPON = 0;
const RELIC = 1;
const RELIC_SLOTS = ['amulet', 'ring'];

const roleKey = (role: number): string => content.COMPANION_KEYS[role] ?? '';
const line = (c: ContentText, key: string): string => c[key] ?? key;
const nameOf = (c: ContentText): string => line(c, 'companion.corvin.name');

/** The gear slot a bag item goes into, or -1. */
function slotOf(item: GearItem): number {
  const slot = content.ITEM_BASE_ART[item.base]?.slot ?? '';
  return slot === 'weapon' ? WEAPON : RELIC_SLOTS.includes(slot) ? RELIC : -1;
}

function status(p: Companion): string {
  if (p.away.value) return TEXT.away;
  if (p.back.value > 0) return t('companion.back', { n: p.back.value });
  return p.free.value > 0 ? t('companion.points', { n: p.free.value }) : '';
}

/** The frame under the hero plate (nothing before the unlock quest). */
export function CompanionFrame({ p, e, c }: { p: Companion; e: Economy; c: ContentText }) {
  if (!p.unlocked.value) return null;
  const down = p.away.value || p.back.value > 0;
  return (
    <section id="companion" class="plate" aria-label={nameOf(c)}>
      <Btn
        class={`mmo-member mmo-pet mmo-companion ${down ? 'away' : ''}`}
        id="companion-button"
        title={TEXT.open}
        aria-expanded={e.panel.value === 'companion'}
        onClick={() => e.toggle('companion')}
      >
        <span class="who">
          <span>
            {nameOf(c)} · {line(c, `companion.${roleKey(p.role.value)}.name`)}
          </span>
          <span class="dim small">{status(p)}</span>
        </span>
        <span class="bar hp">
          <i style={{ transform: `scaleX(${p.back.value > 0 ? 0 : p.hp.value})` }} />
        </span>
      </Btn>
    </section>
  );
}

function Roles({ p, e, c }: { p: Companion; e: Economy; c: ContentText }) {
  const role = p.role.value;
  return (
    <>
      <h3>{TEXT.roles}</h3>
      <div class="mmo-actions mmo-companion-roles">
        {content.COMPANION_KEYS.map((key, i) => (
          <Btn
            key={key}
            class={`btn small ${role === i ? 'on' : ''}`}
            data-role={key}
            aria-pressed={role === i}
            onClick={() => e.companion(OP.role, i)}
          >
            {line(c, `companion.${key}.name`)}
          </Btn>
        ))}
      </div>
      <p class="mmo-hint">{line(c, `companion.${roleKey(role)}.desc`)}</p>
    </>
  );
}

function Tree({ p, e, c }: { p: Companion; e: Economy; c: ContentText }) {
  const key = roleKey(p.role.value);
  const nodes = content.COMPANION_NODES[p.role.value] ?? [];
  const picks = p.picks.value;
  return (
    <>
      <h3>
        {TEXT.tree} <span class="dim small">{t('companion.points', { n: p.free.value })}</span>
      </h3>
      {nodes.map((node, n) => {
        const taken = (picks & (1 << n)) !== 0;
        const open = node.requires.length === 0 || node.requires.some((r) => (picks & (1 << r)) !== 0);
        const before = node.requires.map((r) => line(c, `companion.${key}.node.${nodes[r]?.key}.name`)).join(' / ');
        return (
          <div class={`offer mmo-companion-node ${taken ? 'taken' : ''}`} key={node.key}>
            <div class="mmo-item">
              <strong>{line(c, `companion.${key}.node.${node.key}.name`)}</strong>
              <small>{line(c, `companion.${key}.node.${node.key}.desc`)}</small>
              {!taken && !open && (
                <small class="off">
                  {TEXT.needs} {before}
                </small>
              )}
            </div>
            {taken ? (
              <span class="dim small">{TEXT.taken}</span>
            ) : (
              <Btn
                class="btn small primary"
                data-act="companion-learn"
                disabled={!open || p.free.value === 0}
                onClick={() => e.companion(OP.learn, n)}
              >
                {TEXT.learn}
              </Btn>
            )}
          </div>
        );
      })}
      <div class="mmo-actions">
        <Btn class="btn small" disabled={picks === 0} onClick={() => e.companion(OP.reset)}>
          {TEXT.reset}
        </Btn>
      </div>
    </>
  );
}

function GearSlot({ p, e, c, slot }: { p: Companion; e: Economy; c: ContentText; slot: number }) {
  const item = e.companionGear.value[slot] ?? null;
  const bonus =
    slot === WEAPON
      ? t('companion.weaponBonus', { n: p.weapon.value })
      : t('companion.relicBonus', { n: p.relic.value });
  return (
    <div class="offer mmo-companion-gear">
      {item ? (
        <>
          <div class="mmo-item">
            <small>{slot === WEAPON ? TEXT.weapon : TEXT.relic}</small>
            <ItemLines item={item} c={c} worn={[]} />
            <small>{bonus}</small>
          </div>
          <Btn class="btn small" data-act="companion-unequip" onClick={() => e.companion(OP.unequip, slot)}>
            {TEXT.take}
          </Btn>
        </>
      ) : (
        <div class="mmo-item">
          <strong>{slot === WEAPON ? TEXT.weapon : TEXT.relic}</strong>
          <small>{TEXT.empty}</small>
        </div>
      )}
    </div>
  );
}

function Gear({ p, e, c }: { p: Companion; e: Economy; c: ContentText }) {
  const bag = e.bag.value;
  const picked = e.picked.value;
  const fits = bag.flatMap((it, i) => (it && slotOf(it) >= 0 ? [{ it, i }] : []));
  const chosen = fits.find((f) => f.i === picked);
  return (
    <>
      <h3>{TEXT.gear}</h3>
      <p class="mmo-hint">{TEXT.gearHint}</p>
      <GearSlot p={p} e={e} c={c} slot={WEAPON} />
      <GearSlot p={p} e={e} c={c} slot={RELIC} />
      <h3>{TEXT.fromBag}</h3>
      {fits.length === 0 ? (
        <p class="mmo-hint">{TEXT.noItems}</p>
      ) : (
        <div class="mmo-grid">
          {fits.map(({ it, i }) => (
            <Cell key={i} item={it} c={c} on={picked === i} onClick={() => (e.picked.value = i)} />
          ))}
        </div>
      )}
      {chosen && (
        <div class="offer mmo-detail">
          <ItemLines item={chosen.it} c={c} worn={[]} />
          <div class="mmo-actions">
            <Btn
              class="btn small primary"
              data-act="companion-equip"
              onClick={() => {
                e.companion(OP.equip, chosen.i);
                e.picked.value = -1;
              }}
            >
              {TEXT.give}
            </Btn>
          </div>
        </div>
      )}
    </>
  );
}

export function CompanionPanel({ p, e, c }: { p: Companion; e: Economy; c: ContentText }) {
  if (!p.unlocked.value) return null;
  return (
    <EPanel e={e} title={nameOf(c)}>
      <p class="mmo-hint">{p.away.value ? TEXT.away : TEXT.awayHint}</p>
      <Roles p={p} e={e} c={c} />
      <Tree p={p} e={e} c={c} />
      <Gear p={p} e={e} c={c} />
    </EPanel>
  );
}
