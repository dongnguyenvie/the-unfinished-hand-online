// The online list and the chat on one row each (owner's report, 2026-11-30), in Vietnamese: on a desktop at 1280x720
// and 1150x500 every hero in the online list is one line (the name, the level, class and zone on one line, the buttons
// side by side) inside the window, and the chat's channel tabs with "Online" are one row; on a phone (844x390, 667x375)
// the list is a sheet whose rows may wrap but leave nothing outside it. Then the phone chat's Send button: pale while
// the field is empty, a tap sends the line as Enter does, empties the field and keeps the focus there.
import { stores, untilTrue } from '../lib/page.mjs';
import { sleep } from '../lib/stack.mjs';

const DESKTOP = [
  { width: 1280, height: 720 },
  { width: 1150, height: 500 },
];
const PHONE = { width: 844, height: 390, touch: true };
const PHONES = [PHONE, { width: 667, height: 375, touch: true }];
/** The same phones with the keyboard up: what is left of the height above it in landscape. */
const KEYBOARD = [
  { width: 844, height: 190, touch: true },
  { width: 667, height: 180, touch: true },
];

/** The online panel and its rows: each row's lines (distinct tops of the name, info and buttons), cut info, overflow. */
function measure(p) {
  return p.page.evaluate(() => {
    const d = globalThis.document;
    const r = (el) => el.getBoundingClientRect();
    const panel = d.querySelector('.mmo-panel.online');
    const pr = r(panel);
    const rows = [...panel.querySelectorAll('.mmo-online-row')].map((row) => {
      const parts = [
        row.querySelector('.who > :first-child'),
        row.querySelector('.info'),
        ...row.querySelectorAll('.btn'),
      ];
      const info = row.querySelector('.info');
      const out = [...row.querySelectorAll('*')].filter((el) => {
        const e = r(el);
        return e.width > 0 && (e.left < pr.left - 1 || e.right > pr.right + 1);
      }).length;
      const btns = [...row.querySelectorAll('.btn')].map((b) => Math.round(r(b).top));
      return {
        name: row.dataset.name,
        lines: new Set(parts.map((el) => Math.round(r(el).top + r(el).height / 2) >> 3)).size,
        btnRows: new Set(btns).size,
        infoLines: Math.round(r(info).height / Number.parseFloat(globalThis.getComputedStyle(info).lineHeight || '18')),
        infoCut: info.scrollWidth > info.clientWidth + 1,
        out,
      };
    });
    const chat = d.querySelector('#chat');
    return {
      chatRight: chat ? Math.round(chat.getBoundingClientRect().right) : 0,
      panel: [pr.left, pr.top, pr.right, pr.bottom].map(Math.round),
      inScreen: pr.left >= 0 && pr.top >= 0 && pr.right <= globalThis.innerWidth && pr.bottom <= globalThis.innerHeight,
      rows,
    };
  });
}

/** The desktop chat's tab row: how many rows its buttons take, and its width against the log's. */
function tabs(p) {
  return p.page.evaluate(() => {
    const d = globalThis.document;
    const r = (el) => el.getBoundingClientRect();
    const t = d.querySelector('#chat .mmo-tabs');
    const tops = [...t.children].map((el) => Math.round(r(el).top));
    const last = r(t.lastElementChild);
    return {
      rows: new Set(tops).size,
      count: t.children.length,
      tabs: Math.round(r(t).width),
      used: Math.round(last.right - r(t).left),
      input: Math.round(r(d.querySelector('#chat-input')).width),
    };
  });
}

const openOnline = async (p) => {
  await stores(p, (s) => {
    s.social.panel.value = 'online';
  });
  await p.page.locator('[data-testid=online-list]').waitFor({ timeout: 10_000 });
};

const listed = (p, names) =>
  untilTrue(
    `${names.join(', ')} in ${p.name}'s list`,
    async () => {
      const got = await p.page.locator('.mmo-online-row').evaluateAll((rs) => rs.map((r) => r.dataset.name));
      return names.every((n) => got.includes(n)) ? got : null;
    },
    { timeoutMs: 20_000, everyMs: 1000 },
  );

