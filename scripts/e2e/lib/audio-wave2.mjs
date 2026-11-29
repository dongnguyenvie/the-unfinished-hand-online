// The audio flow's second part (docs/audio.md): monster families and bosses, quests, dialogue and cutscenes, the
// dungeon, rift and world boss, duels and PK, the market and the mail. A sound that depends on chance (a monster's
// timing, a drop) is a gap when it does not come, not a failure.
import { audio, clear, counts, hear, spawn } from './audio.mjs';
import { seeOther, stores, untilTrue } from './page.mjs';
import { sleep } from './stack.mjs';
import { Story } from './story.mjs';

const FAMILIES = [
  ['scrawlhorn', 'scrawlhorn'],
  ['wickmoth', 'wickmoth'],
  ['needlewife', 'needlewife'],
  ['rubworm', 'rubworm'],
  ['midge', 'inkmidge'],
  ['mantlet', 'mantlet'],
];
const FREE_KILL = 4;

const alive = async (p, mob) => (await p.probe()).mobs.some((m) => m.slot === mob.slot && m.gen === mob.gen);

/**
 * The hotbar's two first skills turn about: the sim keeps one cast a tick, so both at once would drop the basic attack
 * whenever the second cannot be paid for.
 */
const attacker = (p) => {
  let n = 0;
  return () => p.cast(n++ % 3 === 2 ? 1 : 0);
};

/** Attacks `mob` until it is gone. */
async function kill(p, mob, timeoutMs = 60_000) {
  const attack = attacker(p);
  await untilTrue(
    `${mob.name || 'the monster'} to die`,
    async () => {
      await p.target(mob.slot).catch(() => {});
      await attack();
      return !(await alive(p, mob));
    },
    { timeoutMs, everyMs: 600 },
  );
}

/** Waits for sounds that chance decides: the ones that did not come are noted, and the rest returned. */
async function hope(c, p, what, names, timeoutMs = 30_000) {
  const heard = await hear(p, names, timeoutMs).catch(async () => (await audio(p)).heard);
  const missing = names.filter((n) => !heard[n]);
  if (missing.length) c.gap(what, `not heard in ${timeoutMs / 1000} s: ${missing.join(', ')}`);
  return heard;
}

const inZone = (p, prefix) => p.waitFor(`s.zone.key.startsWith('${prefix}') && s.probe && s.probe.tick > 0`, 45_000);

