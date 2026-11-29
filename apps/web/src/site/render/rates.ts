// The crafting and upgrade rates page, made from content/gen/site-rates.json (the sim's own numbers, written by
// `rb_bin_site_rates`) and content/recipes.json and gems.json. Every number sits in an element with a `data-k` key,
// so test/site-rates.test.ts can read the table back and compare it with the data.
import type { Mats } from '../build/data.ts';
import { esc, fill, num, prose } from './html.ts';
import type { Ctx } from './layout.ts';

/** Rarity ids in the game's order: `economy.rarity.<index>` names them. */
export const RARITIES = ['common', 'magic', 'rare', 'legendary', 'unique'] as const;
/** World tiers 1 to 4: `world_tier.<id>.name`. */
export const TIER_IDS = ['adventurer', 'veteran', 'nightmare', 'torment'] as const;

/** A cell value with its test key. */
const k = (key: string, text: string | number): string => `<span data-k="${esc(key)}">${esc(text)}</span>`;

/** `12.5` -> `12.5%` in the page's number style. */
const pct = (c: Ctx, v: number): string => `${num(v, c.lang)}%`;

function rarityName(c: Ctx, id: string): string {
  const i = RARITIES.indexOf(id as (typeof RARITIES)[number]);
  return i < 0 ? id : c.ui(`economy.rarity.${i}` as 'economy.rarity.0');
}

/** `2 × Oak Gall, 3 × Thread`, each count keyed `<prefix>.<material>`. */
function mats(c: Ctx, list: readonly Mats[], prefix: string): string {
  if (!list.length) return esc(c.s.rates.none);
  return list
    .map((m) => `${k(`${prefix}.${m.material}`, num(m.count, c.lang))} × ${esc(c.ct(`material.${m.material}.name`))}`)
    .join(', ');
}

const table = (head: string[], rows: string[], cls = ''): string =>
  `<div class="table-wrap"><table${cls ? ` class="${cls}"` : ''}><thead><tr>${head
    .map((h) => `<th scope="col">${h}</th>`)
    .join('')}</tr></thead><tbody>${rows.join('')}</tbody></table></div>`;

const row = (th: string, cells: string[]): string =>
  `<tr><th scope="row">${th}</th>${cells.map((x) => `<td>${x}</td>`).join('')}</tr>`;

function upgrade(c: Ctx): string {
  const r = c.s.rates;
  const u = c.data.rates.upgrade;
  const bands = c.data.rates.ilvls.map((n) => `${esc(r.gold)} · ${esc(fill(r.ilvl, { n }))}`);
  const rows = u.levels.map((l) =>
    row(`+${k(`upgrade.${l.to}.to`, l.to)}`, [
      k(`upgrade.${l.to}.chance`, pct(c, l.chance)),
      k(`upgrade.${l.to}.fail`, l.drops_on_fail ? r.dropsOne : r.stays),
      ...l.gold.map((g, i) => k(`upgrade.${l.to}.gold.${i}`, num(g, c.lang))),
      mats(c, l.materials, `upgrade.${l.to}.mat`),
    ]),
  );
  const lead = fill(esc(r.upgradeLead), {
    pct: k('upgrade.stat_pct', num(u.stat_pct, c.lang)),
    max: k('upgrade.max', u.max),
    drop: k('upgrade.drop_at', u.drop_at),
    ward: `<strong>${esc(c.ct(`material.${u.ward}.name`))}</strong>`,
  });
  return `<section id="upgrade" aria-labelledby="upgrade-title">
  <h2 id="upgrade-title">${esc(r.upgradeTitle)}</h2>
  <p>${lead}</p>
  ${table([esc(r.level), esc(r.chance), esc(r.onFail), ...bands, esc(r.materials)], rows, 'wide')}
</section>`;
}