export default {
  // The production bundle, as deployed: the live site's stylesheet order (flows/mobile.mjs).
  web: 'build',
  title:
    'The online list is one line a hero on a desktop (1280x720, 1150x500) and wraps inside its sheet on a phone; the chat tabs are one row; the phone chat has a Send button.',
  async run(c) {
    let a;
    let b;
    let k;
    let ph;

    await c.step('Three Vietnamese heroes in Hearthmere: A on a desktop, B and K online', async () => {
      [a, b, k] = await Promise.all([
        c.newPlayer({ name: 'Nolan', cls: 'strider', locale: 'vi' }),
        c.newPlayer({ name: 'KhachQuaDuong', cls: 'strider', locale: 'vi' }),
        c.newPlayer({ name: 'ProTapSu', cls: 'warden', locale: 'vi' }),
      ]);
      return `${a.character.name}, ${b.character.name}, ${k.character.name}`;
    });

    for (const screen of DESKTOP) {
      const at = `${screen.width}x${screen.height}`;
      await c.step(`Desktop ${at}: every online row is one line, the chat tabs are one row`, async ({ shot }) => {
        await a.page.setViewportSize(screen);
        await sleep(600);
        await openOnline(a);
        await listed(a, [b.character.name, k.character.name]);
        await sleep(400);
        const m = await measure(a);
        const tb = await tabs(a);
        await shot(a, `online-${at}`);
        c.assert(m.inScreen, `the panel ${m.panel.join(',')} leaves the window`);
        c.assert(m.panel[0] > m.chatRight, `the panel ${m.panel.join(',')} covers the chat (to ${m.chatRight})`);
        for (const row of m.rows) {
          c.assert(row.lines === 1, `${row.name}: the row takes ${row.lines} lines`);
          c.assert(row.btnRows === 1, `${row.name}: the buttons take ${row.btnRows} rows`);
          c.assert(!row.infoCut, `${row.name}: the info is cut short at ${at}`);
          c.assert(row.out === 0, `${row.name}: ${row.out} parts outside the panel`);
        }
        c.assert(tb.rows === 1, `the ${tb.count} chat tabs take ${tb.rows} rows`);
        c.assert(tb.used <= tb.tabs + 1, `the chat tabs run ${tb.used - tb.tabs} px past their row`);
        return (
          `panel ${m.panel.join(',')}; ${m.rows.length} rows of one line; ` +
          `${tb.count} chat tabs on 1 row, ${tb.used} of ${tb.tabs} px (input ${tb.input} px)`
        );
      });
    }

    await c.step('Phone 844x390 and 667x375: the online sheet, rows wrapped inside it', async ({ shot }) => {
      ph = await c.newPlayer({ name: 'Phone', cls: 'tamer', locale: 'vi', screen: PHONE, query: '&touch=1' });
      const notes = [];
      for (const screen of PHONES) {
        const at = `${screen.width}x${screen.height}`;
        await ph.page.setViewportSize({ width: screen.width, height: screen.height });
        await sleep(600);
        await openOnline(ph);
        await listed(ph, [a.character.name, b.character.name, k.character.name]);
        await sleep(400);
        const m = await measure(ph);
        await shot(ph, `online-${at}`);
        c.assert(m.inScreen, `${at}: the sheet ${m.panel.join(',')} leaves the screen`);
        for (const row of m.rows) {
          c.assert(row.out === 0, `${at} ${row.name}: ${row.out} parts outside the sheet`);
          c.assert(row.btnRows === 1, `${at} ${row.name}: the buttons take ${row.btnRows} rows`);
        }
        notes.push(`${at}: ${m.rows.map((r) => `${r.lines} line(s)`).join(', ')}`);
      }
      await stores(ph, (s) => {
        s.social.panel.value = '';
      });
      return notes.join('; ');
    });

    await c.step('Phone chat: the Send button sends, empties the field and keeps the focus', async ({ shot }) => {
      await ph.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      await sleep(500);
      await ph.page.locator('[data-testid=chat-toggle]').tap();
      await ph.page.locator('#chat.open').waitFor({ timeout: 5000 });
      await ph.page.locator('#chat .mmo-tabs [data-tab=world]').tap();
      const send = ph.page.locator('[data-testid=chat-send]');
      const input = ph.page.locator('#chat-input');
      const idle = async () => ((await send.getAttribute('class')) ?? '').split(' ').includes('idle');
      c.assert(await idle(), 'Send is not pale with an empty field');
      c.assert(!(await send.isDisabled()), 'Send is disabled: that stops the Return key from submitting');
      c.assert((await input.getAttribute('enterkeyhint')) === 'send', 'the field has no enterkeyhint=send');
      const box = await send.boundingBox();
      c.assert(box && box.height >= 40 && box.width >= 40, `Send is ${box?.width}x${box?.height}`);
      const text = 'Gửi bằng nút, không cần phím Enter';
      await input.tap();
      await input.fill(text);
      c.assert(!(await idle()), 'Send stays pale with text in the field');
      await shot(ph, 'chat-typed');
      await send.tap();
      await untilTrue('the line in the log', () =>
        stores(ph, (s, t) => s.social.chat.value.some((l) => l.text === t), text),
      );
      await untilTrue('the line on the desktop', () =>
        stores(a, (s, t) => s.social.chat.value.some((l) => l.text === t), text),
      );
      const value = await input.inputValue();
      const focused = await ph.page.evaluate(() => globalThis.document.activeElement?.id);
      c.assert(value === '', `the field still holds "${value}"`);
      c.assert(focused === 'chat-input', `the focus went to ${focused}`);
      c.assert(await idle(), 'Send is not pale after sending');
      await shot(ph, 'chat-sent');
      // The Return key sends on the first press, reading the field as it is (no `input` event: the draft signal is stale).
      const enterText = 'Enter gửi ngay lần đầu';
      await input.evaluate((el, v) => {
        el.value = v;
      }, enterText);
      await input.press('Enter');
      await untilTrue('the Enter line in the log', () =>
        stores(ph, (s, t) => s.social.chat.value.some((l) => l.text === t), enterText),
      );
      const sentTwice = await stores(ph, (s, t) => s.social.chat.value.filter((l) => l.text === t).length, enterText);
      c.assert(sentTwice === 1, `Enter sent the line ${sentTwice} times`);
      c.assert((await input.inputValue()) === '', 'the field still holds the line sent by Enter');
      c.assert(
        (await ph.page.evaluate(() => globalThis.document.activeElement?.id)) === 'chat-input',
        'Enter took the focus from the field',
      );
      const fits = [];
      await input.fill('Bàn phím đang mở');
      for (const screen of [...PHONES, ...KEYBOARD]) {
        await ph.page.setViewportSize({ width: screen.width, height: screen.height });
        await sleep(500);
        const g = await ph.page.evaluate(() => {
          const d = globalThis.document;
          const sheet = d.querySelector('#chat.open').getBoundingClientRect();
          const b = d.querySelector('[data-testid=chat-send]').getBoundingClientRect();
          const i = d.querySelector('#chat-input').getBoundingClientRect();
          return {
            inside:
              b.left >= sheet.left &&
              b.right <= sheet.right &&
              b.bottom <= sheet.bottom &&
              b.bottom <= globalThis.innerHeight &&
              i.left >= sheet.left,
            send: [b.width, b.height].map(Math.round),
            input: Math.round(i.width),
          };
        });
        c.assert(g.inside, `${screen.width}x${screen.height}: the field or Send leaves the sheet`);
        fits.push(`${screen.width}x${screen.height}: Send ${g.send.join('x')}, field ${g.input} px`);
        await shot(ph, `chat-send-${screen.width}x${screen.height}`);
      }
      return `sent by the button, the desktop got it; field emptied, focus kept; ${fits.join('; ')}`;
    });
  },
};
