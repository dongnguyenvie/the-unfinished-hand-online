// Touch: Attack always attacks, and Talk/Use is a button of its own (client.md §9.5), in Vietnamese and English.
// A warden stands beside Bram with a monster near: Attack hurts the monster and opens no dialogue however often it is
// tapped, the Talk/Use button opens Bram's talk, it is dimmed (and live) in the fight, it never sits on another control,
// and a finger held on the stick does not stop either button. Shots go with the run (`--out`).
import { sleep } from '../lib/stack.mjs';
import { settled, untilTrue } from '../lib/page.mjs';
import { spawn } from '../lib/audio.mjs';

/** Held upright (the layout a phone opens in): an iPhone 14, an iPhone SE and an iPhone 15 Pro Max. */
const UPRIGHT = [
  { width: 390, height: 844, touch: true },
  { width: 375, height: 667, touch: true },
  { width: 430, height: 932, touch: true },
];

const SIZES = [
  { width: 667, height: 375, touch: true },
  { width: 667, height: 290, touch: true },
  { width: 844, height: 390, touch: true },
  { width: 932, height: 430, touch: true },
];

const npcOf = async (p, key) => (await p.probe()).npcs.find((n) => n.key === key);
const talkOpen = (p) => p.page.locator('[data-testid=panel-dialogue]').count();
const targetHp = async (p) => (await p.snap()).hud.target?.hp ?? null;
const useBtn = (p) => p.page.locator('[data-testid=touch-use]');
const centre = async (p, sel) => {
  const b = await p.page.locator(sel).boundingBox();
  return [Math.round(b.x + b.width / 2), Math.round(b.y + b.height / 2)];
};

/** The Talk/Use button's size, whether it is on screen and what touches it, read in the page. */
function measure(p) {
  return p.page.evaluate(() => {
    const d = globalThis.document;
    const btn = d.querySelector('[data-testid=touch-use]');
    if (!btn) return null;
    const r = btn.getBoundingClientRect();
    const meet = (a, b) => b.width > 0 && a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top;
    const others = [
      ...d.querySelectorAll(
        '#hotbar .slot:not([data-testid=touch-use]), #menu, #status, #tracker, #stick .base, #compass, #minimap, ' +
          '#target, #party, #pets, [data-testid=chat-toggle], #chat .chat-toggle, #prompt, .hud-center > *',
      ),
    ]
      .filter((el) => {
        const cs = globalThis.getComputedStyle(el);
        const box = el.getBoundingClientRect();
        // The place name may give way (hidden, its box kept) under the button: the minimap above it is what counts.
        const place = el.id === 'compass' ? el.querySelector('#place') : null;
        const hidden = place && globalThis.getComputedStyle(place).visibility === 'hidden';
        const shown = hidden
          ? { left: box.left, right: box.right, top: box.top, bottom: place.getBoundingClientRect().top }
          : box;
        return cs.display !== 'none' && cs.visibility !== 'hidden' && meet(r, shown);
      })
      .map((el) => el.id || el.dataset.testid || el.className.toString().slice(0, 30));
    const hit = d.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
    const attack = d.querySelector('[data-testid=touch-attack]').getBoundingClientRect();
    return {
      w: Math.round(r.width),
      h: Math.round(r.height),
      inside: r.left >= 0 && r.top >= 0 && r.right <= globalThis.innerWidth && r.bottom <= globalThis.innerHeight,
      others,
      top: hit === btn || btn.contains(hit),
      gap: Math.round(
        Math.hypot(
          r.left + r.width / 2 - (attack.left + attack.width / 2),
          r.top + r.height / 2 - (attack.top + attack.height / 2),
        ),
      ),
      fight: btn.classList.contains('fight'),
      label: btn.getAttribute('aria-label'),
      opacity: Number(globalThis.getComputedStyle(btn).opacity),
      select: globalThis.getComputedStyle(btn).userSelect,
      callout: globalThis.getComputedStyle(btn).getPropertyValue('-webkit-touch-callout'),
      touchAction: globalThis.getComputedStyle(btn).touchAction,
    };
  });
}