function sockets(c: Ctx): string {
  const r = c.s.rates;
  const s = c.data.rates.sockets;
  const lead = fill(esc(r.socketsLead), {
    max: k('socket.max', s.max),
    material: `<strong>${esc(c.ct(`material.${s.add_material}.name`))}</strong>`,
    n: k('socket.combine_count', s.combine_count),
  });
  const slots = s.slots.map((x) => row(esc(r.slots[x.slot] ?? x.slot), [k(`socket.slot.${x.slot}`, x.sockets)]));
  const bands = c.data.rates.ilvls.map((n) => esc(fill(r.ilvl, { n })));
  const add = row(esc(r.addSocket), [
    ...s.add_gold.map((g, i) => k(`socket.add.${i}`, num(g, c.lang))),
    esc(c.ct(`material.${s.add_material}.name`)),
  ]);
  const grades = s.unsocket_gold.map((_, i) => `${esc(r.grade)} ${i + 1}`);
  const unsocket = row(
    esc(r.unsocket),
    s.unsocket_gold.map((g, i) => k(`socket.unsocket.${i + 1}`, num(g, c.lang))),
  );
  return `<section id="sockets" aria-labelledby="sockets-title">
  <h2 id="sockets-title">${esc(r.socketsTitle)}</h2>
  <p>${lead}</p>
  <div class="tables">
    ${table([esc(r.slot), esc(r.sockets)], slots)}
    <div>
      ${table(['', ...bands.map((b) => `${esc(r.gold)} · ${b}`), esc(r.materials)], [add])}
      ${table(['', ...grades], [unsocket])}
    </div>
  </div>
  ${gems(c)}
</section>`;
}

/** A gem bonus: `+3%` for a fraction, `+5` for a flat number, and the stat's name. */
function bonus(c: Ctx, key: string, b: { stat: string; value: number }): string {
  const v = b.value < 1 ? `${num(Math.round(b.value * 1000) / 10, c.lang)}%` : num(b.value, c.lang);
  return `+${k(key, v)} ${esc(c.ct(`stat.${b.stat}.name`))}`;
}

function gems(c: Ctx): string {
  const r = c.s.rates;
  const rows = c.data.gems.map((g) =>
    row(esc(c.ct(`gem.${g.id}.name`)), [
      k(`gem.${g.id}.grade`, g.grade),
      bonus(c, `gem.${g.id}.weapon`, g.weapon),
      bonus(c, `gem.${g.id}.armor`, g.armor),
      bonus(c, `gem.${g.id}.jewelry`, g.jewelry),
      g.next ? `${k(`gem.${g.id}.combine`, num(g.combine_gold, c.lang))} ${esc(r.gold)}` : esc(r.none),
    ]),
  );
  return `<h3>${esc(r.gemsTitle)}</h3>
  ${table([esc(r.gem), esc(r.grade), esc(r.inWeapon), esc(r.inArmor), esc(r.inJewelry), esc(r.combine)], rows, 'wide')}`;
}

function imprint(c: Ctx): string {
  const r = c.s.rates;
  const d = c.data.rates;
  const bands = d.ilvls.map((n) => esc(fill(r.ilvl, { n })));
  const imp = d.imprint.map((x) =>
    row(
      esc(rarityName(c, x.rarity)),
      x.gold.map(
        (g, i) =>
          `${k(`imprint.${x.rarity}.gold.${i}`, num(g, c.lang))} ${esc(r.gold)}<br>${mats(c, x.materials[i] ?? [], `imprint.${x.rarity}.mat.${i}`)}`,
      ),
    ),
  );
  const reroll = d.reroll.flatMap((x) => [
    row(`${esc(rarityName(c, x.rarity))} · ${esc(r.reroll)}`, [
      ...x.gold.map((g, i) => k(`reroll.${x.rarity}.gold.${i}`, num(g, c.lang))),
      mats(c, x.materials, `reroll.${x.rarity}.mat`),
    ]),
    row(`${esc(rarityName(c, x.rarity))} · ${esc(r.rerollAgain)}`, [
      ...x.second_gold.map((g, i) => k(`reroll.${x.rarity}.again.${i}`, num(g, c.lang))),
      mats(c, x.materials, `reroll.${x.rarity}.again.mat`),
    ]),
  ]);
  return `<section id="imprint" aria-labelledby="imprint-title">
  <h2 id="imprint-title">${esc(r.imprintTitle)}</h2>
  <p>${prose(r.imprintLead)}</p>
  <h3>${esc(r.imprint)}</h3>
  ${table([esc(r.rarity), ...bands], imp, 'wide')}
  <h3>${esc(r.reroll)} / ${esc(r.rerollAgain)}</h3>
  ${table([esc(r.rarity), ...bands.map((b) => `${esc(r.gold)} · ${b}`), esc(r.materials)], reroll, 'wide')}
</section>`;
}

