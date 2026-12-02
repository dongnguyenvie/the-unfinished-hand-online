// PvP in two zones, in Vietnamese. Hearthmere is a safe zone with a duel ground (mmo.md §15.12): outside it a duel and
// open PK are refused with a line that says where to go; inside it only an accepted duel hurts, a level 1 hero can
// duel there, and the one who walks out loses. Then Larkmeadow: a waystone refuses with its own line, and two geared
// heroes fight a duel out in the open until it ends. The skills are cast through the real hotbar. Last, auto-target in
// a duel with a monster nearer than the opponent (and targeted): key 1 on a PC and the Attack button on a phone go for
// the opponent, never the monster (client.md §9.5).
import { seeOther, stores, untilTrue } from '../lib/page.mjs';
import { spawn } from '../lib/audio.mjs';
import { sleep } from '../lib/stack.mjs';

/** Hearthmere's duel ground (`content/areas.json` `hearthmere_duel_ground`). */
const GROUND = { x: -36, z: -64, r: 10 };

/**
 * Waits for a toast whose title holds `part`; returns the title. A toast is one slot that the next one replaces (the quest
 * toasts of a new hero come in the same second), so it is read every 40 ms, and a line of the chat log with the same words
 * (the game logs each refusal there too) counts as the toast having come.
 */
const toast = (p, part) =>
  untilTrue(
    `${p.name} to see a toast with "${part}"`,
    async () => {
      const t = (await p.snap()).hud.toast;
      if (t && t.title.includes(part)) return t.title;
      const line = p.page.getByText(part).first();
      return (await line.count()) > 0 ? ((await line.textContent()) ?? '').trim() : null;
    },
    { timeoutMs: 10_000, everyMs: 40 },
  );

/** Debug teleport takes whole world units. */
const place = (c, p, x, z) => c.debug.op(p.id, 'teleport', { x: Math.round(x), z: Math.round(z) });

const dist = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);

/** Waits until `p` stands within `r` of `at`: a debug teleport is an op the room takes at its next tick. */
const arrive = (p, at, r = 4) =>
  untilTrue(
    `${p.name} to stand by (${Math.round(at.x)}, ${Math.round(at.z)})`,
    async () => dist(await p.probe(), at) < r,
    {
      timeoutMs: 10_000,
      everyMs: 100,
    },
  );

/**
 * `att` and `foe` duel by a monster 1 unit from `att` that `att` has targeted, the opponent 2 units away on the other
 * side (inside a melee skill's reach: key 1 does not walk up); `press` is the attack (key 1, the Attack button), pressed until the opponent is hurt. Asserts the
 * press made the opponent the target and hurt them, then ends the duel by a step out of the ring.
 */
