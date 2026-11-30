// Friends (mmo.md §11.8): A on a desktop sends a request from B's player menu, B on a phone gets the notice pushed (no
// poll) and accepts, both lists show the other online, A whispers B from the list, A opens B's Details card from the
// row (client.md §11.2) and presses Theo sau (following starts; the card's Dừng theo sau ends it), then A removes B
// from the card and both lists are empty. In Vietnamese; the phone panel is measured at 844x390 and 667x375, the
// phone card at 844x390 and 667x290.
import { openCard, personCard, seeOther, stores, untilTrue } from '../lib/page.mjs';
import { sleep } from '../lib/stack.mjs';

const PHONE = { width: 844, height: 390, touch: true };
const SMALL = { width: 667, height: 375, touch: true };
/** The smallest phone held sideways (the player sheet's floor, client.md §9.5). */
const TINY = { width: 667, height: 290, touch: true };
const walkOf = async (p) => (await p.probe()).walk;
/** Opens A's Friends panel unless it is open. */
async function friendsOpen(p, name) {
  const row = p.page.locator(`.mmo-friend[data-name="${name}"]`);
  if (!(await row.isVisible())) await p.page.locator('#friends-button').click();
  await row.waitFor({ state: 'visible', timeout: 8000 });
  return row;
}
/** The poll fallback is 30 s: a notice sooner than this came through the pushed marker. */
const PUSHED_MS = 20_000;

/** The open Friends panel on `p`: inside the screen, no row wider than the panel, every button of a row tappable. */
function measure(p) {
  return p.page.evaluate(() => {
    const doc = globalThis.document;
    const panel = doc.querySelector('.mmo-panel');
    if (!panel) return { open: false };
    const r = panel.getBoundingClientRect();
    const body = panel.querySelector('.body');
    const buttons = [...panel.querySelectorAll('.mmo-friend .btn, .mmo-friend-request .btn')].map((b) =>
      b.getBoundingClientRect(),
    );
    return {
      open: true,
      inside: r.left >= 0 && r.top >= 0 && r.right <= globalThis.innerWidth && r.bottom <= globalThis.innerHeight,
      noSideScroll: body.scrollWidth <= body.clientWidth + 1,
      buttons: buttons.length,
      minHeight: Math.round(Math.min(...buttons.map((b) => b.height))),
      clipped: buttons.filter((b) => b.left < r.left - 0.5 || b.right > r.right + 0.5).length,
    };
  });
}

const friendNames = (p) =>
  stores(p, async (s) => {
    const list = await s.social.loadFriends();
    return list ? list.friends.map((f) => `${f.name}:${f.online ? 'on' : 'off'}`) : null;
  });

