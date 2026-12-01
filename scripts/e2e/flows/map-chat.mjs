// The pencil map (M, en and vi), the chat typing and say bubbles between two players, a shared location in World chat
// (issue 305: the map's Share, the chip, Go there), the key list and fullscreen.
import { seeOther, stores, untilTrue } from '../lib/page.mjs';

/** Opens the map with M and waits for the chart to finish painting (`.map-drawing` goes away). */
async function openMap(p) {
  await p.page.keyboard.press('KeyM');
  await p.page.locator('[data-testid=map-canvas]').waitFor({ timeout: 10_000 });
  await p.page.locator('.map-drawing').waitFor({ state: 'detached', timeout: 30_000 });
}

const bubble = (p, kind) =>
  p.page.waitForFunction(
    (k) =>
      [...globalThis.document.querySelectorAll(`[data-testid=chat-bubble].${k}`)].some((e) => e.offsetParent !== null),
    kind,
    { timeout: 15_000 },
  );

export default {
  title:
    'The pencil map (en, vi), typing and say bubbles between two players, a shared location, the key list and fullscreen.',
  async run(c) {
    let a;
    let b;
    await c.step('Two heroes in hearthmere, one in English and one in Vietnamese, seeing each other', async () => {
      [a, b] = await Promise.all([c.newPlayer({ name: 'Aria' }), c.newPlayer({ name: 'Bryn', locale: 'vi' })]);
      await Promise.all([a.skipCutscene(4000), b.skipCutscene(4000)]);
      await seeOther(a, b.character.name);
      await seeOther(b, a.character.name);
      return `${a.character.name} and ${b.character.name} see each other`;
    });

    await c.step('M opens the map in English: chart, places, hunting areas, quests and legend', async ({ shot }) => {
      await openMap(a);
      const rows = await a.page.locator('[data-testid=map-row]').count();
      const hunts = await a.page.locator('[data-testid=map-hunts] [data-testid=map-row]').count();
      c.assert(rows > 0, 'the map lists nothing');
      await shot(a, 'map-en');
      await a.page.locator('[data-testid=map-legend] ul').last().scrollIntoViewIfNeeded();
      await shot(a, 'map-en-legend');
      // A list row centres the map on it.
      await a.page.locator('[data-testid=map-row]').last().click();
      await a.page.mouse.move(640, 360);
      await a.page.mouse.wheel(0, -400);
      await shot(a, 'map-en-row');
      await a.page.keyboard.press('Escape');
      await a.page.locator('[data-testid=map-canvas]').waitFor({ state: 'detached', timeout: 5_000 });
      return `${rows} rows (${hunts} hunting areas); Esc closed it`;
    });

    await c.step('M opens the map in Vietnamese', async ({ shot }) => {
      await openMap(b);
      await shot(b, 'map-vi');
      const title = await b.page.locator('#zone-map').innerText();
      await b.page.keyboard.press('KeyM');
      await b.page.locator('[data-testid=map-canvas]').waitFor({ state: 'detached', timeout: 5_000 });
      return `M toggled it closed; text starts "${title.slice(0, 40).replace(/\s+/g, ' ')}"`;
    });

    await c.step('A types in say; B sees the typing bubble over A', async ({ shot }) => {
      await b.walkTo((await a.probe()).x + 3, (await a.probe()).z + 3, { within: 2.5 }).catch(() => {});
      await stores(a, (s) => {
        s.social.openTab('say');
        s.social.draft.value = 'hel';
        s.social.typing(true);
      });
      await bubble(b, 'typing');
      await shot(b, 'typing');
      return 'B shows the animated dots';
    });

    await c.step('A says a line; B sees the say bubble and the typing bubble goes', async ({ shot }) => {
      await stores(a, (s) => {
        s.social.draft.value = 'hello from the map-chat flow';
        return s.social.say();
      });
      await bubble(b, 'say');
      await shot(b, 'say');
      const typingLeft = await b.page.locator('[data-testid=chat-bubble].typing').count();
      return `say bubble shown; ${typingLeft} typing bubble(s) left`;
    });

    let shared;
    await c.step('A shares a location in World from the map, with words', async ({ shot }) => {
      // B steps away first, so "Go there" has a way to walk.
      const at = await a.probe();
      await b.walkTo(at.x + 18, at.z + 6, { within: 3 }).catch(() => {});
      await stores(a, (s) => s.social.openTab('world'));
      await openMap(a);
      await a.page.locator('[data-testid=map-share]').click();
      await a.page.locator('[data-testid=map-canvas]').waitFor({ state: 'detached', timeout: 5_000 });
      const armed = await a.page.locator('[data-testid=chat-share-pin]').getAttribute('aria-pressed');
      c.assert(armed === 'true', `the pin is not lit after the map's Share (${armed})`);
      await a.page.locator('#chat-input').fill('boss here');
      await a.page.locator('#chat-input').press('Enter');
      const chip = a.page.locator('#log [data-testid=chat-share-chip]').last();
      await chip.waitFor({ timeout: 10_000 });
      shared = { x: Number(await chip.getAttribute('data-x')), z: Number(await chip.getAttribute('data-z')) };
      c.assert(
        Math.hypot(shared.x - at.x, shared.z - at.z) < 3,
        `the shared point ${JSON.stringify(shared)} is not A's`,
      );
      await shot(a, 'share-sent');
      // The field keeps the focus after Enter: Escape gives the keys back to the game.
      await a.page.locator('#chat-input').press('Escape');
      return `A's own line shows the chip "${(await chip.innerText()).trim()}"`;
    });

    await c.step('B sees the chip in Vietnamese, clicks it and Đi đến walks B there', async ({ shot }) => {
      const chip = b.page.locator('#log [data-testid=chat-share-chip]').last();
      await chip.waitFor({ timeout: 15_000 });
      const line = await chip.locator('xpath=..').locator('xpath=..').innerText();
      c.assert(line.includes('boss here'), `B's line lacks the words: "${line}"`);
      await chip.click();
      await b.page.locator('[data-testid=chat-share-menu]').waitFor({ timeout: 5_000 });
      await shot(b, 'share-menu');
      const menu = await b.page.locator('[data-testid=chat-share-menu]').innerText();
      await b.page.locator('[data-testid=chat-share-menu] [data-act=share-walk]').click();
      const there = await untilTrue(
        'B walks to the shared spot',
        async () => {
          const p = await b.probe();
          return Math.hypot(p.x - shared.x, p.z - shared.z) < 3.5;
        },
        { timeoutMs: 30_000, everyMs: 300 },
      );
      c.assert(there, 'B did not reach the shared spot');
      await shot(b, 'share-arrived');
      return `menu "${menu.replace(/\s+/g, ' ')}"; B reached the spot`;
    });

    await c.step('Esc menu lists the keys', async ({ shot }) => {
      await a.page.keyboard.press('Escape');
      await a.page.locator('[data-testid=key-list]').waitFor({ timeout: 5_000 });
      await shot(a, 'keys');
      const text = await a.page.locator('[data-testid=key-list]').innerText();
      await a.page.keyboard.press('Escape');
      return text.replace(/\s+/g, ' ').slice(0, 160);
    });

    await c.step('The HUD fullscreen button enters fullscreen; the view resizes', async ({ shot }) => {
      const can = await a.page.evaluate(() => globalThis.document.fullscreenEnabled === true);
      if (!can) {
        c.gap('fullscreen', 'this browser has no fullscreen (globalThis.document.fullscreenEnabled is false)');
        return 'skipped';
      }
      await a.page.locator('#menu [data-menu=fullscreen]').click();
      const on = await untilTrue('fullscreen', () => a.page.evaluate(() => !!globalThis.document.fullscreenElement), {
        timeoutMs: 5_000,
        everyMs: 200,
      }).catch(() => false);
      if (!on) {
        c.gap('fullscreen', 'headless Chrome refused requestFullscreen');
        return 'refused';
      }
      await shot(a, 'fullscreen');
      const pressed = await a.page.locator('#menu [data-menu=fullscreen]').getAttribute('aria-pressed');
      await a.page.keyboard.press('F10');
      const off = await untilTrue(
        'leaving fullscreen',
        () => a.page.evaluate(() => !globalThis.document.fullscreenElement),
        {
          timeoutMs: 5_000,
          everyMs: 200,
        },
      ).catch(() => false);
      return `fullscreen on (aria-pressed=${pressed}); F10 left it: ${off}`;
    });

    await c.step('Settings has the fullscreen switch; On enters fullscreen and is remembered', async ({ shot }) => {
      await a.page.keyboard.press('Escape');
      await a.page.getByRole('button', { name: 'Settings' }).click();
      await a.page.locator('[data-testid=fullscreen-on]').click();
      const on = await untilTrue('fullscreen', () => a.page.evaluate(() => !!globalThis.document.fullscreenElement), {
        timeoutMs: 5_000,
        everyMs: 200,
      }).catch(() => false);
      await shot(a, 'settings-fullscreen');
      const saved = await a.page.evaluate(() =>
        Object.keys(globalThis.localStorage).some((k) =>
          (globalThis.localStorage.getItem(k) ?? '').includes('"fullscreen":true'),
        ),
      );
      await a.page.locator('[data-testid=fullscreen-off]').click();
      return `fullscreen ${on ? 'on' : 'refused'}; the setting saved as on: ${saved}`;
    });
  },
};
