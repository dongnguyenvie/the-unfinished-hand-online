// What a class video's scenes play with (flows/class-video.mjs, scenes/<class>.mjs): a level 60 hero in a window that
// records at 1920x900, the HUD cut down to the status bars and the skill bar, foes placed round the hero, skills cast
// by their content key, and the marks the cut reads: where a part begins and ends, which stretch is dropped, when a
// caption's beat starts and where a still looks. The debug kit only sets the stage (build, gear, spawns, cooldowns,
// healing, the camera and the hour); every blow is the game's own.
import { Account } from '../api.mjs';
import { spawn } from '../audio.mjs';
import { launchBrowser, Player } from '../browser.mjs';
import { skillRows } from '../class-flow.mjs';
import { seeOther, stores, untilTrue } from '../page.mjs';
import { audioTapScript } from '../recorder.mjs';
import { sleep } from '../stack.mjs';

/** The recorded picture: 1920x900 (the 180 px above it are the caption band), the page laid out at 1280x600. */
export const PICTURE = { width: 1920, height: 900, scale: 1.5 };
/** A window whose page is 1280x600 (headless Chrome's own bar takes 87 px of it). */
const WINDOW = { width: 1280, height: 687 };
/** What the kit's presets dress a hero in. */
const GEAR = ['sword', 'shield', 'hood', 'plating', 'gloves', 'breeches', 'boots', 'amulet', 'ring'];
/** The Tamer's companions: the page lists them among the monsters. */
const PETS = new Set(['blotmastiff', 'quillfinch', 'hatchbeetle', 'smudgemoth']);
const hostile = (m) => m.kind === 'monster' && !PETS.has(m.archetype);

/** Everything but the status bars (without the gold) and the skill bar. */
const HIDE_CSS = `#chat,#log,.chat-preview,#compass,#tracker,#social-bar,#economy-bar,#pk-timer,#menu,#guide,#guide-arrow,
#prompt,#toast,#toast-top,#party,#target,#ink-flood,#ink-chest,#pets>.mmo-member,#pets .mmo-pet-orders,#pets:not(:has(.mmo-pet-stance)),#status .coin,
.np.loot{display:none!important}`;
const BARE_CSS = `#app,#floaters,#toast-top{visibility:hidden!important}#plates{visibility:hidden!important}`;

export const launchVideoBrowser = ({ headed = false } = {}) =>
  launchBrowser({
    headed,
    args: [
      `--force-device-scale-factor=${PICTURE.scale}`,
      `--window-size=${WINDOW.width},${WINDOW.height}`,
      '--autoplay-policy=no-user-gesture-required',
    ],
  });

/** A new account with one hero called `name`, its page in Vietnamese with the sound tapped, in the zone. */
export async function videoHero(c, browser, { cls, name }) {
  const email = `e2e-${c.suffix}-video-${cls}-${Date.now().toString(36)}@example.test`;
  const account = await new Account(c.stack.apiBase, email, 'vi').signIn(c.debug);
  const character = await account.createCharacter({ name, cls });
  const p = new Player({
    browser,
    stack: c.stack,
    account,
    character,
    report: c.report,
    name: cls,
    locale: 'vi',
    screen: { window: true },
    init: [audioTapScript],
  });
  await p.open();
  c.players.push(p);
  await p.enterGame();
  await p.skipCutscene(8000);
  const size = await p.page.evaluate(() => [
    globalThis.innerWidth,
    globalThis.innerHeight,
    globalThis.devicePixelRatio,
  ]);
  c.assert(
    size[0] * size[2] === PICTURE.width && size[1] * size[2] === PICTURE.height,
    `the page is ${size[0]}x${size[1]} at ${size[2]}, not ${PICTURE.width}x${PICTURE.height}`,
  );
  return p;
}

/**
 * The kit of one hero. `rec` is the recorder; marks go into its running clip. `scene` is the clip's list of what the
 * cut needs besides the marks: `beats`, `stills` and `skips`.
 */
