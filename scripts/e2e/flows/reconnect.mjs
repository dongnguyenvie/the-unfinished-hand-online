// The network goes and comes back (docs/specs/mmo.md §9.5): a short dip, a wifi switch, a long outage past the
// session timeout and the ticket's life, a sleeping tab, and a hidden tab whose game server refuses the first new
// socket. After each, the hero must see the other player, the monsters and every NPC again by themselves, without
// leaving the zone; while it tries a badge says so. When the tries run out a modal covers the stale world, and its
// Reconnect button brings the world back. The faults are the debug kit's `__debug.net` (the socket is held silent,
// closed, or every socket and fetch fails, or only the sockets), `__debug.hide` and Chrome's own page freeze. Hero A
// plays in Vietnamese, so the badge and the modal are shot in the language the game ships. A tab hidden for minutes
// keeps its socket (keepalives) and comes back with no reconnect, its hero standing where it was hidden while walking;
// past its hold (`__debug.net('hold')`) it lets go and reconnects when shown. Chrome's CPU is read for both.
import { seeOther, untilTrue } from '../lib/page.mjs';
import { chromeCpuPercent, chromeCpuTimes } from '../lib/power.mjs';

/** Seconds the world may take to come back after the network does. */
const BACK_WITHIN_S = 10;
/** A hidden tab that keeps its socket: hidden this long, Chrome's CPU read from `CPU_FROM_S` to `CPU_TO_S`. */
const HIDDEN_S = 180;
const CPU_FROM_S = 30;
const CPU_TO_S = 150;
/** The same hidden tabs once their hold let go (no socket): CPU from `HOLD_CPU_FROM_S` to `HOLD_CPU_TO_S`. */
const HOLD_CPU_FROM_S = 25;
const HOLD_CPU_TO_S = 85;
/** `NetInfo.wsClose` of a hold that ended (`WS_CLOSE_AWAY`). */
const WS_CLOSE_AWAY = 4002;
/** Units the hero may still move after the hide (the input in flight); walking on for minutes is hundreds. */
const MAX_DRIFT = 3;

const fmtCpu = (cpu) =>
  Object.entries(cpu.byType)
    .map(([k, v]) => `${k} ${v}`)
    .join(', ');

/** What `p` sees: other players and monsters in the probe, and the net state. */
async function seen(p, other) {
  const pr = await p.probe();
  const mobs = pr.mobs ?? [];
  return {
    players: mobs.filter((m) => m.kind === 'player' && m.name.includes(other)).length,
    monsters: mobs.filter((m) => m.kind === 'monster').length,
    netState: pr.netState,
    netClose: pr.netClose,
    npcs: (pr.npcs ?? []).length,
    ownId: pr.ownId ?? 0,
    dead: pr.dead ?? false,
    link: pr.link?.kind ?? '',
    reconnects: pr.reconnects ?? 0,
    tick: pr.tick,
  };
}

/** The badge (`.mmo-reconnect`) and the modal (`.mmo-lost`) on `p`'s page, and what has the focus. */
const linkUi = (p) =>
  p.page.evaluate(() => {
    const doc = globalThis.document;
    const modal = doc.querySelector('.mmo-lost');
    const hit = doc.elementFromPoint(globalThis.innerWidth / 2, globalThis.innerHeight / 2);
    return {
      badge: doc.querySelector('.mmo-reconnect')?.textContent ?? null,
      modal: modal ? (modal.querySelector('h2')?.textContent ?? '') : null,
      covered: !!modal && !!hit && modal.contains(hit),
      focusInModal: !!modal && modal.contains(doc.activeElement),
    };
  });

/**
 * Waits until `p` sees `other`, at least one monster and `npcs` NPCs again (the NPCs it saw before the fault: the
 * rebuilt world is complete), with the socket running (so the welcome named its own hero) and the badge gone; the
 * seconds it took. The own id is not tested against 0: wire id 0 is the first avatar slot, a hero's own id when it
 * joined the room first.
 */