async function duelByMonster(c, att, foe, press, label, shot) {
  await Promise.all([att, foe].map((p) => c.debug.op(p.id, 'heal', {})));
  const here = await att.probe();
  const x = Math.round(here.x);
  const z = Math.round(here.z);
  await place(c, att, x, z);
  await place(c, foe, x - 2, z);
  await Promise.all([arrive(att, { x, z }), arrive(foe, { x: x - 2, z })]);
  await sleep(400);
  // The monster is a training dummy: it never moves (a sproutling wanders, and in the seconds of an offer and a countdown
  // it had walked past the opponent). It spawns on the nearest free spot, which the two heroes beside it can push a unit or
  // two from where it was asked for: spawn again, up to three times, until it is the nearer one (the duel below is about that).
  let m;
  let them;
  for (let tries = 0; ; tries++) {
    m = await spawn(c, att, { monster: 'bad_dummy', rank: 1, level: 30, x: x + 1, z });
    them = await seeOther(att, foe.character.name);
    const at = await att.probe();
    const mob = at.mobs.find((e) => e.slot === m.slot);
    const other = at.mobs.find((e) => e.slot === them.slot);
    if (mob && other && dist(mob, at) < dist(other, at) - 0.2) break;
    c.assert(tries < 3, `the monster does not spawn nearer than ${foe.name} (3 tries)`);
  }
  await att.send({ kind: 'pvp', op: 1, a: them.slot });
  await foe.waitFor('s.social.duelOffer', 15_000).catch(async (e) => {
    const [sa, sf] = await Promise.all([att.snap(), foe.snap()]);
    throw new Error(
      `${e.message}; ${att.name} toast ${JSON.stringify(sa.hud.toast)}, duel phase ${sa.social.pk.duelPhase}/${sf.social.pk.duelPhase}, zone ${sa.zone.key}/${sf.zone.key}, ${att.name} at ${JSON.stringify(await att.probe().then((q) => [q.x, q.z]))}, ${foe.name} at ${JSON.stringify(await foe.probe().then((q) => [q.x, q.z]))}`,
      { cause: e },
    );
  });
  await stores(foe, (s) => s.social.answerDuel(true));
  await Promise.all([att, foe].map((p) => p.waitFor('s.social.pk.duelPhase === 3', 20_000)));
  // Targeted once the duel is on (an elite one, to outlast the swings of this moment): the stale monster target.
  let before;
  for (let tries = 0; tries < 3; tries++) {
    await att.target(m.slot);
    await sleep(300);
    before = await att.probe();
    if (before.target === m.slot) break;
  }
  const mob = before.mobs.find((e) => e.slot === m.slot);
  const other = before.mobs.find((e) => e.slot === them.slot);
  c.assert(mob && other, `the monster or ${foe.name} is out of view`);
  c.assert(before.target === m.slot, `the monster is not the target before the press (target ${before.target})`);
  c.assert(
    dist(mob, before) < dist(other, before),
    `the monster is not the nearer one (monster ${dist(mob, before).toFixed(1)} at ${mob.x.toFixed(1)},${mob.z.toFixed(1)}, ${foe.name} ${dist(other, before).toFixed(1)} at ${other.x.toFixed(1)},${other.z.toFixed(1)}, hero ${before.x.toFixed(1)},${before.z.toFixed(1)})`,
  );
  const hp0 = (await foe.snap()).hud.hp;
  let presses = 0;
  const hp1 = await untilTrue(
    `${foe.name} hurt by ${label}`,
    async () => {
      if (presses++ % 6 === 0) await press();
      const hp = (await foe.snap()).hud.hp;
      return hp < hp0 ? hp : null;
    },
    { timeoutMs: 20_000, everyMs: 250 },
  );
  const after = await att.probe();
  c.assert(after.target === them.slot, `${label} left the target on slot ${after.target}, not ${foe.name}`);
  await shot(att, label.replace(/\W+/g, '-'));
  // Out of the ring: the duel ends.
  const pf = await foe.probe();
  await place(c, foe, pf.x - 30, pf.z);
  await Promise.all([att, foe].map((p) => p.waitFor('s.social.pk.duelPhase === 0', 15_000)));
  return `monster ${dist(mob, before).toFixed(1)} away (targeted), ${foe.name} ${dist(other, before).toFixed(1)}: ${label} ×${Math.ceil(presses / 6)} → target ${foe.name}, hp ${Math.round(hp0)} → ${Math.round(hp1)}`;
}

