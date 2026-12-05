// Phone and desktop title-card layout checks for flows/mobile.mjs.
import { Account } from '../../lib/api.mjs';
import { Player } from '../../lib/browser.mjs';
import { settled } from '../../lib/page.mjs';
import { sleep } from '../../lib/stack.mjs';
import { PHONE, PORTRAIT, TINY } from './common.mjs';

/** The title cards' sizes (client.md §9.5 "Title cards"): upright phones, then the same phone held sideways. */
const TITLE_SIZES = [
  PORTRAIT,
  { width: 375, height: 667, touch: true },
  { width: 360, height: 740, touch: true },
  PHONE,
  TINY,
];

/**
 * The open title card's layout: the card inside the window, `sel` (the button that must stay reachable) inside the
 * card and the window and on top at its centre, the title on one line, the header's height, and whether the card's
 * scroll block (the hero list, the create choices) scrolls.
 */
function titleLayout(p, sel) {
  return p.page.evaluate((sel) => {
    const d = globalThis.document;
    const W = globalThis.innerWidth;
    const H = globalThis.innerHeight;
    const card = d.querySelector('#title .title-card');
    const btn = card.querySelector(sel);
    const r = card.getBoundingClientRect();
    const b = btn ? btn.getBoundingClientRect() : null;
    const h2 = card.querySelector('.row h2');
    const lh = parseFloat(globalThis.getComputedStyle(h2).lineHeight);
    const scroller = card.querySelector('.create-looks, .hero-list');
    const top = b ? d.elementFromPoint(b.left + b.width / 2, b.top + b.height / 2) : null;
    const rect = (x) => [x.left, x.top, x.right, x.bottom].map(Math.round);
    return {
      W,
      H,
      card: rect(r),
      btn: b ? rect(b) : null,
      cardIn: r.left >= -0.5 && r.top >= -0.5 && r.right <= W + 0.5 && r.bottom <= H + 0.5,
      btnIn:
        !!b &&
        b.top >= Math.max(0, r.top) - 0.5 &&
        b.bottom <= Math.min(H, r.bottom) + 0.5 &&
        b.left >= 0 &&
        b.right <= W,
      onTop: !!top && !!btn && btn.contains(top),
      titleLines: Math.round(h2.getBoundingClientRect().height / lh),
      head: Math.round(card.querySelector('.row').getBoundingClientRect().height),
      scrolls: !!scroller && scroller.scrollHeight > scroller.clientHeight + 1,
      sideways: d.documentElement.scrollWidth > W + 0.5,
    };
  }, sel);
}

/** A page of its own may sit under the loading screen this long: on Windows a cold one waits for the GPU to compile
 *  (issue 429), more slowly with the flow's other pages drawing. */
const LOADER_MS = 180_000;

/**
 * The title cards on a phone: held upright (opened so, no tap), then Chọn nhân vật and Tạo nhân vật at each size, Vào game and the create button inside the window and the card;
 * last a 1280x720 PC page, where the create card's choices block lays out exactly as the card's own rows did.
 */