export default {
  title:
    'A sends a friend request from the player menu, B (phone) gets it pushed and accepts, both see the other online, A whispers B from the list and removes B.',
  async run(c) {
    let a;
    let b;
    /** When A pressed "Kết bạn": the notice on B is timed from here. */
    let sentAt = 0;
    await c.step('A on a desktop and B on a phone, both in Vietnamese in Hearthmere', async () => {
      [a, b] = await Promise.all([
        c.newPlayer({ name: 'Aria', locale: 'vi' }),
        c.newPlayer({ name: 'Bryn', locale: 'vi', screen: PHONE, query: '&touch=1' }),
      ]);
      await seeOther(a, b.character.name);
      await seeOther(b, a.character.name);
      c.assert(
        await b.page.evaluate(() => globalThis.document.body.classList.contains('touch')),
        'B is not in touch mode',
      );
      return `${a.character.name} (1280x720) and ${b.character.name} (844x390, touch)`;
    });

    await c.step('A opens B\'s player menu: "Kết bạn" is there; A presses it', async ({ shot }) => {
      const them = await untilTrue(
        `${b.character.name} on A's screen`,
        async () => {
          const o = await seeOther(a, b.character.name);
          return o.sx > 0 ? o : null;
        },
        { timeoutMs: 15_000, everyMs: 300 },
      );
      await a.page.mouse.move(them.sx, them.sy - 24);
      await a.page.mouse.down({ button: 'right' });
      await a.page.mouse.up({ button: 'right' });
      const button = a.page.locator('#player-card [data-act=friend]');
      await button.waitFor({ timeout: 5000 });
      c.assert((await button.innerText()).trim() === 'Kết bạn', `the button reads "${await button.innerText()}"`);
      await shot(a, 'player-menu-add-friend');
      sentAt = Date.now();
      await button.click();
      const sent = await untilTrue("the request among A's sent ones", () =>
        stores(a, (s) => s.social.overview.value?.friendRequestsSent?.length ?? 0),
      );
      await untilTrue('the menu to drop "Kết bạn"', async () => (await button.count()) === 0, { timeoutMs: 5000 });
      await a.page.locator('#player-card button').first().click();
      return `${sent} request waiting; the menu no longer offers it`;
    });

    await c.step('B gets the request notice pushed and accepts it on the phone', async ({ shot }) => {
      const notice = b.page.locator('[data-testid=friend-request]');
      await notice.waitFor({ state: 'visible', timeout: 35_000 });
      const ms = Date.now() - sentAt;
      c.assert(ms < PUSHED_MS, `the notice took ${ms} ms: the poll, not the pushed marker`);
      c.assert((await notice.innerText()).includes(a.character.name), 'the notice does not name A');
      await shot(b, 'request-notice-phone');
      await notice.locator('[data-act=friend-accept]').tap();
      await notice.waitFor({ state: 'detached', timeout: 10_000 });
      return `the notice came ${ms} ms after A pressed; accepted`;
    });

    await c.step('A hears of it and both lists show the other online', async ({ shot }) => {
      await a.waitFor(
        `s.social.chat.some(l => l.text.includes('${b.character.name}') && l.text.includes('đồng ý'))`,
        20_000,
      );
      const aSees = await untilTrue("B online on A's list", async () => {
        const n = await friendNames(a);
        return n?.includes(`${b.character.name}:on`) ? n : null;
      });
      const bSees = await untilTrue("A online on B's list", async () => {
        const n = await friendNames(b);
        return n?.includes(`${a.character.name}:on`) ? n : null;
      });
      await a.page.locator('#friends-button').click();
      const row = a.page.locator(`.mmo-friend[data-name="${b.character.name}"]`);
      await row.waitFor({ timeout: 5000 });
      c.assert((await row.getAttribute('data-online')) === '1', 'B is not shown online');
      await sleep(300);
      await shot(a, 'friends-panel-desktop');
      return `A: ${aSees.join(', ')}; B: ${bSees.join(', ')}`;
    });

    await c.step('B opens Friends from the phone menu; it fits 844x390 and 667x375', async ({ shot }) => {
      await b.page.locator('#menu button[data-menu="menu"]').tap();
      await b.page.locator('#touch-friends-button').waitFor({ state: 'visible', timeout: 5000 });
      await b.page.locator('#touch-friends-button').tap();
      await b.page.locator(`.mmo-friend[data-name="${a.character.name}"]`).waitFor({ timeout: 8000 });
      const rows = [];
      for (const screen of [PHONE, SMALL]) {
        const at = `${screen.width}x${screen.height}`;
        await b.page.setViewportSize({ width: screen.width, height: screen.height });
        await sleep(800);
        const m = await measure(b);
        c.assert(m.open && m.inside && m.noSideScroll, `${at}: ${JSON.stringify(m)}`);
        c.assert(m.buttons >= 3 && m.minHeight >= 36 && m.clipped === 0, `${at}: ${JSON.stringify(m)}`);
        await shot(b, `friends-panel-phone-${at}`);
        rows.push(`${at}: ${m.buttons} buttons, ≥${m.minHeight} px, none clipped`);
      }
      await b.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      await b.page.locator('.mmo-panel header .btn').first().tap();
      return rows.join('; ');
    });

    await c.step("B opens A's Details card on the phone: a sheet at 844x390 and 667x290", async ({ shot }) => {
      const an = a.character.name;
      await b.page.locator('#menu button[data-menu="menu"]').tap();
      await b.page.locator('#touch-friends-button').waitFor({ state: 'visible', timeout: 5000 });
      await b.page.locator('#touch-friends-button').tap();
      await openCard(b, `.mmo-friend[data-name="${an}"]`, an, { tap: true });
      c.assert(
        await b.page.locator('#person-card.mmo-player-sheet').isVisible(),
        'the card is not a sheet on the phone',
      );
      const rows = [];
      for (const screen of [PHONE, TINY]) {
        const at = `${screen.width}x${screen.height}`;
        await b.page.setViewportSize({ width: screen.width, height: screen.height });
        await sleep(800);
        const m = await personCard(b);
        c.assert(m.open && m.inside && m.clipped === 0 && m.minHeight >= 40, `${at}: ${JSON.stringify(m)}`);
        c.assert(m.acts[0] === 'follow', `${at}: Theo sau is not first: ${m.acts}`);
        await shot(b, `person-card-phone-${at}`);
        rows.push(`${at}: ${m.acts.length + m.off.length} buttons, ≥${m.minHeight} px, none cut off`);
      }
      await b.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      await b.page.locator('#person-card [data-act=close]').tap();
      await b.page.locator('#person-card').waitFor({ state: 'detached', timeout: 5000 });
      await b.page.locator('.mmo-panel header .btn').first().tap();
      return rows.join('; ');
    });

    await c.step('A whispers B from the list; B gets the line', async ({ shot }) => {
      await a.page.locator(`.mmo-friend[data-name="${b.character.name}"] [data-act=whisper]`).click();
      await untilTrue('the whisper tab on B', () =>
        stores(a, (s) => s.social.tab.value === 'whisper' && s.social.whisperTo.value?.name),
      );
      await stores(a, (s) => {
        s.social.draft.value = 'chào bạn mới';
        return s.social.say();
      });
      await b.waitFor("s.social.chat.some(l => l.channel === 7 && l.text === 'chào bạn mới')", 15_000);
      await shot(a, 'whisper-from-list');
      return 'B has the whisper';
    });

    await c.step("A opens B's Details card from the friend row and presses Theo sau: A follows B", async ({ shot }) => {
      const bn = b.character.name;
      await friendsOpen(a, bn);
      await openCard(a, `.mmo-friend[data-name="${bn}"]`, bn);
      // Where B stands comes from the online list, read once as the card opens.
      const card = await untilTrue('Đi tới on the card (B in this zone)', async () => {
        const m = await personCard(a);
        return m.acts?.includes('goto') ? m : null;
      });
      c.assert(card.inside, `the card is off the screen: ${JSON.stringify(card)}`);
      for (const want of ['Cấp', 'Trực tuyến', 'Bạn bè'])
        c.assert(card.text.includes(want), `no "${want}": ${card.text}`);
      for (const act of ['follow', 'goto', 'whisper', 'party', 'remove', 'mute']) {
        c.assert(card.acts.includes(act), `no "${act}" on the card: ${card.acts}`);
      }
      c.assert(card.acts[0] === 'follow', `Theo sau is not first: ${card.acts}`);
      await sleep(300);
      await shot(a, 'person-card-desktop-1280x720');
      await a.page.locator('#person-card [data-act=follow]').click();
      await a.page.locator('#person-card').waitFor({ state: 'detached', timeout: 5000 });
      const start = await untilTrue('A to start following B', async () => {
        const w = await walkOf(a);
        return w.follow === 'going' || w.follow === 'following' ? w : null;
      });
      await untilTrue('A following B', async () => (await walkOf(a)).follow === 'following', { timeoutMs: 30_000 });
      const badge = a.page.locator('[data-testid=auto-walk]');
      await badge.waitFor({ state: 'visible', timeout: 5000 });
      c.assert((await badge.innerText()).includes(`Đang theo sau ${bn}`), `badge: ${await badge.innerText()}`);
      await shot(a, 'following-from-card');
      return `walk ${start.follow} then following; the badge reads "${(await badge.innerText()).replace(/\s+/g, ' ')}"`;
    });

    await c.step('A opens the card again: it offers Dừng theo sau, which ends the follow', async ({ shot }) => {
      const bn = b.character.name;
      await friendsOpen(a, bn);
      const card = await openCard(a, `.mmo-friend[data-name="${bn}"]`, bn);
      c.assert(card.acts[0] === 'follow-stop', `the first button is not "follow-stop": ${card.acts}`);
      c.assert(card.text.includes(`Đang theo sau ${bn}`), `the card does not say it follows: ${card.text}`);
      await shot(a, 'person-card-following');
      await a.page.locator('#person-card [data-act=follow-stop]').click();
      await untilTrue('the follow to end', async () => {
        const w = await walkOf(a);
        return w.follow === '' && w.mode === null;
      });
      await a.page.locator('[data-testid=auto-walk]').waitFor({ state: 'detached', timeout: 5000 });
      await untilTrue('the card to offer Theo sau again', async () => (await personCard(a)).acts?.[0] === 'follow', {
        timeoutMs: 5000,
      });
      return 'stopped; the badge is gone and the card offers Theo sau again';
    });

    await c.step('A removes B from the card (asked twice); both lists are empty', async ({ shot }) => {
      const row = a.page.locator(`.mmo-friend[data-name="${b.character.name}"]`);
      await a.page.locator('#person-card [data-act=remove]').click();
      await a.page.locator('#person-card [data-act=remove-sure]').click();
      await row.waitFor({ state: 'detached', timeout: 10_000 });
      const aLeft = await friendNames(a);
      const bLeft = await friendNames(b);
      c.assert(aLeft?.length === 0 && bLeft?.length === 0, `left: A ${aLeft}, B ${bLeft}`);
      const card = await untilTrue('the card to offer Kết bạn', async () => {
        const m = await personCard(a);
        return m.acts?.includes('friend') ? m : null;
      });
      c.assert(!card.text.includes('Bạn bè'), `the card still says friend: ${card.text}`);
      await shot(a, 'removed');
      await a.page.locator('#person-card [data-act=close]').click();
      return 'both lists empty; the card now offers Kết bạn';
    });

    await c.step('B (phone) holds a finger on A: the player sheet offers "Kết bạn" again', async ({ shot }) => {
      const them = await untilTrue(
        `${a.character.name} on B's screen`,
        async () => {
          const o = await seeOther(b, a.character.name);
          return o.sx > 0 ? o : null;
        },
        { timeoutMs: 15_000, everyMs: 300 },
      );
      const cdp = await b.context.newCDPSession(b.page);
      const point = [{ x: them.sx, y: them.sy - 24 }];
      await cdp.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: point });
      await sleep(900);
      await cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
      await cdp.detach();
      const button = b.page.locator('#player-card.mmo-player-sheet [data-act=friend]');
      await button.waitFor({ state: 'visible', timeout: 5000 });
      const box = await button.boundingBox();
      c.assert(box && box.height >= 36, `the button is ${box?.height} px tall`);
      await shot(b, 'player-sheet-add-friend-phone');
      await b.page.locator('#player-card header .btn').first().tap();
      return `in the sheet, ${Math.round(box.height)} px tall`;
    });
  },
};