async function back(c, p, other, { from = Date.now(), within = BACK_WITHIN_S, npcs = 0 } = {}) {
  let last = null;
  try {
    await untilTrue(
      `${p.name} to see ${other} and the monsters again`,
      async () => {
        last = await seen(p, other);
        return (
          last.players > 0 &&
          last.monsters > 0 &&
          last.npcs >= npcs &&
          !last.dead &&
          last.link === 'up' &&
          last.netState === 3
        );
      },
      { timeoutMs: within * 1000, everyMs: 250 },
    );
  } catch (e) {
    throw new Error(`${e.message}; last probe ${JSON.stringify(last)}`);
  }
  return { secs: (Date.now() - from) / 1000, ...last };
}

export default {
  title: 'The network drops and comes back: the hero sees the other players and the monsters again by themselves.',
  async run(c) {
    let a;
    let b;
    let other;
    /** Chrome's CPU with both tabs hidden and kept alive (the step below the keepalive one compares). */
    let keptCpu = null;
    const keepMonsters = async () => {
      const me = await a.probe();
      if ((me.mobs ?? []).some((m) => m.kind === 'monster')) return;
      await c.debug.op(a.id, 'spawn', { monster: 'bristlehog', level: 1, count: 3, x: me.x + 7, z: me.z + 2 });
    };

    await c.step('Two heroes in hearthmere see each other; monsters stand by A', async ({ shot }) => {
      [a, b] = await Promise.all([c.newPlayer({ name: 'Ada', locale: 'vi' }), c.newPlayer({ name: 'Bex' })]);
      other = b.character.name;
      await seeOther(a, other);
      await seeOther(b, a.character.name);
      await c.debug.op(a.id, 'god', { on: true });
      await keepMonsters();
      const s = await back(c, a, other);
      await shot(a, 'before');
      return `A sees ${s.players} of B and ${s.monsters} monsters`;
    });

    const fault = async (title, op, ms, label, { during = false } = {}) => {
      await c.step(title, async ({ shot }) => {
        await keepMonsters();
        const before = await back(c, a, other);
        await a.dbg((d, x) => d.net(x.op, x.ms), { op, ms });
        let badge = '';
        if (during) {
          // Mid-outage: the badge says it is trying, and the stale world still takes no modal.
          await c.sleep(6_000);
          const ui = await linkUi(a);
          if (!ui.badge || ui.modal !== null) throw new Error(`no badge mid-outage: ${JSON.stringify(ui)}`);
          badge = `; badge "${ui.badge}"`;
          await shot(a, `${label}-badge`);
          await c.sleep(ms - 6_000 + 250);
        } else {
          await c.sleep(ms + 250);
        }
        const s = await back(c, a, other, { from: Date.now(), npcs: before.npcs });
        await seeOther(b, a.character.name);
        // The hero still walks: the prediction agrees with the server again.
        const p0 = await a.probe();
        await a.walkTo(p0.x + 3, p0.z, { within: 1, timeoutMs: 10_000 });
        await shot(a, label);
        return `back in ${s.secs.toFixed(1)} s: ${s.players} of B, ${s.monsters} monsters, ${s.npcs}/${before.npcs} NPCs, ${s.reconnects} reconnects${badge}`;
      });
    };

    await fault('A short dip (3 s): the socket stays open but silent', 'stall', 3_000, 'dip');
    await fault('A wifi switch: the socket closes at once', 'drop', 0, 'switch');
    await fault('A long silence (15 s), past the server session timeout', 'stall', 15_000, 'silence');
    await fault('Offline for 45 s: no socket, no fetch, the ticket expires', 'offline', 45_000, 'offline', {
      during: true,
    });

    await c.step('A sleeping tab (20 s, the page frozen by Chrome)', async ({ shot }) => {
      await keepMonsters();
      await back(c, a, other);
      const before = await back(c, a, other);
      const cdp = await a.context.newCDPSession(a.page);
      await cdp.send('Page.setWebLifecycleState', { state: 'frozen' });
      await c.sleep(20_000);
      await cdp.send('Page.setWebLifecycleState', { state: 'active' });
      const s = await back(c, a, other, { from: Date.now(), npcs: before.npcs });
      await seeOther(b, a.character.name);
      await shot(a, 'woken');
      return `back in ${s.secs.toFixed(1)} s: ${s.players} of B, ${s.monsters} monsters, ${s.reconnects} reconnects`;
    });

    // The owner's stale world (before this flow's fix): a tab in the background loses its socket, the new socket of
    // the reconnect fails while the tick loop is paused, and that close was taken for the old socket's: no more
    // tries, the last frame drawn for good.
    await c.step(
      'A hidden tab: the socket is lost and the game server refuses for 12 s; shown after 20 s',
      async ({ shot }) => {
        await keepMonsters();
        const before = await back(c, a, other);
        await a.dbg((d) => d.hide(true));
        await a.dbg((d) => d.net('refuse', 12_000));
        await c.sleep(20_000);
        const hidden = await seen(a, other);
        await a.dbg((d) => d.hide(false));
        const s = await back(c, a, other, { from: Date.now(), npcs: before.npcs });
        await seeOther(b, a.character.name);
        await shot(a, 'shown');
        return `hidden 20 s (link ${hidden.link}, net ${hidden.netState}/${hidden.netClose}); back ${s.secs.toFixed(1)} s after shown: ${s.players} of B, ${s.monsters} monsters, ${s.npcs}/${before.npcs} NPCs, ${s.reconnects} reconnects`;
      },
    );

    // A hidden tab keeps its place (§9.5): keepalives from the socket's own messages, a still input, no reconnect.
    // Both tabs are hidden while Chrome's CPU is read, so a drawing tab does not drown the hidden ones.
    await c.step(
      `A tab hidden ${HIDDEN_S / 60} min while walking keeps its socket: shown, it is back at once, with no reconnect`,
      async ({ shot }) => {
        await keepMonsters();
        const before = await back(c, a, other);
        const stood = await a.probe();
        await a.page.keyboard.down('KeyW');
        await c.sleep(1_000);
        const walking = await a.probe();
        const walked = Math.hypot(walking.x - stood.x, walking.z - stood.z);
        if (walked < 1) throw new Error(`W held 1 s walked ${walked.toFixed(1)} units`);
        await Promise.all([a.dbg((d) => d.hide(true)), b.dbg((d) => d.hide(true))]);
        await c.sleep(CPU_FROM_S * 1000);
        const cpu0 = await chromeCpuTimes(a.context.browser());
        await c.sleep((CPU_TO_S - CPU_FROM_S) * 1000);
        const cpu = chromeCpuPercent(cpu0, await chromeCpuTimes(a.context.browser()));
        await c.sleep((HIDDEN_S - CPU_TO_S) * 1000);
        const hidden = await seen(a, other);
        // The key comes up while the tab is hidden, as when the player let go of it in another window.
        await a.page.keyboard.up('KeyW');
        const shown = Date.now();
        await Promise.all([a.dbg((d) => d.hide(false)), b.dbg((d) => d.hide(false))]);
        const s = await back(c, a, other, { from: shown, within: 2, npcs: before.npcs });
        const after = await a.probe();
        const moved = Math.hypot(after.x - walking.x, after.z - walking.z);
        await seeOther(b, a.character.name);
        if (hidden.netState !== 3 || hidden.link !== 'up')
          throw new Error(`the socket did not stay up while hidden: ${JSON.stringify(hidden)}`);
        if (s.reconnects !== before.reconnects || s.ownId !== before.ownId)
          throw new Error(`a reconnect: ${before.reconnects} → ${s.reconnects}, own id ${before.ownId} → ${s.ownId}`);
        if (moved > MAX_DRIFT) throw new Error(`the hero walked on while hidden: ${moved.toFixed(1)} units`);
        await shot(a, 'kept');
        keptCpu = cpu;
        return `hidden ${HIDDEN_S} s (net ${hidden.netState}, link ${hidden.link}); back ${s.secs.toFixed(1)} s after shown, ${s.reconnects - before.reconnects} reconnects, own id kept, moved ${moved.toFixed(1)} units after W held at the hide (${walked.toFixed(1)} in the second before); Chrome CPU, both tabs hidden, ${CPU_FROM_S}–${CPU_TO_S} s: ${cpu.total} % (${fmtCpu(cpu)})`;
      },
    );

    // The hold's end (`net('hold')`, 15 s here, 15 min by default): the page lets go of its place, and shown again it
    // reconnects. With no socket left, the same hidden tabs are today's (before keepalive) cost.
    await c.step(
      'A tab hidden past its hold (15 s here) lets go of its place; shown, it reconnects',
      async ({ shot }) => {
        await keepMonsters();
        const before = await back(c, a, other);
        await Promise.all([a.dbg((d) => d.net('hold', 15_000)), b.dbg((d) => d.net('hold', 15_000))]);
        await Promise.all([a.dbg((d) => d.hide(true)), b.dbg((d) => d.hide(true))]);
        await c.sleep(HOLD_CPU_FROM_S * 1000);
        const hidden = await seen(a, other);
        const cpu0 = await chromeCpuTimes(a.context.browser());
        await c.sleep((HOLD_CPU_TO_S - HOLD_CPU_FROM_S) * 1000);
        const cpu = chromeCpuPercent(cpu0, await chromeCpuTimes(a.context.browser()));
        await Promise.all([a.dbg((d) => d.net('hold', 0)), b.dbg((d) => d.net('hold', 0))]);
        const shown = Date.now();
        await Promise.all([a.dbg((d) => d.hide(false)), b.dbg((d) => d.hide(false))]);
        const s = await back(c, a, other, { from: shown, npcs: before.npcs });
        await seeOther(b, a.character.name);
        if (hidden.netState !== 5 || hidden.netClose !== WS_CLOSE_AWAY)
          throw new Error(`the hold did not let go: ${JSON.stringify(hidden)}`);
        if (s.reconnects !== before.reconnects + 1)
          throw new Error(`reconnects ${before.reconnects} → ${s.reconnects}`);
        await shot(a, 'let-go');
        return `hidden ${HOLD_CPU_TO_S} s: net ${hidden.netState}/${hidden.netClose} at ${HOLD_CPU_FROM_S} s; back ${s.secs.toFixed(1)} s after shown with 1 reconnect; Chrome CPU, both tabs hidden with no socket, ${HOLD_CPU_FROM_S}–${HOLD_CPU_TO_S} s: ${cpu.total} % (${fmtCpu(cpu)}); kept alive above: ${keptCpu?.total} %`;
      },
    );

    await c.step(
      'The tries run out (3 of them, offline 30 s): a modal covers the stale world; Reconnect brings it back',
      async ({ shot }) => {
        await keepMonsters();
        const before = await back(c, a, other);
        await a.dbg((d) => d.reconnectTries(3));
        const t0 = Date.now();
        await a.dbg((d) => d.net('offline', 30_000));
        await untilTrue('the give-up modal', async () => (await linkUi(a)).modal !== null, {
          timeoutMs: 20_000,
          everyMs: 250,
        });
        const upIn = (Date.now() - t0) / 1000;
        // Keys go to the modal, not to the world or the chat.
        await a.page.keyboard.press('KeyW');
        await a.page.keyboard.press('Tab');
        const ui = await linkUi(a);
        if (!ui.covered || !ui.focusInModal || ui.badge !== null)
          throw new Error(`modal not blocking: ${JSON.stringify(ui)}`);
        await shot(a, 'gave-up');
        // It waits for the player: the network coming back does not close it.
        await c.sleep(Math.max(0, 30_000 - (Date.now() - t0)) + 2_000);
        if ((await linkUi(a)).modal === null) throw new Error('the modal closed by itself');
        await a.dbg((d) => d.reconnectTries(0));
        const clicked = Date.now();
        await a.page.click('.mmo-lost .btn.primary');
        const s = await back(c, a, other, { from: clicked, npcs: before.npcs });
        await seeOther(b, a.character.name);
        await shot(a, 'reconnected');
        return `modal "${ui.modal}" ${upIn.toFixed(1)} s into the outage, covering the world, keys held; Reconnect: back in ${s.secs.toFixed(1)} s with ${s.players} of B, ${s.monsters} monsters, ${s.npcs}/${before.npcs} NPCs`;
      },
    );
  },
};
