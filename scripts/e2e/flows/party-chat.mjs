// Two accounts meet: say chat reaches the other, a party invite is accepted, party chat reaches only the party. The HUD
// party frame (client.md §11.1) on the way: a party of one and of two on a desktop (A, 1280x720 and 1150x500) and a
// phone held sideways (B, touch, Vietnamese, 844x390, 667x290 and 667x375, folded and unfolded, compact and full HUD),
// a tap on a member row that targets them and a second that opens their Details card (client.md §11.2), Theo sau
// from that card (desktop: the row's "Chi tiết"; phone: the second tap) starting a follow that the badge's Dừng ends,
// and leaving through the frame. The default 'All' chat tab shows say and party lines together, tagged by channel,
// its picker sends on Party, and on the phone party lines show on the bare chat preview clear of the party frame,
// and of a party of three's frame and a tamer's companion card, sideways and upright.
import { sleep } from '../lib/stack.mjs';
import {
  chatPreviewBox,
  hudOverlaps,
  openCard,
  partyFit,
  personCard,
  seeOther,
  stores,
  untilTrue,
} from '../lib/page.mjs';

const PHONE = { width: 844, height: 390, touch: true };
const PHONES = [PHONE, { width: 667, height: 290 }, { width: 667, height: 375 }];
const DESKTOPS = [
  { width: 1280, height: 720 },
  { width: 1150, height: 500 },
];
const row = (name) => `#party .mmo-member[data-name=${JSON.stringify(name)}]`;
const size = (v) => `${v.width}x${v.height}`;

/** Whether the frame's text and parts are on `p`'s page: header text, member names, the alone hint. */
const frame = (p) =>
  p.page.evaluate(() => {
    const d = globalThis.document;
    const el = d.querySelector('#party');
    if (!el) return null;
    const r = el.getBoundingClientRect();
    return {
      cls: el.className,
      head: d.querySelector('[data-testid=party-head]')?.textContent ?? '',
      names: [...el.querySelectorAll('.mmo-member')].map((m) => m.dataset.name),
      alone: !!el.querySelector('[data-testid=party-alone]'),
      badge: !!el.querySelector('[data-testid=party-invite-badge]'),
      box: [Math.round(r.left), Math.round(r.top), Math.round(r.right), Math.round(r.bottom)],
    };
  });

/** Shots of `p` at each size; on touch, the frame must overlap no control or plate (folded) and be on screen. */
async function sizes(c, p, shot, label, screens, { strict = true } = {}) {
  const out = [];
  for (const v of screens) {
    await p.page.setViewportSize({ width: v.width, height: v.height });
    await sleep(700);
    const f = await frame(p);
    c.assert(f, `${label} ${size(v)}: no #party`);
    const hits = (await hudOverlaps(p)).filter((h) => h.includes('party'));
    if (strict) c.assert(hits.length === 0, `${label} ${size(v)}: ${hits.join('; ')}`);
    // On a phone nothing leaves the frame's sides and no scroll bar shows (the owner's report, 2026-11-30).
    if (p.screen?.touch) {
      const fit = await partyFit(p);
      c.assert(!fit.wide && !fit.bar && fit.cut.length === 0, `${label} ${size(v)}: ${JSON.stringify(fit)}`);
      c.assert(fit.hintLines <= 1 && !fit.overStick, `${label} ${size(v)}: ${JSON.stringify(fit)}`);
    }
    await shot(p, `${label}-${size(v)}`);
    out.push(`${size(v)} [${f.box.join(',')}]${hits.length ? ` overlaps ${hits.join('; ')}` : ''}`);
  }
  return out.join(', ');
}

/** Unfolds a touch frame (a tap on the header of an unfolded one opens the Social panel instead). */
async function unfold(p) {
  if ((await frame(p))?.cls.includes('folded')) await p.page.locator('[data-testid=party-head]').tap();
  await p.page.locator('#party.open').waitFor({ timeout: 3000 });
}

/** Turns the touch compact HUD on or off through the touch settings (mobile.mjs does the same). */
async function compactHud(p, on) {
  await p.openPanel('settings');
  await p.page.locator('[data-testid=touch-settings]').waitFor({ timeout: 5000 });
  await p.page.locator(`[data-testid=touch-compactHud-${on ? 'on' : 'off'}]`).tap();
  await p.openPanel(false);
  await sleep(400);
}

