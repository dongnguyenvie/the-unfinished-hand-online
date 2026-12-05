// Upright phone HUD, upright sheets and touch bag sheet checks for flows/mobile.mjs.
import { hudOverlaps, settled, stores, untilTrue } from '../../lib/page.mjs';
import { sleep } from '../../lib/stack.mjs';
import {
  assertFit,
  atSmith,
  IOS,
  PANELS,
  PHONE,
  PORTRAIT,
  sheetFit,
  SHEETS,
  talk,
  TINY,
  UPRIGHT_SIZES,
} from './common.mjs';
import { mapLayout, openMap, pinPhoneStep } from './map.mjs';

/**
 * The upright HUD's layout on `p`: `hudOverlaps` (a plate over a control, two plates over each other, off the screen),
 * the round buttons over each other (by their circles), a banner or the prompt below the top of the controls (the
 * arc, the stick's base and the chat button), the canvas's height against the screen's, and what shows.
 */
export async function uprightLayout(p) {
  const hits = await hudOverlaps(p);
  const more = await p.page.evaluate(() => {
    const d = globalThis.document;
    const box = (el) => el.getBoundingClientRect();
    const shown = (el) => {
      const r = box(el);
      const s = globalThis.getComputedStyle(el);
      return r.width > 0 && r.height > 0 && s.display !== 'none' && s.visibility !== 'hidden';
    };
    const name = (el) => {
      const r = box(el);
      return `${el.id || el.className}[${Math.round(r.left)},${Math.round(r.top)} ${Math.round(r.right)},${Math.round(r.bottom)}]`;
    };
    const out = [];
    const slots = [...d.querySelectorAll('#hotbar .slot')].filter(shown);
    for (let i = 0; i < slots.length; i++) {
      for (let j = i + 1; j < slots.length; j++) {
        const [a, b] = [box(slots[i]), box(slots[j])];
        const gap =
          Math.hypot(a.left + a.width / 2 - b.left - b.width / 2, a.top + a.height / 2 - b.top - b.height / 2) -
          a.width / 2 -
          b.width / 2;
        if (gap < 0) out.push(`${name(slots[i])}○${name(slots[j])}`);
      }
    }
    const controls = [...d.querySelectorAll('#hotbar .slot, #stick .base, #chat.folded .chat-toggle')].filter(shown);
    const top = Math.min(...controls.map((el) => box(el).top));
    const banners = [...d.querySelectorAll('.hud-center > *, #prompt')].filter(shown);
    for (const el of banners) if (box(el).bottom > top + 0.5) out.push(`under the controls: ${name(el)}`);
    const chat = d.querySelector('#chat.folded .chat-toggle');
    const base = d.querySelector('#stick .base');
    return {
      out,
      upright: d.body.classList.contains('upright'),
      canvas: Math.round(box(d.querySelector('canvas#view')).height),
      H: globalThis.innerHeight,
      guide: !!d.querySelector('#guide') && shown(d.querySelector('#guide')),
      prompt: !!d.querySelector('#prompt') && shown(d.querySelector('#prompt')),
      chatOverStick: !!chat && !!base && box(chat).bottom <= box(base).top,
      banners: banners.map((el) => el.id || el.className.split(' ')[0]),
    };
  });
  return { ...more, out: [...hits, ...more.out] };
}

/**
 * The upright step: a phone held sideways plays as ever, turned upright it gets the upright HUD with no tap. At each upright size: the first-steps card, the talk prompt by Bram, the bag,
 * map and chat sheets and the dialogue; then sideways again at 844x390, the landscape HUD.
 */