/** Hotbar buttons under 44 px, and the pairs of circles that touch or sit under 3 px apart (a thumb hits both). */
function crowd(p) {
  return p.page.evaluate(() => {
    const els = [...globalThis.document.querySelectorAll('#hotbar .slot')].filter(
      (el) => globalThis.getComputedStyle(el).display !== 'none',
    );
    const name = (el) => el.dataset.testid || [...el.classList].find((k) => /^(s\d|next|evade|act)$/.test(k)) || '?';
    const boxes = els.map((el) => ({ n: name(el), r: el.getBoundingClientRect() }));
    const small = boxes.filter((b) => b.r.width < 43.5).map((b) => `${b.n} ${Math.round(b.r.width)}px`);
    const close = [];
    for (let i = 0; i < boxes.length; i++) {
      for (let j = i + 1; j < boxes.length; j++) {
        const a = boxes[i].r;
        const b = boxes[j].r;
        const gap =
          Math.hypot(a.left + a.width / 2 - (b.left + b.width / 2), a.top + a.height / 2 - (b.top + b.height / 2)) -
          a.width / 2 -
          b.width / 2;
        if (gap < 3) close.push(`${boxes[i].n}~${boxes[j].n} ${Math.round(gap)}px`);
      }
    }
    return { small, close };
  });
}

/** A finger held on the stick while `fn` runs, as CDP touches (the stick finger is id 0, the button's id 1). */
async function withStick(p, fn) {
  const cdp = await p.page.context().newCDPSession(p.page);
  const touch = (type, points) =>
    cdp.send('Input.dispatchTouchEvent', { type, touchPoints: points.map(([x, y, id]) => ({ x, y, id })) });
  const box = await p.page.locator('[data-testid=touch-stick]').boundingBox();
  const s = [Math.round(box.x + box.width * 0.25), Math.round(box.y + box.height * 0.7), 0];
  await touch('touchStart', [s]);
  for (let i = 1; i <= 4; i++) {
    await touch('touchMove', [[s[0] + i, s[1] - i, 0]]);
    await sleep(30);
  }
  const held = [s[0] + 4, s[1] - 4, 0];
  try {
    await fn({
      tap: async (at) => {
        await touch('touchStart', [held, [at[0], at[1], 1]]);
        await sleep(60);
        await touch('touchEnd', [[at[0], at[1], 1]]);
        await sleep(120);
      },
    });
  } finally {
    await touch('touchEnd', [held]);
    await cdp.detach();
  }
}

async function closeTalk(p) {
  if (await talkOpen(p)) {
    await p.page.keyboard.press('Escape');
    await sleep(500);
  }
  if (await talkOpen(p)) {
    await p.page.locator('[data-testid=panel-dialogue] [data-act=close]').click();
    await sleep(500);
  }
}

/** The button is a thumb-sized, un-overlapped, selectable-free target at this viewport. */
async function layout(c, p, label) {
  const m = await measure(p);
  c.assert(m, `${label}: no Talk/Use button`);
  c.assert(m.w >= 44 && m.h >= 44, `${label}: the button is ${m.w}x${m.h}`);
  c.assert(m.inside, `${label}: the button leaves the screen`);
  c.assert(m.others.length === 0, `${label}: the button overlaps ${m.others.join(', ')}`);
  c.assert(m.top, `${label}: something lies over the button`);
  c.assert(m.select === 'none', `${label}: user-select is ${m.select}`);
  return m;
}

