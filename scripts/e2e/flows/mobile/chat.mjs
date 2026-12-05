// Touch chat sheet and chat preview checks for flows/mobile.mjs.
import { chatPreviewBox, hudOverlaps, settled, stores, untilTrue } from '../../lib/page.mjs';
import { sleep } from '../../lib/stack.mjs';
import { PHONE, PORTRAIT, SE, SMALL, TINY, UPRIGHT_SIZES } from './common.mjs';

/** What the open chat sheet looks like: lines left-aligned and unboxed, the log filling the sheet between the title row
 * and the tabs and scrolled to its newest line, and the tabs on one row. */
function chatSheet(p) {
  return p.page.evaluate(() => {
    const d = globalThis.document;
    const rect = (el) => el.getBoundingClientRect();
    const sheet = d.querySelector('#chat.open');
    const head = sheet.querySelector('.chat-head') ?? sheet.querySelector('.chat-toggle');
    const log = sheet.querySelector('#log');
    const tabs = sheet.querySelector('.mmo-tabs');
    const s = rect(sheet);
    const l = rect(log);
    const lp = Number.parseFloat(globalThis.getComputedStyle(log).paddingLeft) || 0;
    const lines = [...log.querySelectorAll('p')].map((el) => {
      const cs = globalThis.getComputedStyle(el);
      return { left: rect(el).left - l.left - lp, align: cs.textAlign, border: Number.parseFloat(cs.borderTopWidth) };
    });
    const tops = [...tabs.children].map((el) => Math.round(rect(el).top));
    return {
      sheet: [s.left, s.top, s.right, s.bottom].map(Math.round),
      inScreen: s.left >= 0 && s.top >= 0 && s.right <= globalThis.innerWidth && s.bottom <= globalThis.innerHeight,
      lines: lines.length,
      offLeft: lines.filter((x) => Math.abs(x.left) > 2 || x.align !== 'left').length,
      boxed: lines.filter((x) => x.border > 0).length,
      gapTop: Math.round(l.top - rect(head).bottom),
      gapBottom: Math.round(rect(tabs).top - l.bottom),
      atEnd: log.scrollHeight - log.scrollTop - log.clientHeight < 2,
      scrolls: log.scrollHeight > log.clientHeight + 1,
      rows: new Set(tops).size,
      tabsFit: tabs.scrollWidth <= tabs.clientWidth + 1,
    };
  });
}

/** The chat sheet on a phone (owner's report, 2026-11-30): a second player comes online and speaks on World, the phone
 * speaks there too through the sheet's own input, then the sheet is measured and shot at 844x390 and 667x290; the
 * second player's desktop chat is shot as it was. Returns the step's detail. */