export async function uprightStep(c, shot) {
  const rows = [];
  const u = await c.newPlayer({
    name: 'Uma',
    locale: 'vi',
    screen: PHONE,
    query: '&touch=1',
  });
  const at = (s) => `${s.width}x${s.height}`;
  const check = async (label, want = {}) => {
    const l = await uprightLayout(u);
    c.assert(l.upright, `${label}: no body.upright`);
    c.assert(l.out.length === 0, `${label}: ${l.out.join(', ')}`);
    c.assert(l.canvas >= l.H - 1, `${label}: the view is ${l.canvas} of ${l.H} px tall`);
    c.assert(l.chatOverStick, `${label}: the chat button is not over the stick`);
    if (want.guide) c.assert(l.guide, `${label}: no first-steps card`);
    if (want.prompt) c.assert(l.prompt, `${label}: no talk prompt`);
    return l;
  };
  const sheet = async (label) => {
    await sleep(700);
    const fit = await sheetFit(u);
    assertFit(c, fit, label);
    c.assert(fit.rect[3] >= (await u.page.evaluate(() => globalThis.innerHeight)) - 1, `${label}: not at the bottom`);
    return fit;
  };

  await sleep(1500);
  await shot(u, 'upright-0-landscape-before-844x390');
  await u.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
  await settled(u);
  c.assert((await u.page.locator('[data-testid=rotate-hint]').count()) === 0, 'a rotate hint upright');
  rows.push('turned upright: the upright HUD at once, no hint, no tap');

  for (const s of UPRIGHT_SIZES) {
    await u.page.setViewportSize({ width: s.width, height: s.height });
    await settled(u);
    const guide = await u.page.locator('[data-testid=tutorial]').count();
    const l = await check(`${at(s)} field`, { guide: guide > 0 });
    await shot(u, `upright-${at(s)}-1-field-tutorial`);
    // The bag, the map and the chat as bottom sheets.
    await u.page.locator('#menu button[data-menu="inventory"]').tap();
    await sheet(`${at(s)} bag`);
    await shot(u, `upright-${at(s)}-2-sheet-bag`);
    await u.openPanel(false);
    await openMap(u);
    const m = await mapLayout(u);
    c.assert(m.panelIn, `${at(s)}: the map leaves the screen ${JSON.stringify(m.panel)}`);
    c.assert(!m.hitHint && !m.hitSide, `${at(s)}: the map covers ${m.hitHint ? 'the hint' : 'the list'}`);
    await shot(u, `upright-${at(s)}-3-sheet-map`);
    await u.page.locator('.map-panel header .btn:not(.map-share)').tap();
    await u.page.locator('.map-panel').waitFor({ state: 'detached', timeout: 5000 });
    await u.page.locator('[data-testid=chat-toggle]').tap();
    await u.page.locator('#chat.open').waitFor({ timeout: 5000 });
    await sleep(500);
    const chat = await u.page.evaluate(() => {
      const r = globalThis.document.querySelector('#chat.open').getBoundingClientRect();
      return { top: r.top, bottom: r.bottom, left: r.left, right: r.right };
    });
    c.assert(
      chat.top > 0 && chat.left >= 0 && chat.right <= s.width && Math.abs(chat.bottom - s.height) <= 1,
      `${at(s)}: the chat sheet ${JSON.stringify(chat)}`,
    );
    await shot(u, `upright-${at(s)}-4-sheet-chat`);
    await u.page.locator('#chat.open [data-testid=chat-toggle]').tap();
    await u.page.locator('#chat.folded').waitFor({ timeout: 5000 });
    rows.push(`${at(s)}: no overlap (${l.banners.join(', ') || 'no banners'}), bag, map and chat sheets fit`);
  }

  // The map pin upright (the owner's iPhone: no choice showed), with jittered finger taps.
  rows.push(...(await pinPhoneStep(c, u, shot, UPRIGHT_SIZES.slice(0, 2))));

  // By Bram: "Nói chuyện với Bram" over the controls, then the talk as a sheet.
  const bram = (await u.probe()).npcs.find((n) => n.key === 'bram') ?? { x: -4, z: -6 };
  await u.walkTo(bram.x + 1.6, bram.z + 1.2, { within: 1.2 });
  for (const s of UPRIGHT_SIZES) {
    await u.page.setViewportSize({ width: s.width, height: s.height });
    await settled(u);
    await check(`${at(s)} by Bram`, { prompt: true });
    await shot(u, `upright-${at(s)}-5-talk-prompt`);
    await u.page.locator('#prompt .mmo-prompt-use').tap();
    await untilTrue('the talk', async () => (await talk(u).count()) > 0, { timeoutMs: 10_000, everyMs: 250 });
    await sheet(`${at(s)} dialogue`);
    await shot(u, `upright-${at(s)}-6-dialogue`);
    await u.page.locator('[data-testid=panel-dialogue] [data-act=close]').tap();
    await untilTrue('the talk closed', async () => (await talk(u).count()) === 0, { timeoutMs: 5000 });
  }
  rows.push('by Bram: the prompt over the controls and the dialogue sheet at the three sizes');

  // Sideways again: the landscape HUD (no upright rule applies), as the HUD step checks it.
  await u.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await settled(u);
  const side = await hudOverlaps(u);
  c.assert(side.length === 0, `844x390 after upright: ${side.join(', ')}`);
  const flat = await u.page.evaluate(() => {
    const r = globalThis.document.querySelector('#status').getBoundingClientRect();
    return { top: Math.round(r.top), left: Math.round(r.left), w: Math.round(r.width) };
  });
  await shot(u, 'upright-7-landscape-after-844x390');
  rows.push(`844x390 again: landscape HUD, no overlap, strip at ${JSON.stringify(flat)}`);
  rows.push(...(await pinPhoneStep(c, u, shot, [PHONE])));
  await u.close();
  return rows.join('; ');
}