export default {
  title:
    'Two accounts chat in say, form a party through an invite (the HUD party frame for one and two, desktop and phone), and chat in the party channel.',
  async run(c) {
    let a;
    let b;
    await c.step('Two accounts, two heroes in hearthmere, seeing each other', async ({ shot }) => {
      [a, b] = await Promise.all([
        c.newPlayer({ name: 'Aria' }),
        c.newPlayer({ name: 'Bryn', locale: 'vi', screen: PHONE, query: '&touch=1' }),
      ]);
      await seeOther(a, b.character.name);
      await seeOther(b, a.character.name);
      await shot(a, 'together');
      return `${a.character.name} and ${b.character.name} see each other`;
    });

    await c.step('A says a line in say; B receives it', async ({ shot }) => {
      await stores(a, (s) => {
        s.social.openTab('say');
        s.social.draft.value = 'hello from the debug kit';
        return s.social.say();
      });
      await b.waitFor("s.social.chat.some(l => l.text === 'hello from the debug kit')", 15_000);
      await shot(b, 'chat');
      return 'B has the line';
    });

    await c.step('A invites B to a party; B accepts', async ({ shot }) => {
      c.assert(await stores(a, (s, name) => s.social.inviteToParty(name), b.character.name), 'the invite was refused');
      await untilTrue(
        'the invite to reach B',
        async () => {
          await stores(b, (s) => s.social.refresh());
          return stores(b, (s) => s.social.overview.value?.invites?.[0] ?? null);
        },
        { timeoutMs: 30_000, everyMs: 1_500 },
      );
      // A is now a party of one: the frame shows, with the hint and its Invite.
      await stores(a, (s) => s.social.refresh());
      await a.page.locator('#party [data-testid=party-alone]').waitFor({ timeout: 10_000 });
      const one = await frame(a);
      c.assert(one.head.includes('(1/5)'), `A's party header: ${one.head}`);
      const oneShots = await sizes(c, a, shot, 'party-one', DESKTOPS);
      await a.page.setViewportSize(DESKTOPS[0]);
      // B, not in a party, has the invite as the frame's badge.
      await b.page.locator('#party [data-testid=party-invite-badge]').waitFor({ timeout: 10_000 });
      const badge = await sizes(c, b, shot, 'invite-badge', [PHONE]);
      c.assert(await stores(b, (s) => s.social.accept(s.social.overview.value.invites[0])), 'accept failed');
      const members = await untilTrue(
        'B to be in a party of two',
        () =>
          stores(b, async (s) => {
            await s.social.refresh();
            const m = s.social.overview.value?.party?.members.length ?? 0;
            return m >= 2 ? m : 0;
          }),
        { timeoutMs: 20_000, everyMs: 1_000 },
      );
      return `A alone: "${one.head}" with the hint, ${oneShots}; B's invite badge ${badge}; accepted, party of ${members}`;
    });

    await c.step('Both frames list the other: desktop open, phone folded to a pill and unfolded', async ({ shot }) => {
      const an = a.character.name;
      const bn = b.character.name;
      await stores(a, (s) => s.social.refresh());
      await a.page.locator(row(bn)).waitFor({ timeout: 10_000 });
      await a.page.locator(`${row(bn)}[data-state=seen]`).waitFor({ timeout: 10_000 });
      const two = await frame(a);
      c.assert(two.head.includes('(2/5)') && two.names.includes(bn), `A's frame: ${JSON.stringify(two)}`);
      const desk = await sizes(c, a, shot, 'party-two', DESKTOPS);
      await a.page.setViewportSize(DESKTOPS[0]);

      await stores(b, (s) => s.social.refresh());
      await b.page.locator('#party.folded').waitFor({ timeout: 10_000 });
      const folded = await sizes(c, b, shot, 'party-two-folded', PHONES);
      await b.page.setViewportSize(PHONE);
      await unfold(b);
      await b.page.locator(`${row(an)}`).waitFor({ timeout: 5000 });
      const open = await sizes(c, b, shot, 'party-two-open', PHONES);
      // The full (not compact) touch HUD: the frame keeps out of the controls there too.
      await b.page.setViewportSize(PHONE);
      await compactHud(b, false);
      const full = await sizes(c, b, shot, 'party-two-full', [PHONE, PHONES[2]]);
      // On touch the header folds it (the ⋯ sheet has the Party & Guild panel).
      await b.page.locator('[data-testid=party-head]').tap();
      await b.page.locator('#party.folded').waitFor({ timeout: 3000 });
      const fullFolded = await sizes(c, b, shot, 'party-two-full-folded', [PHONE, PHONES[2]]);
      await compactHud(b, true);
      await b.page.setViewportSize(PHONE);
      return `A (desktop) "${two.head}" ${desk}; B folded ${folded}; open ${open}; full HUD open ${full}, folded ${fullFolded}`;
    });

    await c.step("A taps B's row: B is the target; a second tap opens B's Details card", async ({ shot }) => {
      const an = a.character.name;
      const bn = b.character.name;
      await a.page.locator(row(bn)).click();
      await a.waitFor(`s.hud.target && s.hud.target.name === ${JSON.stringify(bn)}`, 5000);
      await a.page.locator(`${row(bn)}.on`).waitFor({ timeout: 3000 });
      await shot(a, 'tap-target');
      await a.page.locator(row(bn)).click();
      await a.page.locator(`#person-card[data-name=${JSON.stringify(bn)}]`).waitFor({ timeout: 3000 });
      const card = await personCard(a);
      for (const act of ['follow', 'whisper', 'kick']) c.assert(card.acts.includes(act), `A's card on B: ${card.acts}`);
      c.assert(/In your party|Cùng tổ đội/.test(card.text), `the card does not say same party: ${card.text}`);
      await shot(a, 'tap-card');
      await a.page.locator('#person-card [data-act=close]').click();
      await a.page.locator('#person-card').waitFor({ state: 'detached', timeout: 3000 });

      // On the phone: unfold, tap A's row; A is the target; a second tap opens the card as a sheet.
      await unfold(b);
      await b.page.locator(`${row(an)}[data-state=seen]`).waitFor({ timeout: 10_000 });
      await b.page.locator(row(an)).tap();
      await b.waitFor(`s.hud.target && s.hud.target.name === ${JSON.stringify(an)}`, 5000);
      await shot(b, 'tap-target');
      await b.page.locator(row(an)).tap();
      await b.page.locator(`#person-card.mmo-player-sheet[data-name=${JSON.stringify(an)}]`).waitFor({ timeout: 3000 });
      const phone = await personCard(b);
      c.assert(
        phone.acts.includes('whisper') && phone.acts.includes('follow') && !phone.acts.includes('kick'),
        `B's card on A: ${phone.acts}`,
      );
      c.assert(phone.inside && phone.clipped === 0, `the phone card: ${JSON.stringify(phone)}`);
      await shot(b, 'tap-card-sheet');
      await b.page.locator('#person-card [data-act=close]').tap();
      await b.page.locator('#person-card').waitFor({ state: 'detached', timeout: 3000 });
      return `A targets ${bn} on a tap, then a card with ${card.acts.join(', ')}; B targets ${an}, then a sheet with ${phone.acts.join(', ')}`;
    });

    await c.step(
      'Theo sau from the party frame: A (Chi tiết) and B (second tap) follow, then stop',
      async ({ shot }) => {
        const an = a.character.name;
        const bn = b.character.name;
        const out = [];
        for (const [p, them, tap] of [
          [a, bn, false],
          [b, an, true],
        ]) {
          if (tap) {
            await unfold(p);
            await p.page.locator(row(them)).tap();
            // In sight the first tap targets; one more opens the card.
            if (!(await p.page.locator('#person-card').isVisible())) await p.page.locator(row(them)).tap();
            await p.page.locator(`#person-card[data-name=${JSON.stringify(them)}]`).waitFor({ timeout: 3000 });
          } else {
            await openCard(p, `#party .mmo-member-row[data-name=${JSON.stringify(them)}]`, them);
          }
          const follow = p.page.locator('#person-card [data-act=follow]');
          if (tap) await follow.tap();
          else await follow.click();
          await p.page.locator('#person-card').waitFor({ state: 'detached', timeout: 3000 });
          const w = await untilTrue(`${p.name} following ${them}`, async () => {
            const walk = (await p.probe()).walk;
            return walk.follow === 'going' || walk.follow === 'following' ? walk : null;
          });
          const badge = p.page.locator('[data-testid=auto-walk]');
          await badge.waitFor({ state: 'visible', timeout: 5000 });
          c.assert((await badge.innerText()).includes(them), `badge: ${await badge.innerText()}`);
          await shot(p, `follow-from-party-${tap ? 'phone' : 'desktop'}`);
          const stop = badge.locator('[data-act=walk-cancel]');
          if (tap) await stop.tap();
          else await stop.click();
          await untilTrue(`${p.name} to stop`, async () => (await p.probe()).walk.follow === '', { timeoutMs: 5000 });
          await badge.waitFor({ state: 'detached', timeout: 5000 });
          out.push(`${p.name}: ${w.follow}, stopped by Dừng`);
        }
        return out.join('; ');
      },
    );

    await c.step('A speaks in the party channel; B receives it', async ({ shot }) => {
      await stores(a, async (s) => {
        await s.social.refresh();
        s.social.openTab('party');
        s.social.draft.value = 'party line';
        return s.social.say();
      });
      await b.waitFor("s.social.chat.some(l => l.text === 'party line')", 15_000);
      await shot(b, 'party-chat');
      return 'B has the party line';
    });

    await c.step("A's 'All' tab shows the say and party lines tagged; its picker sends on Party", async ({ shot }) => {
      await a.page.locator('#chat .mmo-tabs [data-tab=all]').click();
      await sleep(300);
      const lines = await a.page.evaluate(() =>
        [...globalThis.document.querySelectorAll('#chat #log p')].map((p) => ({
          cls: p.className,
          tag: p.querySelector('.chat-tag')?.textContent.trim() ?? '',
          text: p.textContent,
        })),
      );
      const say = lines.findIndex((l) => l.text.includes('hello from the debug kit'));
      const party = lines.findIndex((l) => l.text.includes('party line'));
      c.assert(say >= 0 && party > say, `All: ${JSON.stringify(lines)}`);
      c.assert(lines[say].cls === 'say' && lines[say].tag === '[Say]', `the say line: ${JSON.stringify(lines[say])}`);
      c.assert(
        lines[party].cls === 'party' && lines[party].tag === '[Party]',
        `the party line: ${JSON.stringify(lines[party])}`,
      );
      c.assert((await a.page.locator('#chat .mmo-tabs [data-tab=all].unread').count()) === 0, 'All has an unread dot');
      // The picker sends on Party from 'All', and remembers it on this device.
      await a.page.locator('[data-testid=chat-send-on]').selectOption('party');
      await a.page.locator('#chat-input').fill('from all to party');
      await a.page.locator('#chat-input').press('Enter');
      await b.waitFor("s.social.chat.some(l => l.text === 'from all to party' && l.channel === 3)", 15_000);
      const kept = await a.page.evaluate(() => globalThis.localStorage.getItem('mmo.chat.send'));
      c.assert(kept === 'party', `the picker kept ${kept}`);
      await a.page.locator('#chat-input').blur();
      await sleep(300);
      await shot(a, 'chat-all-desktop');
      return `${lines.length} lines in All, say then party, tagged; the picker sent on Party and kept it`;
    });

    await c.step(
      "B's phone: party lines show on the chat preview clear of the party frame, folded and open, at 844x390 and 667x290",
      async ({ shot }) => {
        // B never picked a tab: the chat opens on 'All'.
        const tab = await stores(b, (s) => s.social.tab.value);
        c.assert(tab === 'all', `B's chat opened on ${tab}`);
        const out = [];
        let n = 0;
        for (const open of [false, true]) {
          for (const v of [PHONE, PHONES[1]]) {
            await b.page.setViewportSize({ width: v.width, height: v.height });
            if (open) await unfold(b);
            else if (!(await frame(b))?.cls.includes('folded')) await b.page.locator('[data-testid=party-head]').tap();
            n += 1;
            const text = `Tổ đội tập trung ở cổng làng (${n})`;
            await stores(
              a,
              (s, t) => {
                s.social.draft.value = t;
                return s.social.say();
              },
              text,
            );
            await untilTrue('the party line on the chat preview', () =>
              b.page.evaluate(
                (t) =>
                  globalThis.document.querySelector('[data-testid=chat-preview]')?.textContent.includes(t) ?? false,
                text,
              ),
            );
            await sleep(500);
            const f = await chatPreviewBox(b);
            const label = `${open ? 'open' : 'folded'} ${size(v)}`;
            await shot(b, `chat-preview-party-${open ? 'open' : 'folded'}-${size(v)}`);
            c.assert(f.over.length === 0, `${label}: the preview ${f.box.join(',')} covers ${f.over.join(', ')}`);
            c.assert(f.taps && !f.plate, `${label}: the preview takes no taps or paints a plate`);
            c.assert(
              f.lines.some((l) => l.cls === 'party' && !l.cut),
              `${label}: ${JSON.stringify(f.lines)}`,
            );
            out.push(`${label}: preview [${f.box.join(',')}], party [${(await frame(b)).box.join(',')}]`);
          }
        }
        await b.page.setViewportSize(PHONE);
        return out.join('; ');
      },
    );

    await c.step(
      "B leaves through the frame's ⋯; A's frame is a party of one again without a reload",
      async ({ shot }) => {
        await b.page.setViewportSize(PHONE);
        await unfold(b);
        await b.page.locator('[data-testid=party-self]').tap();
        const sheet = b.page.locator('#party-member-sheet');
        await sheet.waitFor({ timeout: 3000 });
        await shot(b, 'self-sheet');
        await sheet.locator('[data-act=leave]').tap();
        await b.page.locator('#party').waitFor({ state: 'detached', timeout: 10_000 });
        // A finds out from the party poll (10 s while in a party) or from B's party flag going off in sight.
        const t0 = Date.now();
        await a.page.locator('#party [data-testid=party-alone]').waitFor({ timeout: 25_000 });
        await shot(a, 'party-one-again');
        return `B's frame gone; A alone again after ${((Date.now() - t0) / 1000).toFixed(1)} s`;
      },
    );

    await c.step(
      'A leaves; B invites A: the phone frame is a party of one (folded, unfolded, full HUD)',
      async ({ shot }) => {
        await a.page.locator('[data-testid=party-self]').click();
        await a.page.locator('[data-testid=party-actions] [data-act=leave]').click();
        await a.page.locator('#party').waitFor({ state: 'detached', timeout: 10_000 });
        c.assert(
          await stores(b, (s, name) => s.social.inviteToParty(name), a.character.name),
          'the invite was refused',
        );
        await b.page.locator('#party.folded').waitFor({ timeout: 10_000 });
        const one = await frame(b);
        c.assert(one.head.includes('1/5'), `B's header: ${one.head}`);
        const folded = await sizes(c, b, shot, 'party-one-folded', PHONES);
        await b.page.setViewportSize(PHONE);
        await unfold(b);
        await b.page.locator('#party [data-testid=party-alone]').waitFor({ timeout: 5000 });
        const open = await sizes(c, b, shot, 'party-one-open', PHONES);
        await b.page.setViewportSize(PHONE);
        await compactHud(b, false);
        const full = await sizes(c, b, shot, 'party-one-full', [PHONE, PHONES[2]]);
        await compactHud(b, true);
        await b.page.setViewportSize(PHONE);
        // The invite button of the hint opens the online list (or the Social panel).
        await b.page.locator('#party [data-testid=party-alone] [data-act=invite]').tap();
        await b.page.locator('.mmo-panel').first().waitFor({ timeout: 5000 });
        await shot(b, 'invite-list');
        await b.openPanel(false);
        // A, not in a party, has the badge; its tap opens the Social panel with the invite.
        await stores(a, (s) => s.social.refresh());
        await a.page.locator('#party [data-testid=party-invite-badge]').waitFor({ timeout: 10_000 });
        await shot(a, 'invite-badge');
        await a.page.locator('#party [data-testid=party-invite-badge]').click();
        await sleep(800);
        await shot(a, 'invite-badge-panel');
        return `B "${one.head}": folded ${folded}; open ${open}; full HUD ${full}; A has the badge`;
      },
    );

    await c.step(
      "A tamer's phone in a party of three with its companion out: the chat preview stays clear of the party frame " +
        '(844x390, 667x290, folded and open), then of the pet card once alone, sideways and upright (390x844, 375x667)',
      async ({ shot }) => {
        const tam = await c.newPlayer({ name: 'Tamsin', cls: 'tamer', locale: 'vi', screen: PHONE, query: '&touch=1' });
        const cato = await c.newPlayer({ name: 'Cato' });
        await c.debug.op(tam.id, 'god', { on: true });
        for (const p of [a, cato]) {
          c.assert(await stores(tam, (s, name) => s.social.inviteToParty(name), p.character.name), 'invite refused');
          await untilTrue(
            `the invite to reach ${p.name}`,
            async () => {
              await stores(p, (s) => s.social.refresh());
              return stores(
                p,
                (s, from) => s.social.overview.value?.invites?.some((i) => i.fromName === from),
                tam.character.name,
              );
            },
            { timeoutMs: 30_000, everyMs: 1_500 },
          );
          c.assert(
            await stores(
              p,
              (s, from) => s.social.accept(s.social.overview.value.invites.find((i) => i.fromName === from)),
              tam.character.name,
            ),
            `${p.name} could not accept`,
          );
        }
        await untilTrue(
          'a party of three on the tamer',
          () =>
            stores(tam, async (s) => {
              await s.social.refresh();
              return (s.social.overview.value?.party?.members.length ?? 0) >= 3;
            }),
          { timeoutMs: 30_000, everyMs: 1_500 },
        );
        // Skills are off in town: sketch the companion out on the road, as the audio flow does.
        await c.debug.op(tam.id, 'teleport', { x: 90, z: 60 });
        await sleep(1500);
        // On touch the pet card yields to the party frame (it shows again once the tamer is alone): the companion is
        // out when the card, shown or not, holds a live entry.
        await untilTrue(
          "the tamer's companion",
          async () => {
            if ((await tam.page.locator('#pets .mmo-pet[data-pet]').count()) > 0) return true;
            await tam.cast(1);
            return false;
          },
          { timeoutMs: 30_000, everyMs: 2_000 },
        );
        // Three channels: World (Cato), party (A), a whisper (Cato to the tamer).
        const said = ['Ai bán đá nâng cấp không?', 'Tổ đội ra cổng làng nhé', 'Mình gửi riêng bạn nè'];
        await stores(
          cato,
          async (s, t) => {
            s.social.openTab('world');
            s.social.draft.value = t;
            await s.social.say();
          },
          said[0],
        );
        await stores(
          a,
          async (s, t) => {
            s.social.openTab('party');
            s.social.draft.value = t;
            await s.social.say();
          },
          said[1],
        );
        await stores(
          cato,
          async (s, [t, name]) => {
            if (await s.social.whisper(name)) {
              s.social.draft.value = t;
              await s.social.say();
            }
          },
          [said[2], tam.character.name],
        );
        await untilTrue('the three lines on the preview', () =>
          tam.page.evaluate(
            (t) =>
              t.every((x) => globalThis.document.querySelector('[data-testid=chat-preview]')?.textContent.includes(x)),
            said,
          ),
        );
        const out = [];
        const check = async (label) => {
          await sleep(800);
          const f = await chatPreviewBox(tam);
          c.assert(f, `${label}: no chat preview`);
          c.assert(f.over.length === 0, `${label}: the preview ${f.box.join(',')} covers ${f.over.join(', ')}`);
          const hud = (await hudOverlaps(tam)).filter((h) => h.includes('chat-preview'));
          c.assert(hud.length === 0, `${label}: ${hud.join('; ')}`);
          c.assert(f.lines.filter((l) => !l.cut).length >= 1, `${label}: no line shows`);
          const kinds = f.lines.map((l) => l.cls).join('/');
          await shot(tam, `chat-preview-party3-pet-${label.replace(/ /g, '-')}`);
          out.push(`${label}: [${f.box.join(',')}] ${kinds}`);
        };
        for (const open of [false, true]) {
          for (const v of [PHONE, PHONES[1]]) {
            await tam.page.setViewportSize({ width: v.width, height: v.height });
            await sleep(400);
            const isFolded = (await frame(tam))?.cls.includes('folded');
            if (open && isFolded) await tam.page.locator('[data-testid=party-head]').tap();
            if (!open && !isFolded) await tam.page.locator('[data-testid=party-head]').tap();
            await check(`${open ? 'open' : 'folded'} ${size(v)}`);
          }
        }
        // Alone again, the tamer's pet card shows in the frame's place: the preview stays clear of it too.
        c.assert(await stores(tam, (s) => s.social.leaveParty()), 'the tamer could not leave');
        await tam.page.locator('#party').waitFor({ state: 'detached', timeout: 15_000 });
        await tam.page.locator('#pets').waitFor({ state: 'visible', timeout: 15_000 });
        for (const v of [PHONE, PHONES[1]]) {
          await tam.page.setViewportSize({ width: v.width, height: v.height });
          await check(`pet card ${size(v)}`);
        }
        await tam.page.setViewportSize({ width: 390, height: 844 });
        const play = tam.page.locator('[data-testid=rotate-play-upright]');
        await play.waitFor({ state: 'visible', timeout: 15_000 });
        await play.tap();
        await tam.page.locator('[data-testid=rotate-hint]').waitFor({ state: 'detached', timeout: 5000 });
        for (const v of [
          { width: 390, height: 844 },
          { width: 375, height: 667 },
        ]) {
          await tam.page.setViewportSize(v);
          await check(`upright ${size(v)}`);
        }
        await tam.close();
        await cato.close();
        return out.join('; ');
      },
    );
  },
};