function drops(c: Ctx): string {
  const r = c.s.rates;
  const d = c.data.rates.rarity;
  const lead = fill(esc(r.dropsLead), {
    ilvl: k('drops.full_ilvl', d.ilvls[d.ilvls.length - 1] ?? 1),
    unique: k('drops.boss_unique', num(d.boss_unique_pct, c.lang)),
  });
  const counts = d.drops.map((x) =>
    row(esc(r.ranks[x.rank] ?? x.rank), [
      k(`drops.${x.rank}.sure`, x.sure),
      k(`drops.${x.rank}.extra`, pct(c, x.extra_pct)),
    ]),
  );
  const tierName = (t: number): string => c.ct(`world_tier.${TIER_IDS[t - 1] ?? 'adventurer'}.name`);
  const bands = d.ilvls.map((min) => {
    const rows = d.rows
      .filter((x) => x.min_ilvl === min)
      .map((x) =>
        row(
          `${esc(r.ranks[x.rank] ?? x.rank)} · ${esc(tierName(x.tier))}`,
          RARITIES.map((id) => k(`rarity.${min}.${x.rank}.${x.tier}.${id}`, pct(c, x.pct[id] ?? 0))),
        ),
      );
    return `<h3>${esc(fill(r.ilvl, { n: min }))}</h3>
  ${table([`${esc(r.rank)} · ${esc(r.tier)}`, ...RARITIES.map((id) => esc(rarityName(c, id)))], rows, 'wide')}`;
  });
  return `<section id="drops" aria-labelledby="drops-title">
  <h2 id="drops-title">${esc(r.dropsTitle)}</h2>
  <p>${lead}</p>
  ${table([esc(r.rank), esc(r.sure), esc(r.extra)], counts)}
  <p>${fill(esc(r.smartLoot), { pct: k('drops.smart_loot', num(d.smart_loot_pct, c.lang)) })}</p>
  ${bands.join('\n  ')}
</section>`;
}

function recipes(c: Ctx): string {
  const r = c.s.rates;
  const rows = c.data.recipes.map((x) =>
    row(esc(c.ct(`recipe.${x.id}.name`)), [
      `${esc(c.ct(`item_base.${x.base}.name`))} · ${esc(rarityName(c, x.rarity))}`,
      `${k(`recipe.${x.id}.ilvl.0`, x.ilvl[0])}–${k(`recipe.${x.id}.ilvl.1`, x.ilvl[1])}`,
      k(`recipe.${x.id}.gold`, num(x.gold, c.lang)),
      mats(c, x.materials, `recipe.${x.id}.mat`),
    ]),
  );
  return `<section id="recipes" aria-labelledby="recipes-title">
  <h2 id="recipes-title">${esc(r.recipesTitle)}</h2>
  <p>${prose(r.recipesLead)}</p>
  ${table([esc(r.recipe), esc(r.makes), esc(r.itemLevel), esc(r.gold), esc(r.materials)], rows, 'wide')}
</section>`;
}

export function rates(c: Ctx): string {
  const r = c.s.rates;
  const toc = [
    ['upgrade', r.upgradeTitle],
    ['sockets', r.socketsTitle],
    ['imprint', r.imprintTitle],
    ['drops', r.dropsTitle],
    ['recipes', r.recipesTitle],
  ].map(([id, title]) => `<li><a href="#${id}">${esc(title ?? '')}</a></li>`);
  return `<div class="wrap rates">
  <header class="page-head narrow">
    <h1>${esc(r.title)}</h1>
    <p class="lead">${prose(r.lead)}</p>
    <p class="note">${prose(r.ilvlNote)}</p>
  </header>
  <nav class="jump" aria-label="${esc(r.title)}"><ul>${toc.join('')}</ul></nav>
  ${upgrade(c)}
  ${sockets(c)}
  ${imprint(c)}
  ${drops(c)}
  ${recipes(c)}
</div>`;
}