/** The upright sheets' sizes (client.md §9.5 "Sheets"): the two phones the owner plays on. */
export const SHEET_SIZES = [PORTRAIT, { width: 375, height: 667, touch: true }];

/**
 * The open sheet's header and the skill tree's parts: the header's rows (its title, buttons and the points badge), a
 * cut title, buttons whose text wraps, and where the tree and the chosen node's card sit.
 */
export function sheetParts(p) {
  return p.page.evaluate((sel) => {
    const d = globalThis.document;
    const box = (el) => el.getBoundingClientRect();
    const css = (el) => globalThis.getComputedStyle(el);
    const seen = (e) => box(e).width > 0 && box(e).height > 0 && css(e).display !== 'none';
    const el = d.querySelector(sel);
    if (!el) return null;
    const head = el.querySelector(':scope > header');
    const h2 = head?.querySelector('h2');
    const parts = head ? [...head.querySelectorAll('h2, button, [data-testid=skill-points]')].filter(seen) : [];
    // Rows: parts whose vertical middles are apart by more than half the tallest part.
    const mids = parts.map((e) => box(e).top + box(e).height / 2).sort((a, b) => a - b);
    const tall = Math.max(0, ...parts.map((e) => box(e).height));
    const rows = mids.filter((m, i) => i === 0 || m - mids[i - 1] > tall / 2).length;
    const lines = (e) => {
      const r = d.createRange();
      r.selectNodeContents(e);
      return new Set([...r.getClientRects()].filter((x) => x.width > 0).map((x) => Math.round(x.top))).size;
    };
    const tree = el.querySelector('.tree-layout .branches');
    const card = el.querySelector('.tree-layout .detail');
    const wrapped = [
      ...el.querySelectorAll(
        ':scope > header .tab, :scope > header [data-testid=skill-points], .node-detail .pair .btn, .bar-slots .slotpick span',
      ),
    ]
      .filter(seen)
      .filter((e) => lines(e) > 1 || e.scrollWidth > e.clientWidth + 1)
      .map((e) => e.textContent.trim().slice(0, 20));
    const r = (e) => (e ? [box(e).left, box(e).top, box(e).right, box(e).bottom].map(Math.round) : null);
    return {
      head: head ? Math.round(box(head).height) : 0,
      rows,
      cut: h2 ? h2.scrollWidth > h2.clientWidth + 1 || lines(h2) > 1 : false,
      wrapped,
      tree: r(tree),
      card: r(card),
      slots: el.querySelectorAll('.bar-slots .slotpick').length,
      icons: el.querySelectorAll('.bar-slots .slotpick .ico').length,
    };
  }, SHEETS);
}

/**
 * Every sheet held upright (client.md §9.5 "Sheets"): at 390x844 and 375x667 each fits the width with its header on
 * one row; the skill tree's header is two compact rows with the title whole, the tree on top and the chosen node's card
 * under it, its buttons and bar slots on one line. Held sideways the skill tree keeps its card beside the tree.
 */
