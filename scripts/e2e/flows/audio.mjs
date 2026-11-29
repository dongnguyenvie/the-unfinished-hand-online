// Sound (docs/audio.md), asserted through `__debug.audio()`: locked until the first click, title music, the sounds of
// walking, sheets, a fight, tonics, level up, night and day, death and travel, the dungeon's scape, the settings
// (kept across a reload, mute, hidden tab), the Vietnamese labels, the six classes' skills, blows, channels and
// resource, and the Tamer's companion. A headless run cannot listen: it checks that a
// sound started voices (`heard`) and that the mix carries a signal (`peak`).
import { untilTrue } from '../lib/page.mjs';
import { sleep } from '../lib/stack.mjs';

const audio = (p, reset = false) => p.dbg((d, r) => d.audio(r), reset);
const clear = (p) => audio(p, true);

/** Waits until every sound of `names` has started a voice since the last `clear`. */
const hear = (p, names, timeoutMs = 20_000) =>
  untilTrue(
    `the sounds ${names.join(', ')}`,
    async () => {
      const { heard } = await audio(p);
      return names.every((n) => heard[n] > 0) ? heard : null;
    },
    { timeoutMs, everyMs: 250 },
  );

const counts = (heard, names) => names.map((n) => `${n}×${heard[n]}`).join(', ');

/** The loudest sample of the mix over the next `ms`. */
async function level(p, ms) {
  await clear(p);
  await sleep(ms);
  return (await audio(p)).peak;
}

const settingsPanel = (p) => p.page.locator('.scrim [data-testid=audio-mute]');

async function openSettings(p) {
  await p.openPanel('settings');
  await settingsPanel(p).waitFor({ timeout: 8000 });
}

/** A monster beside the hero; resolves with its probe row. */
async function spawn(c, p, fields) {
  const before = new Set((await p.probe()).mobs.map((m) => m.slot));
  await c.debug.op(p.id, 'spawn', fields);
  return untilTrue(
    'the spawned monster in view',
    async () => (await p.probe()).mobs.find((m) => m.kind === 'monster' && !before.has(m.slot)) ?? null,
  );
}

/** Casts bar slot `slot` at `mob` until every sound of `names` was heard. */
async function castUntil(c, p, mob, slot, names) {
  await clear(p);
  await untilTrue(
    `the sounds ${names.join(', ')}`,
    async () => {
      await c.debug.op(p.id, 'clearCooldowns');
      await p.target(mob.slot);
      await p.cast(slot);
      const { heard } = await audio(p);
      return names.every((n) => heard[n] > 0);
    },
    { timeoutMs: 40_000, everyMs: 700 },
  );
  return (await audio(p)).heard;
}

/** A hero of `cls` on open ground in god mode, with a sturdy monster beside it. */
async function classHero(c, account, name, cls) {
  const p = await c.newHero(account, { name, cls });
  await c.debug.op(p.id, 'teleport', { x: 90, z: 60 });
  await sleep(1500);
  await c.debug.op(p.id, 'god', { on: true });
  const mob = await spawn(c, p, { monster: 'sproutling', level: 60 });
  return { p, mob };
}