export default {
  title:
    'Touch: Attack always attacks; the Talk/Use button appears beside it near a person or a thing, dims in a fight.',
  web: 'build',
  async run(c) {
    let a;
    let b;
    let hp0 = 1;
    await c.step(
      'Beside Bram with a monster near: the Talk/Use button is up, Attack is still Attack',
      async ({ shot }) => {
        a = await c.newPlayer({ name: 'Aria', locale: 'vi', screen: SIZES[0], query: '&touch=1' });
        const bram = await untilTrue('Bram in view', () => npcOf(a, 'bram'));
        await c.debug.op(a.id, 'teleport', { x: Math.round(bram.x), z: Math.round(bram.z + 2) });
        await sleep(1500);
        await c.debug.op(a.id, 'god', { on: true });
        await untilTrue('the talk prompt', async () => ((await useBtn(a).count()) > 0 ? true : null));
        const m = await layout(c, a, 'vi 667x375');
        c.assert(m.opacity === 1 && !m.fight, 'dimmed with no fight');
        const attackLabel = await a.page.locator('[data-testid=touch-attack]').getAttribute('aria-label');
        c.assert(attackLabel === 'Đánh con quái gần nhất', `Attack's label is "${attackLabel}"`);
        await shot(a, 'beside-667x375-quiet');
        // The same quiet moment at the other two sizes the icon is judged at: the speech bubble beside the sword.
        for (const s of [SIZES[2], UPRIGHT[0]]) {
          await a.page.setViewportSize({ width: s.width, height: s.height });
          await sleep(1200);
          const q = await layout(c, a, `vi ${s.width}x${s.height} quiet`);
          c.assert(q.opacity === 1 && !q.fight, `${s.width}x${s.height}: dimmed with no fight`);
          await shot(a, `beside-${s.width}x${s.height}-quiet`);
        }
        await a.page.setViewportSize({ width: SIZES[0].width, height: SIZES[0].height });
        await sleep(1200);
        return `Talk/Use ${m.w}x${m.h}, label "${m.label}", ${m.gap}px from Attack's centre`;
      },
    );

    await c.step(
      'Attack, tapped again and again beside Bram, hurts the monster and opens no dialogue',
      async ({ shot }) => {
        await spawn(c, a, { monster: 'sproutling', level: 20 });
        await sleep(600);
        const lines = [];
        for (let i = 0; i < 8; i++) {
          await a.page.locator('[data-testid=touch-attack]').tap();
          await sleep(250);
          c.assert(!(await talkOpen(a)), `a dialogue opened on Attack tap ${i + 1}`);
          lines.push(i);
        }
        const t = await untilTrue('a target', async () => {
          const at = await a.probe();
          return at.target >= 0 ? at : null;
        });
        const picked = t.mobs.find((m) => m.slot === t.target);
        c.assert(picked?.kind === 'monster', `Attack picked ${picked?.kind} ${picked?.name}`);
        hp0 = (await targetHp(a)) ?? 1;
        const hp1 = await untilTrue(
          'the monster hurt',
          async () => {
            const hp = await targetHp(a);
            return hp !== null && hp < hp0 ? hp : null;
          },
          { timeoutMs: 15_000, everyMs: 100 },
        );
        c.assert(!(await talkOpen(a)), 'a dialogue is open after the fight began');
        await shot(a, 'beside-667x375-fight');
        return `${lines.length} taps, target ${picked.name}, hp ${hp0} → ${hp1.toFixed(3)}, no dialogue`;
      },
    );

    await c.step(
      'In the fight the Talk/Use button is dimmed but works; Attack never touches the open dialogue',
      async ({ shot }) => {
        // The fight before may have led the hero off or killed its monster: stand beside Bram with a fresh one.
        const bram = await npcOf(a, 'bram');
        await c.debug.op(a.id, 'teleport', { x: Math.round(bram.x), z: Math.round(bram.z + 2) });
        await untilTrue('the button', async () => ((await useBtn(a).count()) > 0 ? true : null), { timeoutMs: 8000 });
        await spawn(c, a, { monster: 'sproutling', level: 20 });
        await sleep(600);
        await a.page.locator('[data-testid=touch-attack]').tap();
        await untilTrue('the dimmed button', async () => ((await measure(a))?.fight ? true : null), {
          timeoutMs: 8000,
        });
        const m = await measure(a);
        c.assert(m.opacity < 1, `the dimmed button has opacity ${m.opacity}`);
        await shot(a, 'dimmed-667x375');
        // The Attack tap above sent the hero after the monster, and a dialogue closes when the hero walks out of its
        // range (quests.ts): stand beside Bram again, with the fight still on, until the dialogue holds.
        for (let tries = 0; tries < 4; tries++) {
          await c.debug.op(a.id, 'teleport', { x: Math.round(bram.x), z: Math.round(bram.z + 2) });
          await sleep(300);
          await useBtn(a).tap();
          await untilTrue('the dialogue', async () => ((await talkOpen(a)) > 0 ? true : null), { timeoutMs: 5000 });
          await sleep(500);
          if ((await talkOpen(a)) > 0) break;
        }
        // Attack's handler fires under the open dialogue (a click on the button itself): the dialogue stays.
        for (let i = 0; i < 4; i++) {
          await a.page.evaluate(() => globalThis.document.querySelector('[data-testid=touch-attack]').click());
          await sleep(200);
        }
        const nowP = await a.probe();
        const bramNow = await npcOf(a, 'bram');
        c.assert(
          await talkOpen(a),
          `Attack closed the open dialogue (hero ${nowP.x.toFixed(1)},${nowP.z.toFixed(1)}, Bram ${bramNow?.x.toFixed(1)},${bramNow?.z.toFixed(1)})`,
        );
        await shot(a, 'dialogue-after-attack');
        await closeTalk(a);
        return `opacity ${m.opacity}, dialogue opened by the button and kept through 4 Attack presses`;
      },
    );

    await c.step('A finger held on the stick does not stop Attack or the Talk/Use button', async () => {
      // The fight may have led the hero off: stand beside Bram again, where the prompt (and the button) is.
      const bram = await npcOf(a, 'bram');
      await c.debug.op(a.id, 'teleport', { x: Math.round(bram.x), z: Math.round(bram.z + 2) });
      await untilTrue('the button', async () => ((await useBtn(a).count()) > 0 ? true : null), { timeoutMs: 8000 });
      const before = await a.probe();
      await withStick(a, async ({ tap }) => {
        await tap(await centre(a, '[data-testid=touch-use]'));
        await untilTrue('the dialogue', async () => ((await talkOpen(a)) > 0 ? true : null), { timeoutMs: 5000 });
        await closeTalk(a);
        // Back beside Bram in case the fight led the hero off (the prompt is what shows the button).
        await untilTrue('the button', async () => ((await useBtn(a).count()) > 0 ? true : null), { timeoutMs: 8000 });
        await tap(await centre(a, '[data-testid=touch-attack]'));
        await sleep(300);
        c.assert(!(await talkOpen(a)), 'Attack with a finger on the stick opened a dialogue');
      });
      const after = await a.probe();
      return `the hero moved ${Math.hypot(after.x - before.x, after.z - before.z).toFixed(1)} while the buttons took their taps`;
    });

    await c.step('Away from everyone and everything the button is gone; Attack still attacks', async () => {
      const bram = await npcOf(a, 'bram');
      await c.debug.op(a.id, 'teleport', { x: Math.round(bram.x + 14), z: Math.round(bram.z + 14) });
      await untilTrue('no prompt', async () => ((await useBtn(a).count()) === 0 ? true : null), { timeoutMs: 8000 });
      await a.page.locator('[data-testid=touch-attack]').tap();
      await sleep(300);
      c.assert(!(await talkOpen(a)), 'a dialogue opened far from anyone');
      await c.debug.op(a.id, 'teleport', { x: Math.round(bram.x), z: Math.round(bram.z + 2) });
      await untilTrue('the prompt again', async () => ((await useBtn(a).count()) > 0 ? true : null), {
        timeoutMs: 8000,
      });
      return 'gone away from Bram, back beside him';
    });

    await c.step(
      'Every phone size in Vietnamese: the button is 44 px or more, clear of every control',
      async ({ shot }) => {
        const rows = [];
        for (const s of SIZES) {
          await a.page.setViewportSize({ width: s.width, height: s.height });
          await sleep(1200);
          const m = await layout(c, a, `vi ${s.width}x${s.height}`);
          await shot(a, `vi-${s.width}x${s.height}`);
          const k = await crowd(a);
          rows.push(
            `${s.width}x${s.height}: ${m.w}x${m.h}; under 44px: ${k.small.join(', ') || 'none'}; touching: ${k.close.join(', ') || 'none'}`,
          );
        }
        return rows.join(' | ');
      },
    );

    await c.step(
      'The full HUD (compact off): the button is clear of the minimap, the place name and every control, at every size',
      async ({ shot }) => {
        await a.page.evaluate(() => globalThis.document.body.classList.remove('hud-compact'));
        const rows = [];
        const bad = [];
        for (const s of [...SIZES, ...UPRIGHT]) {
          await a.page.setViewportSize({ width: s.width, height: s.height });
          await settled(a);
          const m = await measure(a);
          const over = m.others.concat(m.w < 44 || m.h < 44 ? [`${m.w}x${m.h}`] : []);
          if (over.length) bad.push(`${s.width}x${s.height}: ${over.join(', ')}`);
          await shot(a, `full-hud-${s.width}x${s.height}`);
          const r = await a.page.evaluate(() => {
            const q = (sel) => {
              const e = globalThis.document.querySelector(sel)?.getBoundingClientRect();
              return e ? [e.left, e.top, e.right, e.bottom].map(Math.round).join(',') : '-';
            };
            return `use ${q('[data-testid=touch-use]')} compass ${q('#compass')} s3 ${q('#hotbar .slot.s3')}`;
          });
          rows.push(`${s.width}x${s.height}: ${m.w}x${m.h}, touching ${m.others.join(', ') || 'none'} (${r})`);
        }
        await a.page.evaluate(() => globalThis.document.body.classList.add('hud-compact'));
        c.assert(bad.length === 0, `the button overlaps in the full HUD: ${bad.join(' | ')} :: ${rows.join(' | ')}`);
        return rows.join(' | ');
      },
    );

    await c.step('The same in English at 667x290 and 844x390', async ({ shot }) => {
      b = await c.newPlayer({ name: 'Ben', locale: 'en', screen: SIZES[1], query: '&touch=1' });
      const bram = await untilTrue('Bram in view', () => npcOf(b, 'bram'));
      await c.debug.op(b.id, 'teleport', { x: Math.round(bram.x), z: Math.round(bram.z + 2) });
      await untilTrue('the talk prompt', async () => ((await useBtn(b).count()) > 0 ? true : null));
      const rows = [];
      for (const s of [SIZES[1], SIZES[2]]) {
        await b.page.setViewportSize({ width: s.width, height: s.height });
        await sleep(1200);
        const m = await layout(c, b, `en ${s.width}x${s.height}`);
        c.assert(m.label === 'Talk or use', `English label "${m.label}"`);
        await shot(b, `en-${s.width}x${s.height}`);
        rows.push(`${s.width}x${s.height}: ${m.w}x${m.h}`);
      }
      return rows.join('; ');
    });

    await c.step(
      'Held upright (390x844, 375x667, 430x932) in Vietnamese and English: 44 px or more, clear of every control, and a tap opens the talk',
      async ({ shot }) => {
        const rows = [];
        for (const [who, locale] of [
          [a, 'vi'],
          [b, 'en'],
        ]) {
          const bram = await npcOf(who, 'bram');
          await c.debug.op(who.id, 'teleport', { x: Math.round(bram.x), z: Math.round(bram.z + 2) });
          for (const s of UPRIGHT) {
            await who.page.setViewportSize({ width: s.width, height: s.height });
            await untilTrue('the button', async () => ((await useBtn(who).count()) > 0 ? true : null), {
              timeoutMs: 8000,
            });
            await settled(who);
            const m = await layout(c, who, `${locale} upright ${s.width}x${s.height}`);
            const k = await crowd(who);
            c.assert(k.small.length === 0, `${locale} ${s.width}x${s.height}: hotbar buttons under 44 px: ${k.small}`);
            await shot(who, `${locale}-upright-${s.width}x${s.height}`);
            rows.push(`${locale} ${s.width}x${s.height}: ${m.w}x${m.h}; touching: ${k.close.join(', ') || 'none'}`);
          }
          // A tap in the smallest upright size opens the talk.
          await who.page.setViewportSize({ width: 375, height: 667 });
          await settled(who);
          await useBtn(who).tap();
          await untilTrue('the dialogue', async () => ((await talkOpen(who)) > 0 ? true : null), { timeoutMs: 5000 });
          await closeTalk(who);
        }
        return rows.join(' | ');
      },
    );
  },
};