export async function chatSheetStep(c, a, shot) {
  const b = await c.newPlayer({ name: 'Cam', locale: 'vi' });
  const said = ['Ai đi săn sói không?', 'Mình ở cổng làng, chờ tổ đội nhé'];
  for (const text of said) {
    await stores(
      b,
      (s, t) => {
        s.social.openTab('world');
        s.social.draft.value = t;
        return s.social.say();
      },
      text,
    );
  }
  await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await settled(a);
  await a.page.locator('[data-testid=chat-toggle]').tap();
  await a.page.locator('#chat.open').waitFor({ timeout: 5000 });
  await a.page.locator('#chat .mmo-tabs [data-tab=world]').tap();
  const mine = [
    'Đi chứ! Đợi mình một chút',
    'Một dòng dài hơn để xem chữ xuống dòng thế nào trong khung chat trên điện thoại, canh trái như trên máy tính',
    'ok',
  ];
  for (const text of mine) {
    await a.page.locator('#chat-input').tap();
    await a.page.locator('#chat-input').fill(text);
    await a.page.locator('#chat-input').press('Enter');
    await sleep(300);
  }
  await a.page.locator('#chat-input').blur();
  await untilTrue('the lines in the phone log', () =>
    stores(a, (s, t) => t.every((x) => s.social.chat.value.some((l) => l.text === x)), [said[1], mine[2]]),
  );
  const notices = await stores(a, (s) => s.social.chat.value.filter((l) => l.notice && l.tabs).length);
  const rows = [];
  for (const screen of [PHONE, TINY]) {
    const at = `${screen.width}x${screen.height}`;
    await a.page.setViewportSize({ width: screen.width, height: screen.height });
    await settled(a);
    const m = await chatSheet(a);
    await shot(a, `chat-sheet-${at}`);
    c.assert(m.inScreen, `${at}: the chat sheet ${m.sheet.join(',')} leaves the screen`);
    c.assert(m.offLeft === 0, `${at}: ${m.offLeft} of ${m.lines} lines are not left-aligned`);
    c.assert(m.boxed === 0, `${at}: ${m.boxed} lines are boxed`);
    c.assert(
      m.gapTop <= 10 && m.gapBottom <= 10,
      `${at}: the log leaves ${m.gapTop} px over and ${m.gapBottom} px under it`,
    );
    c.assert(m.atEnd, `${at}: the log is not at its newest line`);
    c.assert(m.rows === 1, `${at}: the tabs take ${m.rows} rows`);
    rows.push(
      `${at}: sheet ${m.sheet.join(',')}, ${m.lines} lines left-aligned${m.scrolls ? ', scrolling' : ''}, ` +
        `tabs on 1 row${m.tabsFit ? '' : ' (scrolls sideways)'}`,
    );
  }
  await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await a.page.locator('[data-testid=chat-toggle]').tap();
  await stores(b, (s) => s.social.openTab('world'));
  await sleep(500);
  await shot(b, 'chat-desktop');
  await b.close();
  return `${notices} login line(s) and ${said.length + mine.length} player lines; ${rows.join('; ')}`;
}

/** The phone's chat preview (owner's request, 2026-11-30, "chơi không biết mọi người đang chat gì"): with the sheet
 * closed a translucent plate over the game always shows the last 3 player lines of 'Tất cả' (or a dim hint when nobody
 * spoke), tagged and coloured by channel, at most two rows each, clear of the controls and plates, over bright stone at noon and
 * in a dark night, at 844x390 and 667x290 and held upright at 390x844 and 375x667; it is still there 11 s
 * after a line; its chevron folds it to one line (kept on the device); a tap opens the sheet on 'Tất cả' (from another
 * tab) and the plate is gone while it is open; closed again, it shows the lines again and counts the ones it cannot. */