export default {
  title: 'The game sounds: title music, zone events, scapes and the sound settings, read through __debug.audio().',
  async run(c) {
    let a;

    await c.step('The title is silent until the first click, then plays soft music', async ({ shot }) => {
      a = await c.newPlayer({ name: 'Aria', cutscene: 'skip' });
      // A fresh page load: signed in already, so it lands on the title with no gesture yet.
      await a.page.reload({ waitUntil: 'domcontentloaded' });
      await a.page.locator('.mmo-realm-card').first().waitFor({ timeout: 60_000 });
      const before = await audio(a);
      c.assert(before.status === 'locked', `before a click the sound is ${before.status}`);
      c.assert(before.scape === 'title', `title scape is ${before.scape}`);
      await a.page.mouse.click(20, 20);
      await untilTrue('the AudioContext running', async () => (await audio(a)).status === 'running');
      const peak = await level(a, 5000);
      c.assert(peak > 0.002, `the title music is silent (peak ${peak})`);
      await shot(a, 'title');
      return `locked → running, scape title, peak ${peak.toFixed(3)}`;
    });

    await c.step('Entering the game: button clicks, then the town’s scape', async ({ shot }) => {
      await clear(a);
      await a.page.locator('.mmo-realm-card:not([disabled])').first().click();
      await a.page.locator('.hero-play', { hasText: a.character.name }).first().click();
      await a.page.waitForFunction(() => globalThis.__debug.probe().tick > 0, null, { timeout: 60_000 });
      await a.skipCutscene(4000);
      const heard = await hear(a, ['ui:click']);
      await untilTrue('the town scape', async () => (await audio(a)).scape.startsWith('town:'));
      await shot(a, 'town');
      return `${counts(heard, ['ui:click'])}; scape ${(await audio(a)).scape}`;
    });

    await c.step('Walking makes footsteps; a sheet opens and closes with a sound', async () => {
      await clear(a);
      const at = await a.probe();
      await a.moveTo(at.x + 7, at.z + 3);
      const walked = await hear(a, ['step']);
      await sleep(1500);
      await a.page.keyboard.press('c');
      await hear(a, ['ui:open']);
      await a.page.keyboard.press('c');
      const heard = await hear(a, ['ui:open', 'ui:close']);
      return counts({ ...walked, ...heard }, ['step', 'ui:open', 'ui:close']);
    });

    await c.step('A fight: swing or skill, blows, the monster falls', async ({ shot }) => {
      await c.applyPreset(a, 'lvl30-geared');
      await c.debug.op(a.id, 'teleport', { x: 90, z: 60 });
      await sleep(1500);
      await c.debug.op(a.id, 'god', { on: true });
      await clear(a);
      const mob = await spawn(c, a, { monster: 'sproutling', level: 20 });
      await a.target(mob.slot);
      await untilTrue(
        'the monster to die',
        async () => {
          await a.target(mob.slot);
          await a.cast(0);
          return !(await a.probe()).mobs.some((m) => m.slot === mob.slot && m.gen === mob.gen);
        },
        { timeoutMs: 40_000, everyMs: 700 },
      );
      const heard = await hear(a, ['damage', 'monster:died']);
      c.assert(heard.swing > 0 || heard.skill > 0, `no swing or skill sound: ${Object.keys(heard).join(' ')}`);
      await shot(a, 'fight');
      return Object.entries(heard)
        .map(([n, k]) => `${n}×${k}`)
        .join(', ');
    });

    await c.step('A skill, an evade and a tonic each sound', async () => {
      await c.debug.op(a.id, 'clearCooldowns');
      await sleep(900);
      await clear(a);
      await a.cast(1);
      await untilTrue('a skill or swing', async () => {
        const { heard } = await audio(a);
        return heard.swing > 0 || heard.skill > 0;
      });
      await sleep(900);
      await a.page.keyboard.press('Space');
      await hear(a, ['evade']);
      await sleep(900);
      // The resource tonic: the hero is at full life (a full bar refuses a tonic), its resource is not.
      await a.page.keyboard.press('f');
      const heard = await hear(a, ['evade', 'drink', 'heal']);
      return counts(heard, ['evade', 'drink', 'heal']);
    });

    await c.step('Experience from the debug kit levels the hero up, with the fanfare', async () => {
      await c.debug.ops(a.id, [{ op: 'reset' }, { op: 'heal' }, { op: 'god', on: true }]);
      await a.waitFor('s.hud.level === 1', 15_000);
      await a.skipCutscene(2000);
      await clear(a);
      await c.debug.op(a.id, 'addXp', { xp: 2000 });
      const heard = await hear(a, ['levelup', 'levelup:warden']);
      const { level } = (await a.snap()).hud;
      c.assert(level > 1, `still level ${level}`);
      return `level ${level}; ${counts(heard, ['levelup', 'levelup:warden'])}`;
    });

    await c.step('Warden: not enough rage, then a builder, its blow and the rage it gains', async () => {
      // The bar starts empty and drains out of a fight.
      await a.waitFor('s.hud.mana < 20', 40_000);
      await clear(a);
      await c.debug.op(a.id, 'clearCooldowns');
      await a.cast(1);
      await hear(a, ['resource:empty:warden']);
      const mob = await spawn(c, a, { monster: 'sproutling', level: 60 });
      const names = ['swing', 'skill:strike', 'hit:warden', 'resource:gain:warden'];
      const heard = await castUntil(c, a, mob, 0, names);
      return counts(heard, names);
    });

    await c.step('Night falls and day breaks on the zone’s clock', async () => {
      // The room's day is 2 h of wall clock: warp to noon, then to midnight, then to noon again.
      const hour = () => ((Date.now() / 1000) % 7200) / 300;
      const noon = ((12 - hour() + 24) % 24) * 300_000;
      await c.debug.op(a.id, 'warp', { ms: Math.round(noon) });
      await sleep(1500);
      await clear(a);
      await c.debug.op(a.id, 'warp', { ms: 12 * 300_000 });
      await hear(a, ['nightfall']);
      await c.debug.op(a.id, 'warp', { ms: 12 * 300_000 });
      const heard = await hear(a, ['nightfall', 'daybreak']);
      return counts(heard, ['nightfall', 'daybreak']);
    });

    await c.step('Low health beats, death and respawn sound', async ({ shot }) => {
      await c.debug.ops(a.id, [{ op: 'god', on: false }, { op: 'reset' }, { op: 'heal' }]);
      await a.waitFor('s.hud.level === 1', 15_000);
      await sleep(1000);
      await clear(a);
      // Sproutlings wait to be hit (`aggro` 0); these two come for the hero.
      await c.debug.op(a.id, 'spawn', { monster: 'bristlehog', level: 6, count: 3 });
      await c.debug.op(a.id, 'spawn', { monster: 'wisp', level: 6 });
      await hear(a, ['lowhealth'], 60_000);
      await hear(a, ['player:died'], 60_000);
      await shot(a, 'dead');
      // The reset starts the story over, so its opening cutscene may cover the card.
      await a.skipCutscene(2000);
      await a.page.locator('.mmo-death .btn.primary').click();
      const heard = await hear(a, ['lowhealth', 'monster:strike', 'player:died', 'player:respawn']);
      return counts(heard, ['lowhealth', 'monster:strike', 'player:died', 'player:respawn']);
    });

    await c.step('Travel to another zone, then into a dungeon with its darker scape', async ({ shot }) => {
      await c.applyPreset(a, 'lvl30-geared');
      await clear(a);
      await c.debug.op(a.id, 'zone', { zx: 2, zz: -1 });
      await a.waitFor("s.zone.key === 'ow:2:-1' && s.probe && s.probe.tick > 0", 45_000);
      await hear(a, ['travel', 'travel:arrive']);
      await sleep(2500);
      const outside = (await audio(a)).scape;
      await clear(a);
      await c.debug.op(a.id, 'dungeon');
      await a.waitFor("s.zone.key.startsWith('dg:') && s.probe && s.probe.tick > 0", 45_000);
      const heard = await hear(a, ['travel', 'zone:enter']);
      await untilTrue('the dungeon scape', async () => (await audio(a)).scape === 'dg');
      const peak = await level(a, 5000);
      c.assert(peak > 0.002, `the dungeon is silent (peak ${peak})`);
      await shot(a, 'dungeon');
      return `${counts(heard, ['travel', 'zone:enter'])}; scape ${outside} → dg, peak ${peak.toFixed(3)}`;
    });

    await c.step('Settings: levels, mute and a hidden tab', async ({ shot }) => {
      await openSettings(a);
      await a.page.locator('[data-testid=audio-music]').fill('35');
      await a.page.locator('[data-testid=audio-ui]').fill('60');
      await untilTrue('the new levels', async () => {
        const { mix } = await audio(a);
        return mix.music === 35 && mix.ui === 60;
      });
      await shot(a, 'settings');
      await settingsPanel(a).click();
      await sleep(600);
      const muted = await level(a, 2000);
      c.assert((await audio(a)).mix.muted === true, 'mute did not stick');
      c.assert(muted < 0.002 || muted === 0, `muted but the mix peaks at ${muted}`);
      await settingsPanel(a).click();
      // A hidden tab: the page is told so, as a background tab would be.
      await a.page.evaluate(() => {
        Object.defineProperty(globalThis.document, 'hidden', { configurable: true, get: () => true });
        globalThis.document.dispatchEvent(new Event('visibilitychange'));
      });
      await clear(a);
      await a.page.locator('[data-testid=audio-mute]').evaluate((el) => el.click());
      await a.page.locator('[data-testid=audio-mute]').evaluate((el) => el.click());
      const hidden = await audio(a);
      c.assert(
        hidden.events.length > 0 && hidden.events.every((e) => e.voices === -1),
        `a hidden tab still sounds: ${JSON.stringify(hidden.events)}`,
      );
      await a.page.evaluate(() => {
        delete globalThis.document.hidden;
        globalThis.document.dispatchEvent(new Event('visibilitychange'));
      });
      return 'music 35%, interface 60%; muted is silent; a hidden tab drops every sound';
    });

    await c.step('A reload keeps the settings; the labels in Vietnamese', async ({ shot }) => {
      await a.page.reload({ waitUntil: 'domcontentloaded' });
      await a.page.locator('.mmo-realm-card').first().waitFor({ timeout: 60_000 });
      const { mix } = await audio(a);
      c.assert(mix.music === 35 && mix.ui === 60 && !mix.muted, `after a reload: ${JSON.stringify(mix)}`);
      // `?lang=` rather than the chip: the runner puts its own language back into storage on every load.
      const url = new URL(c.stack.pageUrl());
      url.searchParams.set('lang', 'vi');
      await a.page.goto(url.href, { waitUntil: 'domcontentloaded' });
      await a.page.locator('.mmo-realm-card').first().waitFor({ timeout: 60_000 });
      await openSettings(a);
      await a.page.getByText('Âm lượng chung').waitFor({ timeout: 8000 });
      await a.page.locator('[data-testid=audio-ui]').scrollIntoViewIfNeeded();
      await shot(a, 'settings-vi');
      return 'music 35, interface 60 after the reload; Vietnamese labels';
    });

    await c.step('A caster’s bolt plays its behaviour’s sound, not a swing', async ({ shot }) => {
      // An account has one hero in the world at a time.
      await a.close();
      const ember = await c.newHero(a, { name: 'Ember', cls: 'emberwright' });
      await c.debug.op(ember.id, 'teleport', { x: 90, z: 60 });
      await sleep(1500);
      await c.debug.op(ember.id, 'god', { on: true });
      const mob = await spawn(c, ember, { monster: 'sproutling', level: 5 });
      await clear(ember);
      await untilTrue(
        'the skill sound',
        async () => {
          await ember.target(mob.slot);
          await ember.cast(0);
          return (await audio(ember)).heard.skill > 0;
        },
        { timeoutMs: 30_000, everyMs: 700 },
      );
      const { heard } = await audio(ember);
      c.assert(!heard.swing, `a caster swung: ${JSON.stringify(heard)}`);
      await shot(ember, 'bolt');
      await ember.close();
      return counts(heard, ['skill']);
    });

    await c.step('Emberwright: its blow, mana run dry, then full again', async () => {
      const { p, mob } = await classHero(c, a, 'Wright', 'emberwright');
      const first = await castUntil(c, p, mob, 0, ['skill:spark', 'hit:emberwright']);
      // `emberbolt` over and over spends faster than the mana comes back. A builder gains once the bar has room.
      await castUntil(c, p, mob, 1, ['resource:empty:emberwright']);
      const gain = await castUntil(c, p, mob, 0, ['resource:gain:emberwright']);
      await clear(p);
      const full = await hear(p, ['resource:full:emberwright'], 40_000);
      await p.close();
      const rest = { ...gain, ...full };
      return `${counts(first, ['skill:spark', 'hit:emberwright'])}; empty, then ${counts(rest, ['resource:gain:emberwright', 'resource:full:emberwright'])}`;
    });

    await c.step('Strider: arrows and their blows', async () => {
      const { p, mob } = await classHero(c, a, 'Rider', 'strider');
      await castUntil(c, p, mob, 0, ['skill:quickshot', 'hit:strider']);
      const heard = await castUntil(c, p, mob, 1, ['skill:arrowfan']);
      await p.close();
      return counts(heard, ['skill:arrowfan']);
    });

    await c.step('Cyborg and Glossator: their blows and a channelled beam', async () => {
      await c.debug.unlock(a.account.email, 'cyborg');
      const lines = [];
      for (const [name, cls, builder, beam] of [
        ['Borg', 'cyborg', 'pulselaser', 'attentionbeam'],
        ['Gloss', 'glossator', 'inkflick', 'strikethrough'],
      ]) {
        const { p, mob } = await classHero(c, a, name, cls);
        await castUntil(c, p, mob, 0, [`skill:${builder}`, `hit:${cls}`]);
        const names = [`skill:${beam}`, `channel:${cls}`];
        const heard = await castUntil(c, p, mob, 1, names);
        await p.close();
        lines.push(counts(heard, names));
      }
      return lines.join('; ');
    });

    await c.step('Tamer: a companion is sketched, attacks, is hurt and is ordered', async ({ shot }) => {
      const p = await c.newHero(a, { name: 'Tamsin', cls: 'tamer' });
      await c.debug.op(p.id, 'teleport', { x: 90, z: 60 });
      await sleep(1500);
      await c.debug.op(p.id, 'god', { on: true });
      await clear(p);
      await p.cast(1);
      await hear(p, ['skill:sketch_mastiff', 'pet:summon']);
      const mob = await spawn(c, p, { monster: 'bristlehog', level: 12 });
      const names = ['hit:tamer', 'pet:attack', 'pet:hurt'];
      await clear(p);
      await untilTrue(
        'the companion to fight',
        async () => {
          const mobs = (await p.probe()).mobs;
          const foe = mobs.find((m) => m.slot === mob.slot && m.kind === 'monster') ?? null;
          if (!foe) await c.debug.op(p.id, 'spawn', { monster: 'bristlehog', level: 12 });
          await p.target('nearest');
          await p.cast(0);
          const { heard } = await audio(p);
          return names.every((n) => heard[n] > 0);
        },
        { timeoutMs: 60_000, everyMs: 700 },
      );
      const fought = (await audio(p)).heard;
      await shot(p, 'companion');
      await clear(p);
      await p.page.locator('[data-order=guard]').click();
      const heard = await hear(p, ['pet:command']);
      await p.close();
      return counts({ ...fought, ...heard }, [...names, 'pet:command']);
    });
  },
};