export async function uprightSheetsStep(c, shot) {
  const rows = [];
  const u = await c.newPlayer({
    name: 'Vy',
    locale: 'vi',
    preset: 'ch1-done',
    screen: PHONE,
    query: '&touch=1',
  });
  await c.debug.op(u.id, 'giveItem', { base: 'axe', ilvl: 5, rarity: 2 });
  await u.waitFor('s.economy && s.economy.bag >= 1', 10_000);
  const at = (s) => `${s.width}x${s.height}`;
  const open = async (name, tab) => {
    await u.openPanel(false);
    await sleep(150);
    await u.openPanel(name);
    await sleep(400);
    if (tab === 'craft') await atSmith(u);
    if (tab) await u.page.locator(`[data-tab=${tab}]`).first().tap();
    if (name === 'bag') await stores(u, (s) => (s.economy.picked.value = s.economy.bag.value.findIndex(Boolean)));
    if (name === 'skills') {
      // A learned skill (the card then has its bar slots); a tap on the chosen node would spend a point.
      const big = u.page.locator('.skilltree .node.big.has').first();
      if (!(await big.evaluate((e) => e.classList.contains('sel')))) await big.tap();
    }
    await sleep(500);
  };
  const social = async (panel) => {
    await u.openPanel(false);
    await stores(u, (s, p) => (s.social.panel.value = p), panel);
    await sleep(600);
  };

  // Held sideways first: the skill tree's card stays beside the tree.
  await sleep(1500);
  await open('skills');
  const side = await sheetParts(u);
  c.assert(side.card && side.card[0] >= side.tree[2] - 1, `844x390 skills: the card is not beside the tree`);
  await shot(u, 'upright-sheets-0-landscape-skills-844x390');
  await u.openPanel(false);
  rows.push(`844x390 skills: card beside the tree (${side.card.join(',')})`);

  await u.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
  await settled(u);

  const sheets = [
    ...PANELS.map((name) => [name, () => open(name)]),
    ['craft', () => open('shop', 'craft')],
    ['mail', () => open('market', 'mail')],
    ['friends', () => social('friends')],
    ['online', () => social('online')],
  ];
  for (const s of SHEET_SIZES) {
    await u.page.setViewportSize({ width: s.width, height: s.height });
    await settled(u);
    const seen = [];
    for (const [name, show] of sheets) {
      await show();
      const label = `${at(s)} ${name}`;
      const fit = await sheetFit(u);
      assertFit(c, fit, label);
      const parts = await sheetParts(u);
      c.assert(!parts.cut, `${label}: the title is cut`);
      if (name === 'skills') {
        c.assert(parts.rows === 2, `${label}: the header has ${parts.rows} rows`);
        c.assert(parts.wrapped.length === 0, `${label}: wrapped: ${parts.wrapped.join(', ')}`);
        c.assert(parts.card && parts.card[1] >= parts.tree[3] - 1, `${label}: the card is not under the tree`);
        c.assert(parts.card[2] - parts.card[0] >= s.width - 2, `${label}: the card is ${parts.card} wide`);
        c.assert(parts.slots === 6 && parts.icons >= 1, `${label}: ${parts.slots} bar slots, ${parts.icons} icons`);
        await shot(u, `upright-sheets-skills-${at(s)}`);
        rows.push(
          `${label}: header ${parts.head} px in 2 rows, tree ${parts.tree.join(',')}, card ${parts.card.join(',')}`,
        );
      } else {
        c.assert(parts.rows <= 1, `${label}: the header has ${parts.rows} rows`);
        if (s === PORTRAIT) await shot(u, `upright-sheets-${name}-${at(s)}`);
        seen.push(name);
      }
    }
    await u.openPanel(false);
    await stores(u, (st) => (st.social.panel.value = ''));
    rows.push(`${at(s)}: ${seen.join(', ')} fit with a one-row header`);
  }
  await u.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await u.close();
  return rows.join('; ');
}

/**
 * The bag's compare sheet (client.md §9.5 "Sheets"): at every size a tap on a bag item brings its sheet up over the
 * bottom of the bag's body with no scroll, its buttons whole and clear of each other and of the cards; sideways the doll
 * is left of the bag and the sheet under half the screen. An empty worn slot names itself; ✕ and Equip close it.
 */