export async function titleStep(c, shot) {
  const rows = [];
  const email = `e2e-${c.suffix}-tess@example.test`;
  const account = await new Account(c.stack.apiBase, email, 'vi').signIn(c.debug);
  const character = await account.createCharacter({ name: `Tess${c.suffix}`.slice(0, 16) });
  const p = new Player({
    browser: c.browser,
    stack: c.stack,
    account,
    character,
    report: c.report,
    name: 'Tess',
    locale: 'vi',
    screen: PORTRAIT,
  });
  await p.open();
  c.players.push(p);
  const from = Date.now();
  await p.page.goto(c.stack.pageUrl('&touch=1'), { waitUntil: 'domcontentloaded' });
  await p.page.locator('.mmo-realm-card:not([disabled])').first().tap({ timeout: LOADER_MS });
  rows.push(`the loading screen of a new phone page: ${Math.round((Date.now() - from) / 1000)} s`);
  await p.page.locator('.title-card.heroes .mmo-hero-enter').first().waitFor({ timeout: 15_000 });
  const at = (s) => `${s.width}x${s.height}`;
  const check = (label, l) => {
    c.assert(l.cardIn, `${label}: the card leaves the window ${JSON.stringify(l)}`);
    c.assert(l.btnIn && l.onTop, `${label}: the button is not in view ${JSON.stringify(l)}`);
    c.assert(l.titleLines === 1, `${label}: the title takes ${l.titleLines} lines`);
    c.assert(!l.sideways, `${label}: the page scrolls sideways`);
  };
  const line = (l) => `card ${l.card.join(',')}, button ${l.btn.join(',')}, header ${l.head}px`;

  const select = [];
  for (const s of TITLE_SIZES) {
    await p.page.setViewportSize({ width: s.width, height: s.height });
    await settled(p);
    const l = await titleLayout(p, '.mmo-hero-enter');
    check(`${at(s)} Chọn nhân vật`, l);
    await shot(p, `title-${at(s)}-select`);
    select.push(`${at(s)} ${line(l)}`);
  }
  rows.push(`Chọn nhân vật: ${select.join('; ')}`);

  await p.page.locator('.title-card.heroes .title-actions button').tap();
  await p.page.locator('.title-card.create').waitFor({ timeout: 10_000 });
  const create = [];
  for (const s of TITLE_SIZES) {
    await p.page.setViewportSize({ width: s.width, height: s.height });
    await settled(p);
    const l = await titleLayout(p, 'button[type=submit]');
    check(`${at(s)} Tạo nhân vật`, l);
    const locked = await p.page.evaluate(() => {
      const badge = globalThis.document.querySelector('.class-card.locked .class-level');
      if (!badge) return null;
      const b = badge.getBoundingClientRect();
      const card = badge.closest('.class-card').getBoundingClientRect();
      return b.width > 0 && b.left >= card.left - 0.5 && b.right <= card.right + 0.5 && b.bottom <= card.bottom + 0.5;
    });
    c.assert(locked !== false, `${at(s)}: the locked class's level badge leaves its card`);
    await shot(p, `title-${at(s)}-create`);
    // The choices scroll inside the card: at the end of them the create button is still in view.
    await p.page.evaluate(() => {
      const el = globalThis.document.querySelector('.create-looks');
      el.scrollTop = el.scrollHeight;
    });
    await sleep(300);
    const end = await titleLayout(p, 'button[type=submit]');
    check(`${at(s)} Tạo nhân vật scrolled`, end);
    if (l.scrolls) await shot(p, `title-${at(s)}-create-scrolled`);
    await p.page.evaluate(() => {
      globalThis.document.querySelector('.create-looks').scrollTop = 0;
    });
    create.push(`${at(s)} ${line(l)}${l.scrolls ? ', choices scroll' : ''}`);
  }
  rows.push(`Tạo nhân vật: ${create.join('; ')}`);
  await p.close();
  c.players.splice(c.players.indexOf(p), 1);

  // A PC: the select and create cards as before. The choices block laid out as the card's rows (`display: contents`
  // puts its children back in the card) gives the same boxes as the block itself.
  const pc = new Player({
    browser: c.browser,
    stack: c.stack,
    account,
    character,
    report: c.report,
    name: 'TessPC',
    locale: 'vi',
  });
  await pc.open();
  c.players.push(pc);
  await pc.page.goto(c.stack.pageUrl(), { waitUntil: 'domcontentloaded' });
  await pc.page.locator('.mmo-realm-card:not([disabled])').first().click({ timeout: LOADER_MS });
  await pc.page.locator('.title-card.heroes .mmo-hero-enter').first().waitFor({ timeout: 15_000 });
  await sleep(900);
  await shot(pc, 'title-1280x720-select');
  await pc.page.locator('.title-card.heroes .title-actions button').click();
  await pc.page.locator('.title-card.create').waitFor({ timeout: 10_000 });
  await sleep(900);
  await shot(pc, 'title-1280x720-create');
  const boxes = () =>
    pc.page.evaluate(() =>
      [
        ...globalThis.document.querySelectorAll(
          '.title-card.create, .title-card.create .create-looks > *, .title-card.create form',
        ),
      ]
        .map((el) => {
          const r = el.getBoundingClientRect();
          return [r.left, r.top, r.width, r.height].map(Math.round).join(',');
        })
        .join(' '),
    );
  const ours = await boxes();
  await pc.page.addStyleTag({ content: '.create-looks { display: contents !important; }' });
  await sleep(300);
  const before = await boxes();
  c.assert(ours === before, `1280x720: the create card moved: ${ours} vs ${before}`);
  rows.push('1280x720: the select card as before, the create card the same boxes as without the choices block');
  await pc.close();
  c.players.splice(c.players.indexOf(pc), 1);
  return rows.join('; ');
}
