// Tamer pet strip checks on phone (landscape and upright) and desktop for flows/mobile.mjs.
import { chatPreviewBox, hudOverlaps, partyFit, settled, stores, untilTrue } from '../../lib/page.mjs';
import { sleep } from '../../lib/stack.mjs';
import { PHONE, PORTRAIT, SE, SMALL, TINY } from './common.mjs';

/** The tamer's pet strip on `p`: its box, the order buttons' boxes (cut: past the strip's edges), the order in force,
 *  and what it overlaps among the stick's base, the skills, Attack, the chat button and the party frame. */
function petFit(p) {
  return p.page.evaluate(() => {
    const d = globalThis.document;
    const el = d.querySelector('#pets');
    if (!el) return null;
    const r = el.getBoundingClientRect();
    const shown = (e) => {
      const b = e.getBoundingClientRect();
      return b.width > 0 && b.height > 0 && globalThis.getComputedStyle(e).display !== 'none';
    };
    const meet = (b) => r.left < b.right && b.left < r.right && r.top < b.bottom && b.top < r.bottom;
    const name = (e) => e.id || e.dataset.testid || e.className.split(' ')[0];
    const over = [
      ...d.querySelectorAll('#stick .base, #hotbar .slot, [data-testid=touch-attack], #chat .chat-toggle, #party'),
    ]
      .filter((e) => shown(e) && meet(e.getBoundingClientRect()))
      .map(name);
    const orders = [...el.querySelectorAll('[data-order]')].map((b) => {
      const q = b.getBoundingClientRect();
      return {
        order: b.dataset.order,
        on: b.classList.contains('on'),
        w: Math.round(q.width),
        h: Math.round(q.height),
        cut: q.left < r.left - 0.5 || q.right > r.right + 0.5 || q.top < r.top - 0.5 || q.bottom > r.bottom + 0.5,
        label: b.textContent.trim(),
        title: b.title,
      };
    });
    const party = d.querySelector('#party');
    const pr = party && shown(party) ? party.getBoundingClientRect() : null;
    return {
      shown: shown(el),
      rect: [r.left, r.top, r.right, r.bottom].map(Math.round),
      h: Math.round(r.height),
      w: Math.round(r.width),
      names: [...el.querySelectorAll('.mmo-pet:not(.empty) .who > :first-child')].map((e) => e.textContent),
      orders,
      over,
      underParty: pr ? Math.round(r.top - pr.bottom) : null,
    };
  });
}

/**
 * The pet strip (client.md §9.5 "Pet strip"): a tamer on a phone with its companion out (the starting summon cast if
 * none is), checked at 844x390 and upright at 390x844 and 375x667 (held upright), the orders
 * tapped, then in a party of three (the pill folded over the strip), and a tamer at 1280x720 with the mouse frame.
 */