export default {
  title:
    'PvP refusals that say where to go, the Hearthmere duel ground (only duels, level 1 welcome, leaving loses), a duel fight in Larkmeadow, then key 1 and the phone Attack button going for the duel opponent over a nearer monster.',
  async run(c) {
    let a;
    let b;
    let k;
    await c.step(
      'Three accounts in Vietnamese in Hearthmere: Aria and Bryn level 30 with gear, Cleo level 1',
      async () => {
        [a, b, k] = await Promise.all([
          c.newPlayer({ name: 'Aria', preset: 'lvl30-geared', locale: 'vi' }),
          c.newPlayer({ name: 'Bryn', preset: 'lvl30-geared', locale: 'vi' }),
          c.newPlayer({ name: 'Cleo', preset: 'fresh', locale: 'vi' }),
        ]);
        await Promise.all(
          [a, b, k].map((p) => p.waitFor("s.zone.key === 'ow:0:0' && s.probe && s.probe.tick > 0", 45_000)),
        );
        // Beside the ground, outside it.
        await place(c, a, GROUND.x + 16, GROUND.z + 2);
        await place(c, b, GROUND.x + 16, GROUND.z + 6);
        await place(c, k, GROUND.x + 19, GROUND.z + 4);
        await seeOther(a, b.character.name);
        await seeOther(b, a.character.name);
        return `levels ${(await a.snap()).hud.level}, ${(await b.snap()).hud.level}, ${(await k.snap()).hud.level}`;
      },
    );

    await c.step(
      'Outside the ground Hearthmere stays safe: a duel and open PK are refused, each line says where to go',
      async ({ shot }) => {
        const them = await seeOther(a, b.character.name);
        await a.send({ kind: 'pvp', op: 1, a: them.slot });
        const safe = await toast(a, 'Sân Tỉ Thí');
        c.assert(safe.includes('Hearthmere'), `the safe-zone line does not name Hearthmere: ${safe}`);
        await shot(a, 'refused-safe-zone');
        c.assert(!(await b.snap()).social.duelOffer, 'B got a duel offer outside the ground');
        // Cleo, level 1, asks for Free-kill.
        await k.send({ kind: 'pvp', op: 0, a: 4 });
        const level = await toast(k, 'cấp 20');
        c.assert(level.includes('Sân Tỉ Thí'), `the level line does not point to the duel ground: ${level}`);
        await shot(k, 'refused-level');
        return `"${safe}" / "${level}"`;
      },
    );

    await c.step(
      'The ground in the world (posts, a chalk circle, a sign) and on the map with its name',
      async ({ shot }) => {
        await place(c, a, GROUND.x + 4, GROUND.z + 14);
        await c.sleep(2500);
        await shot(a, 'ground');
        await a.openPanel('map');
        const canvas = a.page.locator('[data-testid=map-canvas]');
        await canvas.waitFor({ timeout: 10_000 });
        const box = await canvas.boundingBox();
        await a.page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
        for (let i = 0; i < 6; i++) {
          await a.page.mouse.wheel(0, -240);
          await c.sleep(150);
        }
        const row = a.page.locator('[data-testid=map-row]', { hasText: 'Sân Tỉ Thí' });
        c.assert((await row.count()) > 0, 'no "Sân Tỉ Thí" row in the map list');
        await row.first().click();
        await c.sleep(800);
        await shot(a, 'map');
        await a.page.keyboard.press('Escape');
        return 'the map lists Sân Tỉ Thí';
      },
    );

    await c.step('One inside and one outside: refused, both must stand in the ground', async ({ shot }) => {
      await place(c, a, GROUND.x, GROUND.z + 6);
      await place(c, b, GROUND.x, GROUND.z + 13);
      const them = await seeOther(a, b.character.name);
      await a.send({ kind: 'pvp', op: 1, a: them.slot });
      const line = await toast(a, 'Cả hai');
      await shot(a, 'refused-ground');
      return line;
    });

    await c.step(
      'Inside: Aria and Bryn duel and a hit lands; Cleo beside them is never hurt; Bryn walks out and loses',
      async ({ shot }) => {
        await place(c, a, GROUND.x - 1, GROUND.z);
        await place(c, b, GROUND.x + 1, GROUND.z);
        await place(c, k, GROUND.x + 2, GROUND.z + 3);
        const them = await seeOther(a, b.character.name);
        await a.send({ kind: 'pvp', op: 1, a: them.slot });
        await b.waitFor('s.social.duelOffer', 15_000);
        await stores(b, (s) => s.social.answerDuel(true));
        await Promise.all([a, b].map((p) => p.waitFor('s.social.pk.duelPhase === 3', 20_000)));
        const kHp = (await k.snap()).hud.hp;
        const start = await Promise.all([a.snap(), b.snap()]);
        const ob = await seeOther(a, b.character.name);
        const oa = await seeOther(b, a.character.name);
        await Promise.all([a.target(ob.slot), b.target(oa.slot)]);
        // Until the first hit lands, so the duel is still on for the walk out.
        let hurt = '';
        for (let n = 0; n < 40 && !hurt; n++) {
          if (n % 10 === 9) await Promise.all([a.target(ob.slot), b.target(oa.slot)]).catch(() => {});
          await Promise.all([a.cast(n % 2), b.cast(n % 2)]);
          await c.sleep(500);
          const [sa, sb] = await Promise.all([a.snap(), b.snap()]);
          if (sa.hud.hp < start[0].hud.hp) hurt = `Aria ${Math.round(start[0].hud.hp)} → ${Math.round(sa.hud.hp)}`;
          else if (sb.hud.hp < start[1].hud.hp) hurt = `Bryn ${Math.round(start[1].hud.hp)} → ${Math.round(sb.hud.hp)}`;
          if (sa.social.pk.duelPhase === 0) break;
        }
        await shot(a, 'ground-fight');
        c.assert(hurt, 'no duel hit landed inside the ground');
        c.assert((await k.snap()).hud.hp >= kHp, `Cleo was hurt by the duel (${kHp} → ${(await k.snap()).hud.hp})`);
        // Bryn walks out over the chalk line.
        if ((await a.snap()).social.pk.duelPhase !== 0) {
          await b.walkTo(GROUND.x + GROUND.r + 4, GROUND.z, { within: 2 });
          await Promise.all([a, b].map((p) => p.waitFor('s.social.pk.duelPhase === 0', 10_000)));
          const lost = await toast(b, 'thắng');
          await shot(b, 'left-lost');
          return `${hurt}, Cleo untouched; Bryn: "${lost}"`;
        }
        c.gap('Leaving loses', 'the duel ended at 1 hp before Bryn could walk out; the unit test covers it');
        return `${hurt}, Cleo untouched`;
      },
    );

    await c.step('A level 1 hero duels in the ground: it ends at 1 hp, nobody dies', async () => {
      await Promise.all([a, b, k].map((p) => c.debug.op(p.id, 'heal', {})));
      // `heal` gives life back, not mana: Aria drinks a mana potion (the hotbar's F) so her skills cast.
      await a.page.keyboard.press('KeyF');
      await a.waitFor('s.hud.mana >= 40', 10_000);
      await place(c, a, GROUND.x - 1, GROUND.z - 2);
      await place(c, k, GROUND.x + 1, GROUND.z - 2);
      const them = await seeOther(k, a.character.name);
      await k.send({ kind: 'pvp', op: 1, a: them.slot });
      await a.waitFor('s.social.duelOffer', 15_000);
      await stores(a, (s) => s.social.answerDuel(true));
      await Promise.all([a, k].map((p) => p.waitFor('s.social.pk.duelPhase === 3', 20_000)));
      const trace = [];
      for (let n = 0; n < 40; n++) {
        const sk = await k.snap();
        if (sk.social.pk.duelPhase === 0) break;
        // Aim again now and then, in case the target was dropped.
        if (n % 4 === 0) {
          const ok = await seeOther(a, k.character.name);
          await a.target(ok.slot);
        }
        await a.cast(n % 2);
        await c.sleep(500);
        if (n % 8 === 0) {
          const sa = await a.snap();
          trace.push(
            `${n}: Cleo ${Math.round(sk.hud.hp)}, Aria mana ${sa.hud.mana}, aim ${sa.hud.target?.name ?? '-'}`,
          );
        }
      }
      const sk = await k.snap();
      c.assert(sk.social.pk.duelPhase === 0, `the level 1 duel did not end (${trace.join(' | ')})`);
      c.assert(sk.hud.hp >= 1 && !sk.probe.dead, `Cleo died in a duel (hp ${sk.hud.hp})`);
      return `Cleo ends at ${Math.round(sk.hud.hp)} hp`;
    });

    await c.step('Larkmeadow: a waystone refuses with its own line', async ({ shot }) => {
      await Promise.all([a, b].map((p) => c.debug.op(p.id, 'heal', {})));
      // No point given: both land at the zone's waystone.
      await Promise.all([a, b].map((p) => c.debug.op(p.id, 'zone', { zx: 0, zz: -1 })));
      await Promise.all(
        [a, b].map((p) => p.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000)),
      );
      const them = await seeOther(a, b.character.name);
      await a.send({ kind: 'pvp', op: 1, a: them.slot });
      const line = await toast(a, 'Đá Dẫn Đường');
      await shot(a, 'refused-town');
      return line;
    });

    // The fight is Aria against Dex, a level 10 hero (the zone's lowest) with no gear: a geared hero's life pool is
    // 2 000 and more, and a duel between two of them ends in minutes, or not within the flow's limit. Aria's rolled
    // gear hits hard, so this one ends in seconds every time. The fight is as before: the hotbar, to the end of the duel.
    let d;
    await c.step('Out in the open in Larkmeadow, both meet for a duel fight', async ({ shot }) => {
      d = await c.newPlayer({ name: 'Dex', preset: 'ch1-done', locale: 'vi' });
      await c.debug.op(d.id, 'zone', { zx: 0, zz: -1 });
      await d.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000);
      // Away from the waystone and its town, side by side.
      const at = await a.probe();
      await place(c, a, at.x + 60, at.z);
      await place(c, d, at.x + 62, at.z + 1);
      const other = await seeOther(a, d.character.name);
      await seeOther(d, a.character.name);
      await shot(a, 'arena');
      return `${a.character.name} sees ${other.name}`;
    });

    await c.step('A challenges Dex to a duel; Dex sees the offer and accepts; the countdown runs', async ({ shot }) => {
      const them = await seeOther(a, d.character.name);
      await a.send({ kind: 'pvp', op: 1, a: them.slot });
      await d.waitFor('s.social.duelOffer', 15_000);
      await shot(d, 'offer');
      // The page's own answer (the dialog's Accept button calls the same method).
      await stores(d, (s) => s.social.answerDuel(true));
      await Promise.all([a, d].map((p) => p.waitFor('s.social.pk.duelPhase >= 2', 15_000)));
      await shot(a, 'countdown');
      return `phase ${(await a.snap()).social.pk.duelPhase} on both sides`;
    });

    await c.step('Both fight with the hotbar until the duel ends (Aria and Dex)', async ({ shot }) => {
      const aim = async (p, other) => {
        const o = await seeOther(p, other.character.name);
        await p.target(o.slot);
        return o;
      };
      await Promise.all([aim(a, d), aim(d, a)]);
      const start = await Promise.all([a.snap(), d.snap()]);
      const trace = [];
      let low = [start[0].hud.hp, start[1].hud.hp];
      let moved = Date.now();
      let mid = false;
      let n = 0;
      let stalled = false;
      const t0 = Date.now();
      // 150 s: the limit stays, the fight is short now (see Dex above).
      while (Date.now() - t0 < 150_000) {
        const [sa, sb] = await Promise.all([a.snap(), d.snap()]);
        if (sa.social.pk.duelPhase === 0 && sb.social.pk.duelPhase === 0) break;
        if (sa.hud.hp < low[0] || sb.hud.hp < low[1]) {
          low = [Math.min(low[0], sa.hud.hp), Math.min(low[1], sb.hud.hp)];
          moved = Date.now();
        }
        if (n++ % 10 === 0)
          trace.push(`${Math.round((Date.now() - t0) / 1000)}s hp ${Math.round(sa.hud.hp)}/${Math.round(sb.hud.hp)}`);
        // Nobody is hurt any further for 10 s while both are at the brink: the duel clamps a hit to leave 1 hp but
        // ends only at hp <= 1.0, and the clamp truncates (`room as u32`, pvp.rs), so a fractional hp stops above it.
        // The flow ends the duel the other way a duel ends, by stepping out of the ring.
        if (Date.now() - moved > 10_000 && Math.min(sa.hud.hp, sb.hud.hp) <= 40) {
          stalled = true;
          const pb = await d.probe();
          await place(c, d, pb.x + 30, pb.z);
          await a.waitFor('s.social.pk.duelPhase === 0', 10_000);
          break;
        }
        // No damage for 8 s: aim again, in case a target was dropped.
        if (Date.now() - moved > 8_000) {
          await Promise.all([aim(a, d), aim(d, a)]).catch(() => {});
        }
        const slot = n % 2; // the two attacks of the hotbar, so a cooldown never idles both
        await Promise.all([a.cast(slot), d.cast(slot)]);
        if (!mid && Date.now() - t0 > 6_000) {
          await shot(a, 'fight');
          mid = true;
        }
        await c.sleep(500);
      }
      const [sa, sb] = await Promise.all([a.snap(), d.snap()]);
      // The last look counts too: a duel that ends within one poll (a hit that takes the other to 1 hp) is seen only here.
      low = [Math.min(low[0], sa.hud.hp), Math.min(low[1], sb.hud.hp)];
      c.assert(
        sa.social.pk.duelPhase === 0 && sb.social.pk.duelPhase === 0,
        `the duel did not end (phase ${sa.social.pk.duelPhase}); hp ${trace.join(' | ')}`,
      );
      c.assert(
        low[0] < start[0].hud.hp || low[1] < start[1].hud.hp,
        `the duel ended but nobody was hurt (hp ${Math.round(start[0].hud.hp)}/${Math.round(start[1].hud.hp)}; ${trace.join(' | ')}; Aria ${JSON.stringify(await a.probe().then((q) => [q.x, q.z, q.target]))}, Dex ${JSON.stringify(await d.probe().then((q) => [q.x, q.z]))}; toast ${JSON.stringify(sa.hud.toast)} / ${JSON.stringify(sb.hud.toast)})`,
      );
      if (stalled)
        c.gap(
          'Duel ends at 1 hp',
          `the duel stalled with both heroes near 1 hp (${Math.round(sa.hud.hp)} and ${Math.round(sb.hud.hp)}) and ended only when Dex left the ring: pvp.rs clamps a hit with \`room as u32\` (truncating) but ends at \`hp <= 1.0\`, so a fractional hp stops above 1. A finding, not fixed here.`,
        );
      await shot(a, 'after');
      await shot(d, 'after');
      // Dex leaves the field, so the duels by a monster below have it to themselves.
      const gone = await d.probe();
      await place(c, d, gone.x - 300, gone.z);
      await d.close();
      return `${stalled ? 'ended by the ring exit' : 'ended'} after ${Math.round((Date.now() - t0) / 1000)} s; lowest hp Aria ${Math.round(low[0])}, Dex ${Math.round(low[1])}; now ${Math.round(sa.hud.hp)} and ${Math.round(sb.hud.hp)}`;
    });

    await c.step(
      'PC, in a duel by a nearer monster it has targeted: key 1 goes for the opponent, never the monster',
      async ({ shot }) => {
        await a.page.keyboard.press('KeyF');
        await a.waitFor('s.hud.mana >= 40', 10_000);
        return duelByMonster(c, a, b, () => a.page.keyboard.press('1'), 'key 1', shot);
      },
    );

    await c.step(
      'Phone, in a duel by a nearer monster it has targeted: the Attack button goes for the opponent',
      async ({ shot }) => {
        const d = await c.newPlayer({
          name: 'Dara',
          preset: 'lvl30-geared',
          locale: 'vi',
          screen: { width: 844, height: 390, touch: true },
          query: '&touch=1',
        });
        await d.waitFor('s.probe && s.probe.tick > 0', 45_000);
        await c.debug.op(d.id, 'zone', { zx: 0, zz: -1 });
        await d.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000);
        // By Aria, in the field: Bryn's spot is where the duel above sent him, a step out of the ring and a long way
        // off, near the town on this side of the zone (a teleport there lands in the safe zone, which refuses a duel).
        const pa = await a.probe();
        await place(c, d, pa.x + 2, pa.z);
        await place(c, b, pa.x, pa.z + 2);
        await Promise.all([arrive(d, pa), arrive(b, pa)]);
        await seeOther(d, b.character.name);
        c.assert(
          await d.page.evaluate(() => globalThis.document.body.classList.contains('touch')),
          'the phone page is not in touch mode',
        );
        const button = d.page.locator('[data-testid=touch-attack]');
        return duelByMonster(c, d, b, () => button.tap(), 'Attack button', shot);
      },
    );
  },
};
