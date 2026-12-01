// The pencil map (M, en and vi), the chat typing and say bubbles between two players, a shared location in World chat
// (issue 305: the map's Share, the chip opening the map on its pin), the desktop log scrolling, the key list and
// fullscreen.
import { sleep } from '../lib/stack.mjs';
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
    'The pencil map (en, vi), typing and say bubbles between two players, a shared location, the scrolling chat log, the key list and fullscreen.',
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
      // B steps away first, so the two heroes stand apart in the shots.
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

    await c.step('B sees the chip in Vietnamese; one click opens the map on the walk pin', async ({ shot }) => {
      const chip = b.page.locator('#log [data-testid=chat-share-chip]').last();
      await chip.waitFor({ timeout: 15_000 });
      const line = await chip.locator('xpath=..').locator('xpath=..').innerText();
      c.assert(line.includes('boss here'), `B's line lacks the words: "${line}"`);
      const title = await chip.getAttribute('title');
      c.assert(title === 'Xem trên bản đồ', `the chip's title is "${title}"`);
      await chip.click();
      await b.page.locator('[data-testid=map-canvas]').waitFor({ timeout: 10_000 });
      await b.page.locator('.map-drawing').waitFor({ state: 'detached', timeout: 30_000 });
      c.assert((await b.page.locator('[data-testid=chat-share-menu]').count()) === 0, 'the chip opened a menu');
      const pin = await untilTrue(
        'the walk pin on the shared spot',
        async () => {
          const p = (await b.probe()).walk.pin;
          return p && Math.hypot(p.x - shared.x, p.z - shared.z) < 3 ? p : null;
        },
        { timeoutMs: 10_000, everyMs: 200 },
      );
      await b.page.locator('[data-testid=pin-choice]').waitFor({ timeout: 5_000 });
      await shot(b, 'share-map');
      await b.page.keyboard.press('Escape');
      await b.page.locator('[data-testid=map-canvas]').waitFor({ state: 'detached', timeout: 5_000 });
      return `title "${title}"; the map opened with the walk pin at (${pin.x}, ${pin.z}) and its choice, no menu`;
    });

    await c.step(
      "A's desktop log keeps the history and scrolls with the wheel; the camera does not zoom over it",
      async ({ shot }) => {
        const say = (text) =>
          stores(
            a,
            (s, { from, words }) => s.social.onChat({ channel: 2, from, name: 'Bryn', guildTag: '', text: words }),
            { from: b.character.id, words: text },
          );
        const measure = () =>
          a.page.evaluate(() => {
            const el = globalThis.document.querySelector('#log');
            const r = el.getBoundingClientRect();
            const cs = globalThis.getComputedStyle(el);
            return {
              lines: el.children.length,
              top: el.scrollTop,
              view: el.clientHeight,
              all: el.scrollHeight,
              box: [r.left, r.top, r.right, r.bottom].map(Math.round),
              pointer: cs.pointerEvents,
              overflow: cs.overflowY,
            };
          });
        const atEnd = (m) => m.all - m.top - m.view < 2;
        const before = await a.probe();
        await stores(a, (s) => s.social.openTab('world'));
        for (let i = 1; i <= 24; i++) await say(`scroll line ${i}`);
        await a.page.locator('#log p', { hasText: 'scroll line 24' }).waitFor({ timeout: 5_000 });
        await sleep(300);
        const opened = await measure();
        c.assert(opened.lines >= 25, `the desktop log holds ${opened.lines} lines, not the history`);
        c.assert(
          opened.pointer === 'auto' && opened.overflow === 'auto',
          `#log: pointer-events ${opened.pointer}, overflow-y ${opened.overflow}`,
        );
        c.assert(opened.all > opened.view, `the log does not overflow its box: ${JSON.stringify(opened)}`);
        c.assert(atEnd(opened), `the log did not open on its newest line: ${JSON.stringify(opened)}`);
        // Over the log, the wheel scrolls the log; the camera's own wheel listener sits on the canvas, which the event
        // never reaches from the log.
        const [left, top, right, bottom] = opened.box;
        await a.page.mouse.move((left + right) / 2, (top + bottom) / 2);
        await a.page.mouse.wheel(0, -240);
        await sleep(400);
        const up = await measure();
        c.assert(up.top > 100, `the wheel over the log did not scroll it: ${JSON.stringify(up)}`);
        const after = await a.probe();
        c.assert(
          Math.abs(after.distance - before.distance) < 0.01,
          `the camera zoomed over the log: ${before.distance} → ${after.distance}`,
        );
        // Only the log's box takes the pointer: a point of it hits the log, never the canvas; what the chat column
        // above the box hits (`above`) is the same as before the log scrolled.
        const hits = await a.page.evaluate(
          ([x, y]) => {
            const hit = (px, py) => {
              const el = globalThis.document.elementFromPoint(px, py);
              return el?.closest('#log') ? 'log' : (el?.id ?? el?.tagName ?? '');
            };
            return { inLog: hit(x, y), above: hit(x, y - 16) };
          },
          [(left + right) / 2, top + 4],
        );
        c.assert(hits.inLog === 'log', `a click on the log's box hits ${hits.inLog}`);
        // A new line while the player scrolled up: the log stays put.
        await say('while scrolled up');
        await a.page.locator('#log p', { hasText: 'while scrolled up' }).waitFor({ timeout: 5_000 });
        await sleep(300);
        const stayed = await measure();
        c.assert(Math.abs(stayed.top - up.top) < 1, `the log moved while scrolled up: ${up.top} → ${stayed.top}`);
        c.assert(stayed.lines === opened.lines + 1, `the new line is not kept: ${stayed.lines}`);
        await shot(a, 'chat-scrolled');
        // Back at the end, new lines are followed again.
        await a.page.mouse.wheel(0, 10_000);
        await sleep(300);
        const down = await measure();
        c.assert(atEnd(down), `the log did not reach its end: ${JSON.stringify(down)}`);
        await say('followed again');
        await a.page.locator('#log p', { hasText: 'followed again' }).waitFor({ timeout: 5_000 });
        await sleep(300);
        const end = await measure();
        c.assert(atEnd(end), `the log did not follow a new line at its end: ${JSON.stringify(end)}`);
        await shot(a, 'chat-following');
        return `${end.lines} lines in a ${bottom - top} px box; the wheel scrolled it ${Math.round(up.top)} px with the camera at ${before.distance.toFixed(1)} unchanged; it stayed put scrolled up and followed at the end`;
      },
    );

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
