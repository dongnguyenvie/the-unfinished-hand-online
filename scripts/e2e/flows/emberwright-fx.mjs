// The Emberwright's branches as a player sees them (docs/content/skill-effects.md §4.11, issue #403): the Storm-Nib's
// nibs, the line between them and Ruled Bolt; Frost-Ink's Temper, cold lines, Hammer-Tap and vented Heat; the Kiln's
// glaze and shut door; and a duel, a crowd of strangers' marks and the icons.
//
//   pnpm e2e emberwright-fx --out .local/emberwright-fx
//   E2E_PHONE=1 pnpm e2e emberwright-fx --out .local/emberwright-fx-phone      844x390 with touch
//
// The stage and the other settings: lib/class-fx.mjs.
import { classFx, PLACED } from '../lib/class-fx.mjs';
import { seeOther, stores } from '../lib/page.mjs';
import { sleep } from '../lib/stack.mjs';

const STORM = 3;

export default classFx({
  cls: 'emberwright',
  title: "The Emberwright's branches: nibs and Ruled Bolt, cold lines and the Temper, the Kiln, in pictures.",
  requires: 'set_nib',
  async steps(c, k) {
    const { at, row, params, node, build, bar, fill, ready, cast, next, mob, film, hero } = k;
    await k.start('emberwright-storm');
    const p = k.p;
    // The pictures are of what is cast: a target that walked up and attacked would cast over it.
    k.pursue = false;
    const aim = (m) => p.target(m.slot, false);
    /**
     * The target and the cast in one call: a hero with a target in reach attacks on its own, and a cast pressed during
     * that attack can be lost.
     */
    const shoot = (m, slot, who = p) =>
      who.dbg(
        (d, [foe, s]) => {
          d.target(foe, false);
          d.cast(s);
        },
        [m.slot, slot],
      );
    /**
     * A foe that stands and does no harm. It is of the normal rank (no rank ring in the pictures) at a high level, to
     * last; put it nearer than 2.2 m or farther than 6.5 m, or it leaps at the hero.
     */
    const dummy = (dx, dz) => mob(dx, dz, { monster: 'bad_dummy', rank: 0, level: 255 });
    /** Nodes a preset leaves out, learned with the points of ten more levels, then seated. */
    const also = async (keys, slots, who = p) => {
      await c.debug.op(who.id, 'setLevel', { level: 70 });
      await sleep(500);
      for (const [key, offset] of keys) {
        await who.dbg((d, n) => d.stores().economy.learnSkill(n), node(key) + offset);
        await sleep(220);
      }
      for (const [slot, key] of slots) await bar(slot, key, who);
    };
    const to = async (x, z, who = p) => {
      await c.debug.op(who.id, 'teleport', { x, z });
      await sleep(450);
    };
    /** The Storm-Nib's bar: 0 Spark, 1 Set the Nib, 2 Back to the Nib, 3 Ruled Bolt. */
    const storm = async (fork = 0, who = p) => {
      await build('emberwright-storm', who);
      await also(
        [
          ['ruled_bolt', 0],
          ...(fork
            ? [
                ['ruled_bolt', 1],
                ['ruled_bolt', 1 + fork],
              ]
            : []),
        ],
        [[3, 'ruled_bolt']],
        who,
      );
    };
    /** Two nibs `gap` metres apart, east of the hero's own place, and the hero back there. */
    const nibs = async (gap) => {
      await ready();
      await to(at.x + 3, at.z - gap / 2);
      await cast(1);
      await sleep(500);
      await to(at.x + 3, at.z + gap / 2);
      await cast(1);
      await sleep(500);
      await to(at.x, at.z);
    };

    await c.step('Nibs: one, a joined pair, a pair too far apart, and their time', async () => {
      await storm();
      await next();
      await ready();
      await to(at.x + 3, at.z - 3);
      const a = await film('nib-first', [120, 350, 900], () => cast(1));
      await to(at.x + 3, at.z + 3);
      const b = await film('nib-pair', [120, 350, 900, 1600], () => cast(1));
      await to(at.x, at.z);
      const d = await film('nib-joined', [600], () => sleep(50));
      const e = await film('nib-fading', [8200, 11_500], () => sleep(50));
      await next();
      await nibs(14);
      const f = await film('nib-far', [600], () => sleep(50));
      return [a, b, d, e, f].join(', ');
    });

    await c.step('Ruled Bolt: standing still, its long wind-up and the beam', async () => {
      await storm();
      await next();
      const m = await dummy(7, 0);
      await ready();
      await sleep(1300);
      const a = await film('bolt-ready', [100], () => sleep(50));
      const b = await film('bolt', [150, 500, 900, 1150, 1260, 1340, 1500], () => shoot(m, 3));
      return `${a}, ${b}`;
    });

    await c.step('Ruled Bolt: Forked Tip and Overcharge through a nib', async () => {
      const out = [];
      for (const [fork, name] of [
        [1, 'fork'],
        [2, 'over'],
      ]) {
        await storm(fork);
        await next();
        await ready();
        await to(at.x + 6, at.z);
        await cast(1);
        await sleep(500);
        await to(at.x + 4, at.z + 5);
        await ready();
        await cast(1);
        await sleep(500);
        await to(at.x, at.z);
        const m = await dummy(7, 0);
        await ready();
        await sleep(1300);
        out.push(
          await film(`bolt-${name}`, fork === 2 ? [500, 1500, 1850, 2000] : [800, 1200, 1350, 1500], () => shoot(m, 3)),
        );
      }
      return out.join(', ');
    });

    await c.step('Back to the Nib: out of reach, in reach, and the lunge', async () => {
      await storm();
      await next();
      await ready();
      await to(at.x + 4, at.z);
      await cast(1);
      await sleep(400);
      await to(at.x - 16, at.z);
      const a = await film('back-far', [200], () => sleep(50));
      await to(at.x, at.z);
      await ready();
      const b = await film('back', [60, 160, 300, 600], () => cast(2));
      return `${a}, ${b}`;
    });

    await c.step('Living Storm: the triangle armed, and struck at full Heat', async () => {
      // Open ground: a tree on another field hid the triangle.
      await k.go(-96, -124);
      await ready();
      // A cast pressed during an attack of the hero's own can be lost: no basic attack while the nibs are set.
      await bar(0, 'none');
      // Set the Nib goes onto a foe in reach: each of the two is given its own, one to each side ahead.
      const still = (dx) => mob(dx, -5, { monster: 'bad_dummy', rank: 1, level: 255 });
      const m = await still(-5);
      const n = await still(5);
      // The page's list of foes takes a moment to hold them.
      await sleep(500);
      const joined = () => p.page.locator('[data-testid=ember-nibs] .pair.p1').count();
      for (let tries = 0; tries < 4; tries++) {
        for (const foe of [m, n]) {
          await ready();
          await shoot(foe, 1);
          await sleep(700);
        }
        if (await joined()) break;
      }
      await bar(0, 'spark');
      c.assert(await joined(), 'the two nibs are not joined');
      await aim(m);
      await fill(80);
      const a = await film('triangle-armed', [200], () => sleep(50));
      const files = [];
      for (let i = 0; i < 6; i++) {
        await ready();
        await aim(m);
        files.push(await film(`triangle-strike-${i}`, [250, 450], () => cast(0)));
        if ((await p.snap()).hud.mana < 70) break;
      }
      return [a, ...files].join(', ');
    });

    /** Frost-Ink's bar: 0 Ember Bolt, 1 Ice Lance, 2 Frost Rule, 3 Hammer-Tap; Frost Rule's `fork` when one is asked. */
    const frost = async (fork = 0, who = p) => {
      await build('emberwright-frost', who);
      await also(
        [
          ['frost_rule', 0],
          ...(fork
            ? [
                ['frost_rule', 1],
                ['frost_rule', 1 + fork],
              ]
            : []),
        ],
        [
          [0, 'emberbolt'],
          [1, 'icelance'],
          [2, 'frost_rule'],
          [3, 'hammer_tap'],
        ],
        who,
      );
    };
    /** One cast of `slot` off cooldown, and the time its cast takes. */
    const now = async (slot, ms = 750) => {
      await ready();
      await cast(slot);
      await sleep(ms);
    };

    await c.step('Frost-Ink: the Temper counted, ready, the Freeze and its lockout', async () => {
      await frost();
      // No foe yet: a hero with a target attacks on its own, and its basic attack changes the element too.
      await k.go(-36, -130);
      await now(0);
      // Past the 4 s in which the changes count: the next cast starts a count of its own.
      await sleep(4500);
      await now(1);
      const a = await film('temper-0', [100], () => sleep(50));
      await now(0);
      const b = await film('temper-1', [100], () => sleep(50));
      const m = await dummy(7, 0);
      await ready();
      // The second change, and the hero's own basic attack after it makes the third.
      const d = await film('temper-freeze', [250, 800, 1300, 1700], () => shoot(m, 1));
      await now(0);
      await now(1);
      await now(0, 100);
      const e = await film('temper-held', [100, 600], () => sleep(50));
      return [a, b, d, e].join(', ');
    });

    await c.step('Frost Rule: the cold line crossed; Snap Frost and Crossbar', async () => {
      const out = [];
      for (const [fork, name] of [
        [0, 'rule'],
        [1, 'snap'],
        [2, 'crossbar'],
      ]) {
        await frost(fork);
        await next();
        // The line is laid at the foe: near enough to stand clear of the screen's right-hand plates.
        const m = await mob(5, 0);
        await mob(5, 1.4);
        await ready();
        out.push(await film(name, [250, 700, 1200, 1900, 2800, 4000], () => shoot(m, 2)));
      }
      return out.join(', ');
    });

    await c.step('Hammer-Tap on a foe, a chilled one and a frozen one', async () => {
      await frost();
      await next();
      const m = await dummy(2, 0);
      await ready();
      const a = await film('hammer', [120, 250, 400, 600], () => shoot(m, 3));
      await now(1, 900);
      await ready();
      const b = await film('hammer-chilled', [200, 350, 550], () => cast(3));
      // A fresh one, and Deep Freeze on it: the first has taken its share.
      const other = await dummy(1.6, 1);
      await aim(other);
      await now(5, 700);
      await ready();
      const d = await film('hammer-frozen', [200, 350, 550], () => shoot(other, 3));
      return [a, b, d].join(', ');
    });

    await c.step('Frost-Ink: vented Heat that waits for another element', async () => {
      await frost();
      await next();
      const m = await dummy(7, 0);
      await aim(m);
      await fill(45);
      await ready();
      const a = await film('vent-waits', [200, 700], () => cast(1));
      await ready();
      const b = await film('vent-spent', [200, 450], () => cast(0));
      return `${a}, ${b}`;
    });

    /** The Kiln's bar: 0 Cinderling, 1 Flame Wreath, 2 Crackle Glaze, 3 Inkfall, 4 Vent, 5 Firestorm. */
    await c.step('The Kiln: Crackle Glaze, whole and broken', async () => {
      await build('emberwright-kiln');
      await next();
      await ready();
      const a = await film('glaze', [150, 450, 1200], () => cast(2));
      await fill(70);
      await ready();
      await cast(2);
      await sleep(500);
      const b = await film('glaze-hot', [200], () => sleep(50));
      // Foes that pick a fight by themselves (a sproutling waits to be hit), there before the shell goes on.
      await c.debug.op(p.id, 'god', { on: false });
      for (let i = 0; i < 4; i++) await mob(2, i - 1.5, { monster: 'inkblot', level: 110, rank: 0 });
      await ready();
      const d = await film('glaze-breaks', [600, 1200, 1800, 2400, 3000, 3600, 4200, 4800, 5400], () => cast(2));
      await c.debug.op(p.id, 'heal');
      await c.debug.op(p.id, 'god', { on: true });
      return [a, b, d].join(', ');
    });

    await c.step('The Kiln: the door shut, casts burning, life near the floor, and the Vent', async () => {
      await build('emberwright-kiln');
      await next();
      const m = await dummy(7, 0);
      await aim(m);
      await c.debug.op(p.id, 'god', { on: false });
      await c.debug.op(p.id, 'heal');
      // Full Heat: the door shuts.
      await fill(110);
      const a = await film('door-shut', [100, 600], () => sleep(50));
      const files = [a];
      for (let i = 1; i <= 9; i++) {
        await ready();
        await aim(m);
        if (i === 3 || i === 6) files.push(await film(`burning-${i}`, [200, 500], () => cast(0)));
        else await cast(0);
        await sleep(600);
        const hud = (await p.snap()).hud;
        if (hud.hp < hud.maxHp * 0.42) break;
      }
      files.push(await film('near-floor', [100, 500], () => sleep(50)));
      await ready();
      files.push(await film('vent', [120, 300, 500, 800, 1200], () => cast(4)));
      await c.debug.op(p.id, 'heal');
      await c.debug.op(p.id, 'god', { on: true });
      return files.join(', ');
    });

    await c.step("Whose nibs: the hero's, a stranger's, an enemy's; then a field of them", async () => {
      await next();
      await p.dbg((d) => d.crowd(20));
      const skill = row('set_nib');
      const ticks = (params('set_nib').lineDur ?? 14) * 20;
      const value = (no) => (ticks | (no << 16) | (STORM << 18)) >>> 0;
      const nib = (actor, no, x, z) => ({ kind: PLACED, actor, other: skill, x, z, a: x, b: z, value: value(no) });
      const own = await p.dbg((d) => d.probe().ownId ?? 0);
      const here = await p.probe();
      // An enemy is somebody whose blow the hero just took.
      const blow = { kind: 1, actor: 90, other: own, x: here.x, z: here.z, a: STORM, value: 1 };
      const pair = (actor, dz) => [nib(actor, 0, here.x - 2, here.z + dz), nib(actor, 1, here.x + 4, here.z + dz)];
      const a = await film('whose-nibs', [600, 1000], () =>
        p.dbg((d, l) => d.zoneEvents(l), [blow, ...pair(own, -3.5), ...pair(91, 0.5), ...pair(90, 3.5)]),
      );
      const many = [blow];
      for (let i = 0; i < 40; i++) {
        const t = i * 2.4;
        const r = 4 + (i % 5) * 2.5;
        many.push(nib(90 + (i >> 1), i & 1, here.x + Math.cos(t) * r, here.z + Math.sin(t) * r));
      }
      const b = await film('field-of-nibs', [500, 1200], () => p.dbg((d, l) => d.zoneEvents(l), many));
      await p.dbg((d) => d.crowd(0));
      return `${a}, ${b}`;
    });

    await c.step("A duel: the other Emberwright's nibs and Ruled Bolt, as the victim sees them", async ({ shot }) => {
      const q = await hero('Bryn');
      await storm(0, q);
      await c.debug.op(p.id, 'god', { on: false });
      await to(k.ground.x, k.ground.z);
      await to(k.ground.x + 9, k.ground.z, q);
      await sleep(800);
      const them = await seeOther(p, q.character.name);
      await p.send({ kind: 'pvp', op: 1, a: them.slot });
      await q.waitFor('s.social.duelOffer', 15_000);
      await stores(q, (d) => d.social.answerDuel(true));
      await Promise.all([p, q].map((h) => h.waitFor('s.social.pk.duelPhase === 3', 20_000)));
      const me = await seeOther(q, p.character.name);
      await q.target(me.slot);
      await ready(q);
      await q.cast(1);
      await sleep(600);
      await ready(q);
      await q.target(me.slot);
      const a = await film('victim-bolt', [200, 600, 1000, 1200, 1350], () => q.cast(3));
      await c.debug.op(p.id, 'heal');
      await shot(q, 'caster');
      await q.close();
      await c.debug.op(p.id, 'god', { on: true });
      return a;
    });

    await c.step('The icons of the skill panel and the branches', async ({ shot }) => {
      const q = await hero('Corin');
      for (const preset of ['emberwright-kiln', 'emberwright-frost', 'emberwright-storm']) {
        await build(preset, q);
        await q.openPanel('skills');
        await sleep(600);
        // Down to the branches' own skills.
        await q.page.locator('[data-testid=panel-skills]').evaluate((panel) => {
          for (const el of [panel, ...panel.querySelectorAll('*')])
            if (el.scrollHeight > el.clientHeight + 4) el.scrollTop = el.scrollHeight;
        });
        await sleep(300);
        await shot(q, `skills-${preset}`);
        await q.openPanel(false);
        await sleep(300);
      }
      await q.openPanel('skills');
      await sleep(400);
      await q.page.locator('[data-testid=panel-skills] [data-tab=branch]').click();
      await sleep(400);
      await shot(q, 'branches');
      await q.close();
      return 'shot';
    });
  },
});