export async function petStep(c, shot) {
  const rows = [];
  const t = await c.newPlayer({
    name: 'Tali',
    cls: 'tamer',
    locale: 'vi',
    screen: PHONE,
    query: '&touch=1',
  });
  const out = async () =>
    t.page.evaluate(() => !!globalThis.document.querySelector('#pets .mmo-pet:not(.empty):not(.away)'));
  await t.page.locator('#pets').waitFor({ timeout: 20_000 });
  // The tamer's first summon, if no companion walks with it yet: each skill slot in turn until one comes.
  for (let i = 1; i <= 5 && !(await out()); i++) {
    await t.cast(i);
    await sleep(1500);
  }
  await untilTrue('a companion out', out, { timeoutMs: 15_000 });
  await sleep(800);
  const at = (s) => `${s.width}x${s.height}`;
  const check = async (label, party) => {
    const f = await petFit(t);
    c.assert(f && f.shown, `${label}: no pet strip`);
    c.assert(f.h <= 80, `${label}: the pet strip is ${f.h} px tall`);
    c.assert(f.orders.length === 4 && f.orders.every((o) => !o.cut), `${label}: orders ${JSON.stringify(f.orders)}`);
    c.assert(
      f.orders.every((o) => o.label && o.title),
      `${label}: an order without its word or hint`,
    );
    c.assert(f.over.length === 0, `${label}: the pet strip lies over ${f.over.join(', ')}`);
    if (party)
      c.assert(f.underParty !== null && f.underParty >= 0, `${label}: not under the party pill (${f.underParty})`);
    const hits = (await hudOverlaps(t)).filter((h) => h.includes('pets'));
    c.assert(hits.length === 0, `${label}: ${hits.join('; ')}`);
    return `${label} ${f.w}x${f.h} at [${f.rect.join(',')}]`;
  };
  // Upright, the chat plate hangs under the left column (client.md §9.5 "Chat preview"): at least 240 px wide, below
  // the pet strip and the party frame, clear of them, the controls and the banners.
  const plate = async (label) => {
    const f = await chatPreviewBox(t);
    c.assert(f, `${label}: no chat preview`);
    const w = f.box[2] - f.box[0];
    c.assert(w >= 240, `${label}: the chat plate is ${w} px wide [${f.box.join(',')}]`);
    c.assert(f.over.length === 0, `${label}: the chat plate [${f.box.join(',')}] covers ${f.over.join(', ')}`);
    const col = await t.page.evaluate(() =>
      Math.round(
        Math.max(
          0,
          ...[...globalThis.document.querySelectorAll('#pets, #party')]
            .map((e) => e.getBoundingClientRect())
            .filter((r) => r.width > 0)
            .map((r) => r.bottom),
        ),
      ),
    );
    c.assert(f.box[1] >= col, `${label}: the chat plate starts at ${f.box[1]}, above the left column's end ${col}`);
    const hud = (await hudOverlaps(t)).filter((h) => h.includes('chat-preview'));
    c.assert(hud.length === 0, `${label}: ${hud.join('; ')}`);
    return `plate ${w}x${f.box[3] - f.box[1]} at [${f.box.join(',')}] under ${col}`;
  };
  // A long line of its own on the plate, so a cut line would show in the shots.
  await stores(t, async (s) => {
    s.social.openTab('world');
    s.social.draft.value = 'Có ai đi Đầm Sương với mình không? Chó của mình cắn đau lắm';
    await s.social.say();
    s.social.openTab('all');
  });
  // An order by a tap: the one tapped is in force (filled), the others not. Gọi về (heel) runs back, then guards.
  const order = async (label, which) => {
    const then = which === 'heel' ? ['heel', 'guard'] : [which];
    await t.page.locator(`#pets [data-order=${which}]`).tap();
    await untilTrue(
      `${label}: ${which} in force`,
      async () => {
        const on = (await petFit(t)).orders.filter((o) => o.on).map((o) => o.order);
        return on.length === 1 && then.includes(on[0]);
      },
      { timeoutMs: 5000, everyMs: 100 },
    );
  };

  await t.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await sleep(800);
  rows.push(await check(at(PHONE)));
  await shot(t, `pet-${at(PHONE)}`);
  await order(at(PHONE), 'guard');
  await shot(t, `pet-${at(PHONE)}-guard`);
  await order(at(PHONE), 'attack');
  rows.push(`${(await petFit(t)).names.join(', ')}: Phòng thủ then Tấn công by taps`);

  // The smaller phones held sideways, and the chat preview beside the strip, clear of the strip and the tonics.
  const sideways = async (label, party) => {
    for (const s of [SE, SMALL, TINY]) {
      await t.page.setViewportSize({ width: s.width, height: s.height });
      await sleep(1000);
      rows.push(await check(`${at(s)}${label}`, party));
      const chat = await chatPreviewBox(t);
      const over = chat?.over.filter((o) => !o.startsWith('banner')) ?? [];
      c.assert(chat && over.length === 0, `${at(s)}${label}: the chat preview covers ${over.join(', ')}`);
      await shot(t, `pet-${at(s)}${party ? '-party3' : ''}`);
    }
    await t.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
    await sleep(800);
  };
  await sideways('');

  const upright = [PORTRAIT, { width: 375, height: 667, touch: true }];
  await t.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
  await settled(t);
  for (const s of upright) {
    await t.page.setViewportSize({ width: s.width, height: s.height });
    await sleep(1500);
    rows.push(`${await check(`${at(s)} upright`)}, ${await plate(`${at(s)} upright`)}`);
    await shot(t, `pet-upright-${at(s)}`);
  }
  await order('upright', 'heel');
  await order('upright', 'attack');
  rows.push('upright: Gọi về (then Phòng thủ) and Tấn công by taps');

  // A party of three: Tali invites a tamer on a PC (the mouse frame at 1280x720) and a warden.
  const pc = await c.newPlayer({ name: 'Taro', cls: 'tamer', locale: 'vi' });
  const pcPets = async () =>
    pc.page.evaluate(() => !!globalThis.document.querySelector('#pets .mmo-pet:not(.empty):not(.away)'));
  await pc.page.locator('#pets').waitFor({ timeout: 20_000 });
  for (let i = 1; i <= 5 && !(await pcPets()); i++) {
    await pc.cast(i);
    await sleep(1500);
  }
  await untilTrue('a companion out on the PC', pcPets, { timeoutMs: 15_000 });
  await sleep(800);
  const desk = await pc.page.evaluate(() => {
    const d = globalThis.document;
    const r = d.querySelector('#pets').getBoundingClientRect();
    const icons = [...d.querySelectorAll('#pets .ico')].filter((e) => e.getBoundingClientRect().width > 0).length;
    const words = [...d.querySelectorAll('#pets [data-order]')].map((b) => b.textContent.trim());
    return { w: Math.round(r.width), h: Math.round(r.height), icons, words, touch: d.body.classList.contains('touch') };
  });
  c.assert(!desk.touch && desk.icons === 0 && desk.words.every(Boolean), `1280x720: ${JSON.stringify(desk)}`);
  await shot(pc, 'pet-desktop-1280x720');
  rows.push(`1280x720 mouse frame ${desk.w}x${desk.h}, words ${desk.words.join(' / ')}, no icons`);

  const dee = await c.newPlayer({ name: 'Tdee', locale: 'vi' });
  for (const p of [pc, dee]) {
    c.assert(await stores(t, (s, n) => s.social.inviteToParty(n), p.character.name), `invite ${p.character.name}`);
  }
  for (const p of [pc, dee]) {
    const invite = await untilTrue(
      `the invite to reach ${p.character.name}`,
      async () => {
        await stores(p, (s) => s.social.refresh());
        return stores(p, (s) => s.social.overview.value?.invites?.find((i) => i.kind === 'party') ?? null);
      },
      { timeoutMs: 30_000, everyMs: 1_500 },
    );
    c.assert(await stores(p, (s, i) => s.social.accept(i), invite), `${p.character.name} could not accept`);
  }
  await untilTrue(
    'a party of three on the phone',
    async () => {
      await stores(t, (s) => s.social.refresh());
      return t.page.evaluate(() => {
        const d = globalThis.document;
        return d.querySelector('#party.folded')?.dataset.size === '3';
      });
    },
    { timeoutMs: 20_000, everyMs: 1_000 },
  );
  await sleep(1200);
  for (const s of upright) {
    await t.page.setViewportSize({ width: s.width, height: s.height });
    await sleep(1500);
    rows.push(
      `${await check(`${at(s)} upright, party of three`, true)}, ${await plate(`${at(s)} upright, party of three`)}`,
    );
    await shot(t, `pet-upright-${at(s)}-party3`);
  }
  // The party frame open upright: the plate under it, the frame's rows above the plate.
  await t.page.locator('[data-testid=party-head]').tap();
  await t.page.locator('#party.open').waitFor({ timeout: 3000 });
  for (const s of [...upright].reverse()) {
    await t.page.setViewportSize({ width: s.width, height: s.height });
    await sleep(1200);
    const fit = await partyFit(t);
    c.assert(fit && fit.overStick === false, `${at(s)} upright, party open: ${JSON.stringify(fit)}`);
    rows.push(
      `${at(s)} upright, party of three open [${fit.rect.join(',')}] head ${fit.head} rows ${fit.rows.join('/')}: ${await plate(`${at(s)} upright, party open`)}`,
    );
    await shot(t, `pet-upright-${at(s)}-party3-open`);
  }
  await t.page.locator('[data-testid=party-head]').tap();
  await t.page.locator('#party.folded').waitFor({ timeout: 3000 });
  await t.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await sleep(1500);
  rows.push(await check(`${at(PHONE)} party of three`, true));
  await shot(t, `pet-${at(PHONE)}-party3`);
  await order(`${at(PHONE)} party of three`, 'guard');
  await order(`${at(PHONE)} party of three`, 'attack');
  await sideways(' party of three', true);
  // Unfolded, the party frame takes the column and the strip steps aside.
  await t.page.locator('[data-testid=party-head]').tap();
  await t.page.locator('#party.open').waitFor({ timeout: 3000 });
  await sleep(400);
  c.assert(!(await petFit(t)).shown, 'the pet strip shows under the open party frame');
  await t.page.locator('[data-testid=party-head]').tap();
  await t.page.locator('#party.folded').waitFor({ timeout: 3000 });
  rows.push('party unfolded: the strip steps aside');
  for (const p of [t, pc, dee]) await p.close();
  return rows.join('; ');
}