export async function bagSheetStep(c, shot) {
  const rows = [];
  const u = await c.newPlayer({
    name: 'Tuyet',
    locale: 'vi',
    preset: 'ch1-done',
    screen: PHONE,
    init: [IOS],
    query: '&touch=1',
  });
  // Two Legendary axes: the longest cards the sheet has to hold beside the worn weapon.
  for (let i = 0; i < 2; i++) await c.debug.op(u.id, 'giveItem', { base: 'axe', ilvl: 12, rarity: 4 });
  await u.waitFor('s.economy && s.economy.bag >= 2', 10_000);
  const sheet = u.page.locator('[data-testid=bag-sheet]');
  const item = u.page.locator('.mmo-doll-bag .mmo-grid button.mmo-cell').first();
  const read = () =>
    u.page.evaluate(() => {
      const d = globalThis.document;
      const box = (e) => {
        const r = e.getBoundingClientRect();
        return [r.left, r.top, r.right, r.bottom].map(Math.round);
      };
      const el = d.querySelector('.mmo-sheet');
      if (!el) return null;
      const s = box(el);
      const buttons = [...el.querySelectorAll('.mmo-actions button')].map((b) => ({ name: b.textContent, at: box(b) }));
      const cards = el.querySelector('.mmo-compare');
      const meet = (a, b) => a[0] < b[2] - 1 && b[0] < a[2] - 1 && a[1] < b[3] - 1 && b[1] < a[3] - 1;
      const bad = [];
      buttons.forEach((b, i) => {
        if (b.at[0] < s[0] || b.at[2] > s[2] || b.at[1] < s[1] || b.at[3] > s[3]) bad.push(`${b.name} is cut ${b.at}`);
        if (cards && meet(b.at, box(cards))) bad.push(`${b.name} is over the cards`);
        for (const o of buttons.slice(i + 1)) if (meet(b.at, o.at)) bad.push(`${b.name} meets ${o.name}`);
      });
      // The changes are what the tap is for: the first two lines show without a scroll.
      const change = el.querySelectorAll('.mmo-diff .up, .mmo-diff .down')[1];
      if (change && box(change)[3] > s[3]) bad.push(`the second change is under the sheet's edge ${box(change)}`);
      const tall = buttons.filter((b) => b.at[3] - b.at[1] > 42).map((b) => b.name);
      if (tall.length > 0) bad.push(`wrapped: ${tall.join(', ')}`);
      const doll = box(d.querySelector('[data-testid=paper-doll]'));
      const grid = box(d.querySelector('.mmo-doll-bag .mmo-grid'));
      const text = el.textContent.trim();
      return { s, bad, doll, grid, text, wide: el.scrollWidth > el.clientWidth + 1, h: globalThis.innerHeight };
    });
  const check = async (screen, upright) => {
    const at = `${screen.width}x${screen.height}`;
    await u.openPanel(false);
    await u.page.setViewportSize({ width: screen.width, height: screen.height });
    await settled(u);
    await u.openPanel('bag');
    await settled(u);
    await item.tap();
    await sheet.waitFor({ timeout: 5000 });
    await settled(u);
    const r = await read();
    await shot(u, `bag-sheet-${at}`);
    c.assert(r.s[1] >= 0 && r.s[3] <= r.h && r.s[3] - r.s[1] >= 90, `${at}: the sheet is at ${r.s}`);
    c.assert(r.bad.length === 0, `${at}: ${r.bad.join('; ')}`);
    c.assert(!r.wide, `${at}: the sheet overflows sideways`);
    if (!upright) {
      c.assert(r.doll[2] <= r.grid[0], `${at}: the doll ${r.doll} is not left of the bag ${r.grid}`);
      c.assert(r.s[3] - r.s[1] <= r.h / 2, `${at}: the sheet is ${r.s[3] - r.s[1]} of ${r.h} px`);
    }
    assertFit(c, await sheetFit(u), `bag with an item picked ${at}`);
    await sheet.locator('.mmo-sheet-x').tap();
    await sheet.waitFor({ state: 'detached', timeout: 5000 });
    // An empty worn slot has no hover title on touch: the sheet says which one it is.
    const ghost = u.page.locator('[data-testid=paper-doll] .mmo-ghost').first();
    const name = await ghost.getAttribute('aria-label');
    await ghost.tap();
    await settled(u);
    const empty = await read();
    c.assert(empty?.text.startsWith(`${name}:`), `${at}: the empty ${name} slot says "${empty?.text}"`);
    await ghost.tap();
    rows.push(`${at}: sheet ${r.s.join(',')}`);
  };
  for (const screen of [PHONE, TINY]) await check(screen, false);
  await u.openPanel(false);
  await u.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
  for (const screen of [PORTRAIT, { width: 360, height: 740 }]) await check(screen, true);
  // Equip from the sheet wears it.
  await item.tap();
  const before = await stores(u, (s) => s.economy.worn.value.map((w) => w?.uid ?? w?.base ?? null).join());
  await sheet.locator('[data-act=equip]').tap();
  await untilTrue(
    'the axe worn',
    async () => (await stores(u, (s) => s.economy.worn.value.map((w) => w?.uid ?? w?.base ?? null).join())) !== before,
    { timeoutMs: 5000 },
  );
  await u.close();
  return `${rows.join('; ')}; an empty slot names itself, Equip wears it`;
}