export async function chatPreviewStep(c, a, shot) {
  const b = await c.newPlayer({ name: 'Dao', locale: 'vi' });
  const me = a.character.name;
  const count = () => a.page.locator('[data-testid=chat-preview]').count();
  const clearLog = () =>
    stores(a, (s) => {
      s.social.chat.value = [];
    });
  let n = 0;
  /** B speaks on World and whispers to A, A says a line: three channels, in that order. */
  const speak = async () => {
    n += 1;
    const lines = [`Có ai đi Đầm Sương không? (${n})`, `Mình gửi riêng nè (${n})`, `Mình ở bảng tin đây (${n})`];
    await stores(
      b,
      async (s, [t, name]) => {
        s.social.openTab('world');
        s.social.draft.value = t[0];
        await s.social.say();
        if (await s.social.whisper(name)) {
          s.social.draft.value = t[1];
          await s.social.say();
        }
      },
      [lines, me],
    );
    await untilTrue('the whisper on the plate', () =>
      a.page.evaluate(
        (t) => globalThis.document.querySelector('[data-testid=chat-preview]')?.textContent.includes(t) ?? false,
        lines[1],
      ),
    );
    await stores(
      a,
      (s, t) => {
        s.social.openTab('say');
        s.social.draft.value = t;
        return s.social.say();
      },
      lines[2],
    );
    await untilTrue('the lines on the plate', () =>
      a.page.evaluate(
        (t) => t.every((x) => globalThis.document.querySelector('[data-testid=chat-preview]')?.textContent.includes(x)),
        lines,
      ),
    );
    return lines;
  };
  /** The preview at `at`: on screen, bare text that takes taps, over nothing, and (`want`) its lines or its hint. */
  const look = async (at, want) => {
    const m = await chatPreviewBox(a);
    c.assert(m, `${at}: no chat preview with the sheet closed`);
    c.assert(m.taps && !m.plate, `${at}: the preview takes no taps or paints a plate`);
    const hits = m.over.filter((o) => !o.startsWith('banner'));
    c.assert(hits.length === 0, `${at}: the preview ${m.box.join(',')} covers ${hits.join(', ')}`);
    c.assert(m.over.length === 0, `${at}: a shown line lies under ${m.over.join(', ')}`);
    const hud = (await hudOverlaps(a)).filter((h) => h.includes('chat-preview'));
    c.assert(hud.length === 0, `${at}: ${hud.join('; ')}`);
    if (want === 'empty') {
      c.assert(m.hint && m.lines.length === 0, `${at}: no hint on an empty plate: ${JSON.stringify(m)}`);
    } else {
      const shownLines = m.lines.filter((l) => !l.cut);
      // The talk prompt over the chat button lifts the plate; below 330 px tall it keeps its top edge, so one line
      // (the newest) is left. Everywhere else the 3 lines fit.
      const short = await a.page.evaluate(
        () => globalThis.innerHeight <= 330 && !!globalThis.document.querySelector('#prompt'),
      );
      const need = short ? 1 : 3;
      c.assert(m.lines.length === 3, `${at}: ${m.lines.length} lines on the plate`);
      c.assert(
        shownLines.length >= need && !m.lines[2].cut,
        `${at}: only ${shownLines.length} lines fit: ${JSON.stringify(m.lines)}`,
      );
      c.assert(
        m.lines.every((l) => l.cut || l.rows <= 2),
        `${at}: a line on more than two rows: ${JSON.stringify(m.lines)}`,
      );
      const order = m.lines.map((l) => l.cls).join('/');
      c.assert(order === 'zone/whisper/say', `${at}: the lines are ${order}, not World, whisper, say (newest last)`);
      c.assert(
        want.every((t, i) => m.lines[i].text.includes(t)),
        `${at}: the plate shows ${JSON.stringify(m.lines.map((l) => l.text))}`,
      );
    }
    return m;
  };
  const landscape = async (label, want) => {
    const out = [];
    for (const screen of [PHONE, TINY, SE, SMALL]) {
      const at = `${screen.width}x${screen.height}`;
      await a.page.setViewportSize({ width: screen.width, height: screen.height });
      await settled(a);
      const m = await look(`${label} ${at}`, want);
      await shot(a, `chat-preview-${label}-${at}`);
      out.push(`${label} ${at}: [${m.box.join(',')}]`);
    }
    return out;
  };
  const rows = [];
  // Nobody has spoken: the dim hint.
  await clearLog();
  rows.push(...(await landscape('empty', 'empty')));
  for (const [label, hour, dark] of [
    ['bright', 12, false],
    ['dark', 0, true],
  ]) {
    await a.dbg(
      (d, [h, on]) => {
        d.pinHour(h);
        return d.darkNights(on);
      },
      [hour, dark],
    );
    await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
    await settled(a);
    const said = await speak();
    rows.push(...(await landscape(label, said)));
  }
  await a.dbg((d) => {
    d.pinHour(12);
    return d.darkNights(false);
  });
  // The owner's point: the lines stay. 11 s after the last one the plate still shows all three.
  await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  const kept = await speak();
  await sleep(11_000);
  await look('11 s later', kept);
  await shot(a, 'chat-preview-11s-844x390');
  rows.push('all 3 lines still there 11 s after the last');
  // The fold: one line, kept on this device; unfolded again, three.
  await a.page.locator('[data-testid=chat-preview-fold]').tap();
  await sleep(300);
  const one = await chatPreviewBox(a);
  c.assert(one.folded && one.lines.length === 1, `folded: ${JSON.stringify(one.lines)}`);
  c.assert(one.lines[0].text.includes(kept[2]), `folded, the plate shows ${one.lines[0].text}, not the newest`);
  c.assert(
    (await a.page.evaluate(() => globalThis.localStorage.getItem('mmo.chat.fold'))) === '1',
    'the fold is not kept',
  );
  for (const screen of [PHONE, TINY]) {
    await a.page.setViewportSize({ width: screen.width, height: screen.height });
    await settled(a);
    await shot(a, `chat-preview-folded-${screen.width}x${screen.height}`);
  }
  await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await a.page.locator('[data-testid=chat-preview-fold]').tap();
  await sleep(300);
  c.assert((await chatPreviewBox(a)).lines.length === 3, 'unfolded: not three lines');
  rows.push('folds to the newest line and back, kept on the device');

  // Held upright (the upright HUD): the plate hangs from the top of the banner column, which starts under it.
  await a.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
  await settled(a);
  const ok = a.page.locator('[data-act=hint-ok]');
  if (await ok.count()) await ok.first().tap();
  await sleep(1200);
  await clearLog();
  for (const screen of UPRIGHT_SIZES.slice(0, 2)) {
    const at = `${screen.width}x${screen.height}`;
    await a.page.setViewportSize({ width: screen.width, height: screen.height });
    await settled(a);
    const m = await look(`upright empty ${at}`, 'empty');
    await shot(a, `chat-preview-empty-upright-${at}`);
    rows.push(`upright empty ${at}: [${m.box.join(',')}]`);
  }
  await a.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
  await settled(a);
  const up = await speak();
  for (const screen of UPRIGHT_SIZES.slice(0, 2)) {
    const at = `${screen.width}x${screen.height}`;
    await a.page.setViewportSize({ width: screen.width, height: screen.height });
    await settled(a);
    const m = await look(`upright ${at}`, up);
    await shot(a, `chat-preview-upright-${at}`);
    rows.push(`upright ${at}: [${m.box.join(',')}]`);
  }

  // A tap on the plate opens the sheet on 'Tất cả', even when another tab was picked; the plate is gone meanwhile.
  await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await settled(a);
  await stores(a, (s) => s.social.openTab('say'));
  await a.page.locator('[data-testid=chat-preview-open]').tap();
  await a.page.locator('#chat.open').waitFor({ timeout: 5000 });
  await sleep(400);
  const tab = await stores(a, (s) => s.social.tab.value);
  c.assert(tab === 'all', `the tap opened the sheet on ${tab}`);
  c.assert((await count()) === 0, 'the preview shows with the sheet open');
  const all = await a.page.evaluate(() =>
    [...globalThis.document.querySelectorAll('#chat.open #log p')].map((p) => [
      p.className,
      p.querySelector('.chat-tag')?.textContent ?? '',
    ]),
  );
  const kinds = new Set(all.map(([cls]) => cls));
  c.assert(kinds.has('zone') && kinds.has('whisper') && kinds.has('say'), `the All tab has ${[...kinds].join(',')}`);
  c.assert(
    all.every(([, tag]) => tag.startsWith('[')),
    `lines without a channel tag in All: ${JSON.stringify(all)}`,
  );
  for (const screen of [PHONE, TINY]) {
    await a.page.setViewportSize({ width: screen.width, height: screen.height });
    await settled(a);
    await shot(a, `chat-all-sheet-${screen.width}x${screen.height}`);
  }
  // Closed again: the plate is back with the same lines; two more rounds (6 lines) show "+3" for the ones it cannot.
  await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await a.page.locator('[data-testid=chat-toggle]').tap();
  await sleep(500);
  const back = await chatPreviewBox(a);
  c.assert(back && back.lines.length === 3 && back.more === '', `after the sheet: ${JSON.stringify(back)}`);
  await speak();
  await speak();
  await sleep(300);
  const more = await chatPreviewBox(a);
  c.assert(more.more === '+3', `"+N" after 6 new lines: '${more.more}'`);
  await shot(a, 'chat-preview-more-844x390');
  await a.dbg((d) => {
    d.pinHour(-1);
    return d.darkNights(false);
  });
  await b.close();
  return (
    `${rows.join('; ')}; a tap opens 'Tất cả' (from Gần; All has ${[...kinds].join(', ')}), ` +
    `hidden with the sheet open, back after it with "+3" after 6 new lines`
  );
}