export async function wave2(c) {
  let k; // the fighter
  await c.step('The six monster families each have their own aggro, attack and death', async ({ shot }) => {
    k = await c.newPlayer({ name: 'Kite', preset: 'lvl30-geared' });
    await c.debug.op(k.id, 'teleport', { x: 90, z: 60 });
    await sleep(1500);
    const out = [];
    for (const [family, monster] of FAMILIES) {
      await c.debug.ops(k.id, [{ op: 'heal' }, { op: 'clearCooldowns' }]);
      await clear(k);
      // Elite, so that it lives to strike back.
      const mob = await spawn(c, k, { monster, level: 20, rank: 1 });
      await hear(k, [`${family}:aggro`, `${family}:attack`], 40_000);
      if (family === 'mantlet') await shot(k, 'family');
      await kill(k, mob, 90_000);
      const heard = await hear(k, [`${family}:aggro`, `${family}:attack`, `${family}:death`]);
      out.push(counts(heard, [`${family}:aggro`, `${family}:attack`, `${family}:death`]));
    }
    return out.join('; ');
  });

  await c.step('Other monsters: specials, shots, clouds, charges, slams and a shield', async () => {
    await c.debug.ops(k.id, [
      { op: 'teleport', x: 130, z: 60 },
      { op: 'god', on: true },
    ]);
    await sleep(2000);
    await clear(k);
    const mobs = [];
    for (const monster of ['wisp', 'puffcap', 'bristlehog', 'cragling', 'shellsnap'])
      mobs.push(await spawn(c, k, { monster, level: 30, rank: 1 }));
    await hear(k, ['monster:alert', 'monster:special'], 40_000);
    const names = ['monster:shot', 'hazard:cloud', 'charge:dust', 'slam'];
    await hope(c, k, 'Monster special sounds', names, 45_000);
    // Blows on the shellsnap while its guard is up.
    const snap = mobs[mobs.length - 1];
    await untilTrue(
      'a blow on a guard',
      async () => {
        if (await alive(k, snap)) {
          await k.target(snap.slot).catch(() => {});
          await k.cast(0);
        } else return true;
        return (await audio(k)).heard.guard > 0;
      },
      { timeoutMs: 30_000, everyMs: 600 },
    ).catch(() => {});
    // God mode holds a shield up that no shot gets through: a wisp's lands once it is off.
    await c.debug.ops(k.id, [{ op: 'god', on: false }, { op: 'heal' }]);
    await spawn(c, k, { monster: 'wisp', level: 20 });
    const heard = await hope(c, k, 'A shot landing and a blow on a shield', ['shot:hit', 'guard'], 25_000);
    await c.debug.op(k.id, 'heal');
    return counts(heard, ['monster:alert', 'monster:special', ...names, 'shot:hit', 'guard']);
  });

  await c.step('A boss: spawn, war cry, its theme, attacks, phases and its fall', async ({ shot }) => {
    await c.applyPreset(k, 'lvl60-tier3');
    await c.debug.ops(k.id, [
      { op: 'teleport', x: 60, z: 110 },
      { op: 'god', on: true },
    ]);
    await sleep(2500);
    await clear(k);
    const hog = await spawn(c, k, { monster: 'old_hog', rank: 2, level: 1 });
    await k.target(hog.slot).catch(() => {});
    await hear(k, ['boss:spawn', 'boss:aggro', 'boss:attack'], 40_000);
    await untilTrue('the open-air boss theme', async () => (await audio(k)).scape === 'boss:world');
    await shot(k, 'boss');
    await kill(k, hog, 150_000);
    const names = ['boss:spawn', 'boss:aggro', 'boss:attack', 'boss:phase', 'boss:death', 'worldboss:slain'];
    const heard = await hear(k, names);
    await untilTrue('the land’s scape again', async () => !(await audio(k)).scape.startsWith('boss'));
    return `${counts(heard, names)}; scape boss:world → ${(await audio(k)).scape}`;
  });

  await c.step('A dungeon boss has the indoor theme and clears the dungeon; great drops', async ({ shot }) => {
    await c.debug.op(k.id, 'zone', { zx: 2, zz: -1 });
    await k.waitFor("s.zone.key === 'ow:2:-1' && s.probe && s.probe.tick > 0", 45_000);
    await sleep(1500);
    await c.debug.op(k.id, 'dungeon');
    await inZone(k, 'dg:');
    await sleep(2000);
    await c.debug.op(k.id, 'god', { on: true });
    await clear(k);
    let mob = await spawn(c, k, { monster: 'sproutling', rank: 2, level: 10 });
    await k.target(mob.slot).catch(() => {});
    await k.cast(0);
    await untilTrue('the indoor boss theme', async () => (await audio(k)).scape === 'boss', {
      timeoutMs: 20_000,
      everyMs: 200,
    });
    await shot(k, 'dungeon-boss');
    // The world tier's monsters are tough: the first guardian gets all the time it needs.
    await kill(k, mob, 150_000);
    const heard = await hear(k, ['boss:aggro', 'boss:death', 'dungeon:cleared']);
    // A legendary or unique drop is chance: more guardians, until one comes.
    const great = (h) => h['item:legendary'] > 0 || h['item:unique'] > 0;
    let kills = 1;
    for (; kills < 10 && !great((await audio(k)).heard); kills++) {
      mob = await spawn(c, k, { monster: 'sproutling', rank: 2, level: 10 });
      // A bonus hunt: a guardian that will not fall ends it, not the flow.
      if (
        !(await kill(k, mob, 30_000).then(
          () => true,
          () => false,
        ))
      )
        break;
      await sleep(600);
    }
    const all = (await audio(k)).heard;
    if (!great(all)) c.gap('A legendary drop', `none from ${kills} bosses (chance)`);
    return `${counts(heard, ['boss:aggro', 'boss:death', 'dungeon:cleared'])}; ${counts(all, ['item:legendary', 'item:unique'])} after ${kills} bosses`;
  });

  await c.step('A rift opens with its own rush and pulse', async () => {
    await c.debug.op(k.id, 'exitZone');
    await inZone(k, 'ow:');
    await c.debug.ops(k.id, [{ op: 'zone', zx: 0, zz: 0 }]);
    await k.waitFor("s.zone.key === 'ow:0:0' && s.probe && s.probe.tick > 0", 45_000);
    await c.debug.op(k.id, 'setKeystone', { level: 3 });
    await k.waitFor('s.endgame && s.endgame.tierOpen >= 3', 15_000);
    await clear(k);
    await k.openPanel('rift');
    await stores(k, (s) => s.endgame.openRift(true));
    await inZone(k, 'rf:');
    const heard = await hear(k, ['rift:enter']);
    await untilTrue('the rift scape', async () => (await audio(k)).scape === 'rf');
    await c.debug.op(k.id, 'exitZone');
    return `${counts(heard, ['rift:enter'])}; scape rf`;
  });
  await k.close();

  let n; // the newcomer
  await c.step('A new hero: the cutscene’s stings and a line of dialogue', async ({ shot }) => {
    n = await c.newPlayer({ name: 'Cael', cutscene: 'keep' });
    await n.page.locator('[data-testid=cutscene]').waitFor({ timeout: 20_000 });
    await hear(n, ['cutscene:start']);
    await shot(n, 'cutscene');
    await n.page.keyboard.press('Space');
    await hear(n, ['cutscene:beat']);
    await n.skipCutscene();
    await hear(n, ['cutscene:end']);
    const story = new Story(c, n, ['m1_02_swept_step']);
    await story.talk('bram');
    const heard = await hear(n, ['cutscene:start', 'cutscene:beat', 'cutscene:end', 'dialog:blip']);
    return counts(heard, ['cutscene:start', 'cutscene:beat', 'cutscene:end', 'dialog:blip']);
  });

  await c.step('A quest accepted at its giver, played through and completed', async ({ shot }) => {
    await n.skipCutscene(1000);
    await c.debug.op(n.id, 'setQuest', { quest: 'm1_01_wet_ink', state: 'done' });
    await sleep(800);
    await clear(n);
    const story = new Story(c, n, ['m1_02_swept_step']);
    await story.talk('grisaille', 'm1_02_swept_step');
    await hear(n, ['quest:accept']);
    await shot(n, 'quest');
    // Played through the real UI, so every quest event is one a player would get.
    await story.play('m1_02_swept_step');
    const heard = await hear(n, ['quest:accept', 'quest:complete']);
    await n.skipCutscene(1000);
    return counts(heard, ['quest:accept', 'quest:progress', 'quest:step', 'quest:ready', 'quest:complete']);
  });

  await c.step('A refused PK switch is denied', async () => {
    await sleep(1000);
    await clear(n);
    // Below level 20 no combat mode.
    await n.send({ kind: 'pvp', op: 0, a: FREE_KILL });
    const heard = await hear(n, ['deny']);
    await n.close();
    return counts(heard, ['deny']);
  });

  let a;
  let b;
  await c.step('A duel: the invite, the countdown, the start and the end', async ({ shot }) => {
    // Dara outclasses Emil, so that the PK step's fight is short.
    [a, b] = await Promise.all([c.newPlayer({ name: 'Dara', preset: 'lvl30-geared' }), c.newPlayer({ name: 'Emil' })]);
    // Not the level 60 preset: its world tier would put Dara in another channel.
    await c.debug.op(a.id, 'setLevel', { level: 60 });
    await a.waitFor('s.hud.level === 60', 15_000);
    await c.debug.ops(b.id, [
      { op: 'setLevel', level: 30 },
      { op: 'setGold', gold: 1000 },
    ]);
    await b.waitFor('s.hud.level === 30', 15_000);
    // Larkmeadow: players may fight there.
    await Promise.all([a, b].map((p) => c.debug.op(p.id, 'zone', { zx: 0, zz: -1, x: 0, z: 0 })));
    await Promise.all([a, b].map((p) => p.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000)));
    const them = await seeOther(a, b.character.name);
    await seeOther(b, a.character.name);
    await Promise.all([clear(a), clear(b)]);
    await a.send({ kind: 'pvp', op: 1, a: them.slot });
    await hear(b, ['duel:invite']);
    await b.waitFor('s.social.duelOffer', 15_000);
    await stores(b, (s) => s.social.answerDuel(true));
    await Promise.all([a, b].map((p) => hear(p, ['duel:countdown', 'duel:fight'])));
    await shot(a, 'duel');
    const at = await b.probe();
    await c.debug.op(b.id, 'teleport', { x: Math.round(at.x) + 30, z: Math.round(at.z) });
    const won = await hear(a, ['duel:won']);
    const lost = await hear(b, ['duel:invite', 'duel:lost']);
    return `A ${counts(won, ['duel:countdown', 'duel:fight', 'duel:won'])}; B ${counts(lost, ['duel:invite', 'duel:lost'])}`;
  });

  await c.step('PK: the channel, the flag, the orange and red name, a murder and a vendetta', async ({ shot }) => {
    const at = await a.probe();
    await c.debug.op(b.id, 'teleport', { x: Math.round(at.x) + 1, z: Math.round(at.z) });
    await sleep(1500);
    await Promise.all([clear(a), clear(b)]);
    await seeOther(a, b.character.name);
    await b.send({ kind: 'pvp', op: 4, a: (await seeOther(b, a.character.name)).slot });
    await hope(c, a, 'A vendetta declared on us', ['pk:vendetta'], 8000);
    await a.send({ kind: 'pvp', op: 0, a: FREE_KILL });
    await hear(a, ['pk:channel']);
    await hear(a, ['pk:flag', 'pk:aggressor'], 25_000);
    let hp = 0;
    await untilTrue(
      'B to fall',
      async () => {
        const [me, them] = await Promise.all([a.probe(), seeOther(a, b.character.name)]);
        // A swing reaches little further than an arm: stay on top of them.
        if (Math.hypot(them.x - me.x, them.z - me.z) > 1.2) await a.moveTo(them.x, them.z);
        // A player is not a target the client keeps: the basic attack is aimed at where they stand.
        await a.send({ kind: 'cast', slot: 0, target: 0xffff, generation: 0, hasPoint: true, x: them.x, z: them.z });
        const s = await b.snap();
        hp = s.hud.hp;
        return s.probe.dead;
      },
      { timeoutMs: 150_000, everyMs: 600 },
    ).catch((e) => {
      throw new Error(`${e.message}; B at ${hp} hp`, { cause: e });
    });
    const killer = await hear(a, ['pk:channel', 'pk:flag', 'pk:aggressor', 'pk:murder', 'pk:red']);
    const victim = await hear(b, ['pk:slain', 'player:died']);
    await shot(a, 'red-name');
    await Promise.all([a.close(), b.close()]);
    return `killer ${counts(killer, ['pk:channel', 'pk:flag', 'pk:aggressor', 'pk:murder', 'pk:red', 'pk:vendetta'])}; victim ${counts(victim, ['pk:slain'])}`;
  });

  await c.step('The market: a listing, a sale, the mail arriving and taken', async ({ shot }) => {
    const [s, t] = await Promise.all([c.newPlayer({ name: 'Sela' }), c.newPlayer({ name: 'Tomo' })]);
    await c.debug.op(s.id, 'giveItem', { base: 'axe', ilvl: 5, rarity: 2 });
    await c.debug.op(t.id, 'setGold', { gold: 1000 });
    await s.waitFor('s.economy && s.economy.bag >= 1', 10_000);
    await t.waitFor('s.hud.gold >= 1000', 10_000);
    const toClerk = async (p) => {
      const clerk = (await p.probe()).npcs.find((x) => x.key === 'rowan');
      await p.walkTo(clerk.x, clerk.z, { within: 2 });
      await p.talk('rowan');
      await p.waitFor("s.panels.includes('market')", 5000);
    };
    await toClerk(s);
    await clear(s);
    await stores(s, ({ economy: e }) => {
      e.price.value = '137';
      e.list(e.bag.value.findIndex(Boolean));
    });
    await hear(s, ['market:list']);
    await toClerk(t);
    await untilTrue(
      'the listing',
      async () => {
        await stores(t, ({ economy: e }) => e.loadMarket());
        return stores(t, ({ economy: e }) => e.listings.value.some((l) => l.price === 137));
      },
      { timeoutMs: 60_000, everyMs: 2000 },
    );
    await clear(t);
    await stores(t, ({ economy: e }) => e.buy(e.listings.value.find((l) => l.price === 137)));
    await hear(t, ['market:buy']);
    await hear(t, ['mail:arrive'], 60_000);
    await hear(s, ['market:sale'], 60_000);
    await shot(s, 'sale');
    await untilTrue(
      'the sale mail',
      async () => {
        await stores(s, ({ economy: e }) => e.loadMail());
        return stores(s, ({ economy: e }) => e.mail.value.some((m) => m.gold > 0));
      },
      { timeoutMs: 30_000, everyMs: 2000 },
    );
    await stores(s, ({ economy: e }) => e.claim(e.mail.value.find((m) => m.gold > 0)));
    const seller = await hear(s, ['market:list', 'market:sale', 'mail:take']);
    const buyer = await hear(t, ['market:buy', 'mail:arrive']);
    await Promise.all([s.close(), t.close()]);
    return `seller ${counts(seller, ['market:list', 'market:sale', 'mail:take'])}; buyer ${counts(buyer, ['market:buy', 'mail:arrive'])}`;
  });

  await c.step('The first part’s other rows: vendor coins, a new land and a site', async () => {
    // The preset's chapter opens larkmeadow.
    const f = await c.newPlayer({ name: 'Fenn', preset: 'lvl30-geared' });
    await c.debug.op(f.id, 'giveItem', { base: 'axe', ilvl: 5, rarity: 2 });
    await f.waitFor('s.economy && s.economy.bag >= 1', 10_000);

    // The smith buys the axe.
    const smith = (await f.probe()).npcs.find((x) => x.key === 'tamsin');
    await f.walkTo(smith.x, smith.z, { within: 2 });
    const bag = await stores(f, ({ economy: e }) => e.bag.value.findIndex(Boolean));
    await clear(f);
    await f.send({ kind: 'vendor', npc: smith.slot, op: 1, a: bag });
    const sold = await hear(f, ['trade']);

    // A new land on arrival in larkmeadow; then out of The Lea (its centre) and back in. `attune` is not asserted: the
    // flow has not made it sound, nor the lost satchel's `recovered`.
    await clear(f);
    await c.debug.op(f.id, 'zone', { zx: 0, zz: -1 });
    await f.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000);
    const land = await hear(f, ['land', 'found']);
    await sleep(2500);
    await c.debug.op(f.id, 'teleport', { x: 150, z: -900 });
    await sleep(2500);
    await clear(f);
    await c.debug.op(f.id, 'teleport', { x: 0, z: -1024 });
    const arrived = await hear(f, ['site:enter']);

    await f.close();
    const all = { ...sold, ...land, ...arrived };
    return counts(all, ['trade', 'land', 'found', 'site:enter']);
  });

  await c.step('The world boss: the warning horn, the event, its cue and its theme', async ({ shot }) => {
    // Level 60 in tier I gear: the level 60 preset's world tier would make the boss tougher.
    const w = await c.newPlayer({ name: 'Wren', preset: 'lvl30-geared' });
    await c.debug.op(w.id, 'setLevel', { level: 60 });
    await w.waitFor('s.hud.level === 60', 15_000);
    await c.debug.op(w.id, 'zone', { zx: 0, zz: -1, x: 0, z: 0 });
    await w.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000);
    // `the_inkwell`: every 240 min from minute 120 of the unix clock, warned 20 min ahead (world-boss flow).
    const PERIOD = 240 * 60_000;
    const WARN = 20 * 60_000;
    const now = Date.now();
    let start = now - (now % PERIOD) + 120 * 60_000;
    if (start - WARN < now) start += PERIOD;
    await clear(w);
    await c.debug.op(w.id, 'warp', { ms: start - WARN + 5000 - now });
    await hear(w, ['worldboss:warn'], 30_000);
    await c.debug.ops(w.id, [
      { op: 'teleportArea', area: 'spill_basin' },
      { op: 'god', on: true },
    ]);
    await sleep(1500);
    await c.debug.op(w.id, 'warp', { ms: WARN });
    const boss = await untilTrue(
      'the event boss in view',
      async () => (await w.probe()).mobs.find((m) => m.archetype === 'inkwell') ?? null,
      { timeoutMs: 30_000 },
    );
    await w.target(boss.slot).catch(() => {});
    await w.cast(0);
    await untilTrue('the world boss theme', async () => (await audio(w)).scape === 'boss:world');
    await hear(w, ['worldboss:warn', 'boss:aggro']);
    await shot(w, 'world-boss');
    const rise = ['boss:spawn', 'event:start', 'cue:inkwell_theme'];
    await hear(w, rise, 10_000);
    // One hero may not outlast the event boss: its fall is best effort (a boss's fall is asserted above).
    await kill(w, boss, 180_000).catch(() => {});
    const end = ['boss:death', 'worldboss:slain', 'event:won'];
    const heard = await hope(c, w, 'The world boss’s fall', end, 15_000);
    return counts(heard, ['worldboss:warn', 'boss:aggro', ...rise, ...end]);
  });
}