export function sceneKit(c, p, rec, { cls }) {
  const { row, node } = skillRows(cls);
  const at = { x: 0, z: 0 };
  let scene = null;
  let watching = null;

  const css = (id, text) =>
    p.page.evaluate(
      ({ id, text }) => {
        const doc = globalThis.document;
        doc.getElementById(id)?.remove();
        if (!text) return;
        const el = doc.createElement('style');
        el.id = id;
        el.textContent = text;
        doc.head.append(el);
      },
      { id, text },
    );

  const k = {
    p,
    row,
    at,
    sleep,
    /** Seconds into the running clip. */
    now: () => (Date.now() - rec.active.clip.t0) / 1000,

    // ---- Stage -------------------------------------------------------------------------------------------------
    /** Graphics at full, noon-bright, and the HUD cut down. */
    async dress(hour = 13) {
      await p.dbg((d, h) => {
        d.pinHour(h);
        d.graphics('high');
        d.pinScale(1, 'high', 1.5);
        d.frameRate(60);
        d.minimap(false);
      }, hour);
      await css('video-hud', HIDE_CSS);
    },
    /** The whole HUD and the name plates away (the opening and the end card), or back. */
    bare: (on) => css('video-bare', on ? BARE_CSS : ''),
    camera: (pitch, distance, yaw) => p.dbg((d, a) => d.camera(a[0], a[1], a[2]), [pitch, distance, yaw]),
    /** Turns and draws the camera from one place to another over `ms`, in the page, every frame; not awaited. */
    glide: (from, to, ms) =>
      p.page.evaluate(
        ({ from, to, ms }) => {
          const t0 = performance.now();
          const mine = (globalThis.__videoGlide = (globalThis.__videoGlide ?? 0) + 1);
          const step = () => {
            if (globalThis.__videoGlide !== mine) return;
            const k = Math.min(1, (performance.now() - t0) / ms);
            const e = k * k * (3 - 2 * k);
            globalThis.__debug.camera(...from.map((v, i) => v + (to[i] - v) * e));
            if (k < 1) globalThis.requestAnimationFrame(step);
          };
          step();
        },
        { from, to, ms },
      ),
    /**
     * A level 60 hero of the debug kit's build `name`, in gear of item level `ilvl` and `rarity`: the presets' epic gear
     * of level 60 fells a foe in a blow or two, before a branch has shown anything.
     */
    async build(name, { ilvl = 30, rarity = 1 } = {}) {
      await c.debug.ops(p.id, [
        { op: 'reset' },
        { op: 'setLevel', level: 60 },
        // For the sage's price of a rank taken back (`swap`).
        { op: 'setGold', gold: 50000 },
        ...['first_term_done', 'chapter_2', 'chapter_3'].map((flag) => ({ op: 'setFlag', flag, on: true })),
        ...(ilvl ? GEAR.map((base) => ({ op: 'giveItem', base, ilvl, rarity, equip: true })) : []),
        { op: 'build', build: name },
        { op: 'heal' },
      ]);
      await p.waitFor('s.hud.level === 60', 15_000);
      // A hero reset to its first day is shown the opening again.
      await p.skipCutscene(4000);
      await sleep(800);
    },
    /** In town before the sage, who takes ranks back. */
    async sage() {
      await k.travel();
      await c.debug.op(p.id, 'teleport', { x: 0, z: 0 });
      const sage = await untilTrue('the sage in view', async () =>
        (await p.probe()).npcs.find((n) => n.key === 'alder'),
      );
      await c.debug.op(p.id, 'teleport', { x: sage.x + 1, z: sage.z + 1 });
      await sleep(1500);
      await p.talk('alder');
      await untilTrue('the sage to listen', () => stores(p, (s) => s.economy.sage.value), { everyMs: 200 });
    },
    /** Takes the tree nodes `back` back, one rank each, then learns those of `put`, in order. */
    async respend(back, put) {
      await k.sage();
      for (const n of back) {
        await p.dbg((d, x) => d.stores().economy.refundSkill(x), n);
        await sleep(150);
      }
      for (const n of put) {
        await p.dbg((d, x) => d.stores().economy.learnSkill(x), n);
        await sleep(150);
      }
      await p.openPanel(false);
    },
    /** Takes back every rank of `from` and puts the points into `to`. */
    async swap(from, to) {
      const had = node(from);
      await k.respend([had + 3, had + 2, had + 1, had, had, had, had, had], Array(5).fill(node(to)));
    },
    /** One rank of `to` for the point in a fork of `from` (the third node after it): a skill the build has no room for. */
    spare: (from, to) => k.respend([node(from) + 3], [node(to)]),
    /** One skill onto one slot of the bar (a class with more skills in its captions than the bar holds). */
    put: (slot, key) => p.dbg((d, [s, id]) => d.stores().economy.setBar(s, id), [slot, row(key)]),
    async bar(keys) {
      for (const [slot, key] of keys.entries()) {
        await k.put(slot, key);
        await sleep(160);
      }
      await sleep(500);
      const got = await stores(p, (s) => [...s.economy.bar.value]);
      keys.forEach((key, slot) => c.assert(got[slot] === row(key), `${key} did not go on slot ${slot + 1}: ${got}`));
    },
    /** To the overworld zone `[zx, zz]` (Hearthmere without one), unless the hero is there already. */
    async travel([zx, zz] = [0, 0]) {
      const key = `ow:${zx}:${zz}`;
      if ((await p.snap()).zone.key === key) return;
      await c.debug.op(p.id, 'zone', { zx, zz });
      await p.waitFor(`s.zone.key === '${key}' && s.probe && s.probe.tick > 0`, 45_000);
      // The land's name on arriving.
      await sleep(3500);
    },
    /** To open ground of `zone`; the kit's teleport takes whole metres. */
    async field(x, z, zone) {
      await k.travel(zone);
      await c.debug.op(p.id, 'teleport', { x, z });
      await sleep(1500);
      const me = await p.probe();
      [at.x, at.z] = [Math.round(me.x), Math.round(me.z)];
    },
    /** A foe `dx`, `dz` metres from where the part began: at most 8 m or so, the whole metres rounded away. */
    foe: (monster, dx, dz, fields = {}) =>
      spawn(c, p, { monster, rank: 0, level: 60, x: at.x + dx, z: at.z + dz, ...fields }, { within: 10 }),
    /**
     * Foes put down without waiting to see them: a second group off the picture. `from` is what `dx`, `dz` count from:
     * where the part began, or `await k.p.probe()` for where the hero is now.
     */
    async far(list, from = at) {
      for (const [monster, dx, dz, fields = {}] of list)
        await c.debug.op(p.id, 'spawn', { monster, rank: 0, level: 60, x: from.x + dx, z: from.z + dz, ...fields });
    },
    /** Several at once: `[[monster, dx, dz, fields?], ...]`. */
    async foes(list) {
      const out = [];
      for (const [monster, dx, dz, fields] of list) out.push(await k.foe(monster, dx, dz, fields));
      return out;
    },

    // ---- Playing -----------------------------------------------------------------------------------------------
    ready: () => c.debug.op(p.id, 'clearCooldowns'),
    /** The foe as the page has it now, or null when it has fallen. */
    async seen(foe) {
      return (await p.probe()).mobs.find((m) => m.slot === foe.slot && m.gen === foe.gen) ?? null;
    },
    /** Monsters in view, the nearest first. */
    async near(range = 14) {
      const me = await p.probe();
      const far = (m) => Math.hypot(m.x - me.x, m.z - me.z);
      return me.mobs.filter((m) => hostile(m) && far(m) < range).sort((a, b) => far(a) - far(b));
    },
    /** The Tamer's companions in view. */
    async pets() {
      return (await p.probe()).mobs.filter((m) => PETS.has(m.archetype));
    },
    /**
     * Puts the pack `out` (fanned out) or not, by pressing Fan Out as often as that takes: it is a toggle, and the pack
     * keeps its stance through a change of build.
     */
    async stance(out) {
      for (let i = 0; i < 3; i++) {
        const now = await p.page.evaluate(
          () => globalThis.document.querySelector('[data-testid=pet-stance]')?.dataset.stance ?? '0',
        );
        if ((now === '1') === out) return;
        await k.shoot(null, 'fan_out');
        await sleep(500);
      }
    },
    /** Draws companions with the Sketch button on bar slot `slot` until `want` of them are out. */
    async sketch(slot, want = 1) {
      for (let i = 0; i < 4 && (await k.pets()).length < want; i++) {
        await k.ready();
        await p.cast(slot);
        await sleep(900);
      }
      c.assert((await k.pets()).length >= want, `${want} companions did not come out`);
    },
    /** Aims at `foe`, or the nearest one when it has fallen. `pursue`: walk up and attack, as after a click. */
    async aim(foe, pursue = false) {
      const m = (foe && (await k.seen(foe))) || (await k.near())[0];
      if (m) await p.target(m.slot, pursue);
      return m ?? null;
    },
    /** The skill `key` from the bar, its cooldown cleared first unless `cool`. */
    async cast(key, { cool = false } = {}) {
      const slot = await stores(p, (s, id) => s.economy.bar.value.indexOf(id), row(key));
      c.assert(slot >= 0, `${key} is not on the bar`);
      if (!cool) await k.ready();
      await p.cast(slot);
    },
    /**
     * Aims at `foe` (the nearest one when it has fallen) and casts `key` in the same call: a hero with a target in reach
     * attacks on its own, and a cast pressed during that attack can be lost. Returns the foe aimed at.
     */
    async shoot(foe, key, { cool = false } = {}) {
      const m = (foe && (await k.seen(foe))) || (await k.near())[0];
      const slot = await stores(p, (s, id) => s.economy.bar.value.indexOf(id), row(key));
      c.assert(slot >= 0, `${key} is not on the bar`);
      if (!cool) await k.ready();
      await p.dbg(
        (d, [target, s]) => {
          if (target >= 0) d.target(target, false);
          d.cast(s);
        },
        [m?.slot ?? -1, slot],
      );
      return m ?? null;
    },
    /** `shoot` for a skill with a cooldown that the scene cannot do without: pressed again until the cooldown runs. */
    async must(foe, key) {
      const slot = await stores(p, (s, id) => s.economy.bar.value.indexOf(id), row(key));
      for (let i = 0; i < 4; i++) {
        await k.shoot(foe, key);
        await sleep(250);
        if ((await p.snap()).hud.slots[slot]?.cool > 0) return i;
      }
      return -1;
    },
    /** Walks toward `dx`, `dz` from where the part began (does not wait for the arrival). */
    walk: (dx, dz) => p.moveTo(at.x + dx, at.z + dz),
    /** Walks to a point `back` metres on the near side of `foe`, seen from the hero. */
    async close(foe, back = 1.4) {
      const m = (await k.seen(foe)) ?? (await k.near())[0];
      if (!m) return;
      const me = await p.probe();
      const len = Math.hypot(m.x - me.x, m.z - me.z) || 1;
      await p.moveTo(m.x - ((m.x - me.x) / len) * back, m.z - ((m.z - me.z) / len) * back);
    },
    /** Waits until `foe` begins a special (`zaction` 3 and up: the wind-up a player reads), at most `ms`. */
    async windup(foe, ms = 9000) {
      const until = Date.now() + ms;
      while (Date.now() < until) {
        const m = await k.seen(foe);
        if (!m) return false;
        if (m.action >= 3) return true;
        await sleep(25);
      }
      return false;
    },
    /**
     * `foe` while it stands, else a fresh `monster` put down `dx`, `dz` from the hero: a part must not hang on how hard
     * the blows fall.
     */
    async standing(foe, monster, dx, dz, fields = {}) {
      if (foe && (await k.seen(foe))) return foe;
      await k.far([[monster, dx, dz, fields]], await p.probe());
      await sleep(500);
      return (await k.near(9)).find((m) => m.key === monster) ?? null;
    },
    /** Waits until `foe` shows an Opening (the Needle's mustard mark), at most `ms`; whether it did. */
    async opened(foe, ms = 4000) {
      const until = Date.now() + ms;
      while (foe && Date.now() < until) {
        if ((await p.probe()).openings?.includes(foe.slot)) return true;
        await sleep(40);
      }
      return false;
    },
    /** Runs by the keys, `[[key, ms], ...]` in turn. Not awaited at once, so that the hero casts on the run. */
    async legs(list) {
      for (const [key, ms] of list) {
        await p.page.keyboard.down(key);
        await sleep(ms);
        await p.page.keyboard.up(key);
      }
    },
    until: (what, fn, timeoutMs = 8000) => untilTrue(what, fn, { timeoutMs, everyMs: 80 }),
    resource: async () => (await p.snap()).hud.mana,
    /** Casts `key`, a skill that fills the resource, until it holds `least`. */
    async fill(key, least) {
      for (let i = 0; i < 16 && (await k.resource()) < least; i++) {
        await k.cast(key);
        await sleep(620);
      }
    },

    // ---- A party -----------------------------------------------------------------------------------------------
    /**
     * The other heroes of the party, `[{cls, name, build, tunic?, hair?}]`, once for the recording: each in a page of its own in a
     * second, plain browser, small and drawn cheaply, so that the recorded page keeps its frame rate. `disband` closes
     * them.
     */
    async company(list) {
      if (p.crew) return p.crew.heroes;
      const browser = await launchBrowser();
      p.crew = { browser, heroes: [] };
      for (const { cls: kind, name, build, tunic, hair } of list) {
        const email = `e2e-${c.suffix}-crew-${p.crew.heroes.length}-${Date.now().toString(36)}@example.test`;
        const account = await new Account(c.stack.apiBase, email, 'vi').signIn(c.debug);
        const character = await account.createCharacter({ name, cls: kind, tunic, hair });
        const screen = { width: 640, height: 360 };
        const q = new Player({
          browser,
          stack: c.stack,
          account,
          character,
          report: c.report,
          name,
          locale: 'vi',
          screen,
        });
        await q.open();
        await q.enterGame();
        await q.skipCutscene(8000);
        // A hood and nothing more: a foe's blows show on them. (Without a hood, the renderer draws their class's hat on
        // the recorded hero's head as well.)
        await c.debug.ops(q.id, [
          { op: 'reset' },
          { op: 'setLevel', level: 60 },
          ...['first_term_done', 'chapter_2', 'chapter_3'].map((flag) => ({ op: 'setFlag', flag, on: true })),
          { op: 'giveItem', base: 'hood', ilvl: 1, rarity: 0, equip: true },
          { op: 'build', build },
          { op: 'heal' },
        ]);
        await q.waitFor('s.hud.level === 60', 15_000);
        await q.skipCutscene(4000);
        await q.dbg((d) => {
          d.graphics('low');
          d.frameRate(30);
          d.minimap(false);
        });
        p.crew.heroes.push(q);
        c.assert(await stores(p, (s, n) => s.social.inviteToParty(n), name), `the invite to ${name} was refused`);
        await untilTrue(
          `the invite to reach ${name}`,
          () =>
            stores(q, async (s) => {
              await s.social.refresh();
              return s.social.overview.value?.invites?.[0] ?? null;
            }),
          { timeoutMs: 30_000, everyMs: 1500 },
        );
        c.assert(await stores(q, (s) => s.social.accept(s.social.overview.value.invites[0])), `${name} could not join`);
      }
      await stores(p, (s) => s.social.refresh());
      return p.crew.heroes;
    },
    /** Brings the party to `spots` (`[[dx, dz], ...]` from where the part began), in `zone`, healed. */
    async gather(spots, zone = [0, 0]) {
      for (const [i, q] of p.crew.heroes.entries()) {
        const key = `ow:${zone[0]}:${zone[1]}`;
        if ((await q.snap()).zone.key !== key) {
          await c.debug.op(q.id, 'zone', { zx: zone[0], zz: zone[1] });
          await q.waitFor(`s.zone.key === '${key}' && s.probe && s.probe.tick > 0`, 45_000);
        }
        const [dx, dz] = spots[i];
        await c.debug.op(q.id, 'teleport', { x: at.x + dx, z: at.z + dz });
        await c.debug.op(q.id, 'heal');
      }
      await sleep(1500);
      for (const q of p.crew.heroes) await seeOther(p, q.character.name);
    },
    /** Each of the party attacks the monster nearest to it. */
    async fight() {
      for (const q of p.crew?.heroes ?? []) {
        const me = await q.probe();
        const far = (m) => Math.hypot(m.x - me.x, m.z - me.z);
        const m = me.mobs.filter(hostile).sort((a, b) => far(a) - far(b))[0];
        if (m && far(m) < 12) await q.target(m.slot, true);
      }
    },
    /** The one of the party with the least of its life, as the hero sees it, or null. */
    async weakest() {
      let best = null;
      for (const q of p.crew?.heroes ?? []) {
        const { hud } = await q.snap();
        if (!best || hud.hp / hud.maxHp < best.life) best = { life: hud.hp / hud.maxHp, name: q.character.name };
      }
      return best ? seeOther(p, best.name) : null;
    },
    /** Closes the party's browser. */
    async disband() {
      await p.crew?.browser.close().catch(() => {});
      p.crew = null;
    },

    // ---- Keeping the scene going --------------------------------------------------------------------------------
    /**
     * Heals the hero when it is under `floor` of its life, those of its party under `others`, and keeps loot off the
     * ground, until the clip is wrapped up.
     */
    keep(floor = 0.55, others = 0.3) {
      let on = true;
      let heals = 0;
      let n = 0;
      const loop = (async () => {
        while (on) {
          const { hud } = await p.snap().catch(() => ({ hud: null }));
          if (hud && hud.hp < hud.maxHp * floor) {
            heals++;
            await c.debug.op(p.id, 'heal');
          }
          for (const q of p.crew?.heroes ?? []) {
            const theirs = (await q.snap().catch(() => ({ hud: null }))).hud;
            if (theirs && theirs.hp < theirs.maxHp * others) await c.debug.op(q.id, 'heal');
          }
          if (n++ % 3 === 0) await c.debug.op(p.id, 'clearDrops').catch(() => {});
          await sleep(200);
        }
      })();
      watching = async () => {
        on = false;
        await loop.catch(() => {});
        return heals;
      };
    },

    // ---- Marks the cut reads -------------------------------------------------------------------------------------
    /** Starts the clip `name` of the recorder with an empty list of marks; `lead` ms pass after `in`. */
    async roll(name, lead = 400) {
      scene = { beats: [], stills: [], skips: [] };
      await rec.start(p, name);
      await sleep(150);
      rec.mark('in');
      // A branch's title card waits out the cross-fade from the part before.
      await sleep(lead);
    },
    async wrap() {
      rec.mark('out');
      await sleep(400);
      const clip = await rec.stop();
      const heals = watching ? await watching() : 0;
      watching = null;
      clip.scene = scene;
      return { clip, heals };
    },
    /** The beat that shows `skills` starts here: the caption that names one of them comes up. */
    beat(...skills) {
      scene.beats.push({ t: k.now(), skills });
    },
    /**
     * A still of this moment for `hold` seconds, drawn `zoom` times as near to `who` (a foe, or the hero without one),
     * `up` metres over the ground, or to the element `on` (a CSS selector). Nothing worth seeing should happen while it
     * holds: the picture rejoins the fight there.
     */
    async still({ who, on, hold = 1.2, zoom = 2.2, up = 1.2, dx = 0, dy = 0 } = {}) {
      await sleep(60);
      let s;
      if (on) {
        // A plate of the HUD (the class's own counts) instead of a place in the world. The view starts just over it,
        // so that the status bars above are not shown cut in half.
        const half = PICTURE.height / PICTURE.scale / (2 * zoom);
        s = await p.page.evaluate(
          ({ q, half }) => {
            const r = globalThis.document.querySelector(q)?.getBoundingClientRect();
            return r?.width ? { sx: r.x + r.width / 2, sy: r.y - 4 + half } : null;
          },
          { q: on, half },
        );
        if (!s) return false;
      } else {
        const me = await p.probe();
        // A foe that has fallen is looked at where it was last seen.
        const m = who ? (me.mobs.find((e) => e.slot === who.slot && e.gen === who.gen) ?? who) : me;
        s = await p.dbg((d, a) => d.screenAt(a[0], a[1], a[2]), [m.x, m.z, up]);
        if (s.sx < 0) return false;
      }
      const t = k.now();
      scene.stills.push({ t, hold, zoom, x: s.sx * PICTURE.scale + dx, y: s.sy * PICTURE.scale + dy });
      await sleep(hold * 1000);
      return true;
    },
    /** What happens between `drop` and the returned function's call is left out of the cut. */
    drop() {
      const from = k.now();
      return () => scene.skips.push({ from, to: k.now() });
    },
  };
  return k;
}
