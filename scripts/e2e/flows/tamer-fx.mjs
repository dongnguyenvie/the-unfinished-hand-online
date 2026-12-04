// The Tamer's branch mechanics as a player sees them (docs/content/skill-effects.md §4.12, issue #403): who is Pointed,
// the pack out and in and falling together; the ram, Back to Back's split blows, a Tandem blow and the beast falling in
// its Tamer's place (played as the sim's events: a blow that takes a whole life is not to be had on demand); The Lead, Set Them On, Whipcrack and Reel In along it and The Whole String; another Tamer's marks,
// as a stranger's and as an enemy's; and the skill panel of each branch. Frames of each as JPEG, and the step's report
// names them. The harness and its variables: lib/class-fx.mjs.
//
//   pnpm e2e tamer-fx --out .local/tamer-fx
//   E2E_PHONE=1 pnpm e2e tamer-fx --out .local/tamer-fx-phone      844x390 with touch
import { classFx } from '../lib/class-fx.mjs';
import { seeOther, stores } from '../lib/page.mjs';
import { sleep } from '../lib/stack.mjs';

const PETS = ['blotmastiff', 'quillfinch', 'hatchbeetle', 'smudgemoth'];
/** Foes that outlast a step's pictures; the rock outlasts many blows. */
const TOUGH = { level: 88, rank: 2 };
const ROCK = { level: 99, rank: 2, monster: 'cragling' };
/** `ZoneEventKind::PetFell` and `PackSign`, and its kinds. */
const PET_FELL = 44;
const PACK_SIGN = 53;
const INSTEAD = 3;

export default classFx({
  cls: 'tamer',
  title: "The Tamer's branch mechanics: the pack, the great beast and the lead, in pictures.",
  requires: 'the_lead',
  async steps(c, k) {
    const { bar, ready, cast, next, film, mob, hero, build } = k;
    // A phone's buttons lie over the east: what must be seen there stands to the west.
    const side = k.phone ? -1 : 1;
    await k.start('tamer-pack');
    const p = k.p;

    const pets = async (who = p) => (await who.probe()).mobs.filter((m) => PETS.includes(m.archetype));
    /** Draws the build's roster with the Sketch button, on bar slot 1. */
    const sketch = async (who = p, want = 1) => {
      for (let i = 0; i < 4 && (await pets(who)).length < want; i++) {
        await c.debug.op(who.id, 'clearCooldowns');
        await who.cast(1);
        await sleep(1300);
      }
      return (await pets(who)).length;
    };
    /** Tough monsters at `spots`, in front of the step's ground; no elites, whose rings would hide the marks. */
    const pack = async (spots, fields = {}) => {
      const out = [];
      for (const [dx, dz] of spots) out.push(await mob(dx * side, dz, { rank: 1, level: 76, ...fields }));
      return out;
    };
    const slash = async (m, slot = 0, who = p) => {
      await who.target(m.slot);
      await c.debug.op(who.id, 'clearCooldowns');
      await who.cast(slot);
    };

    await c.step('Pack: sketched, fanned out, each companion on a foe', async () => {
      const n = await sketch(p, 3);
      await pack([
        [4, -3],
        [5, 0],
        [4, 3],
      ]);
      await ready();
      const out = await film('fan-out', [150, 350, 700, 1500], () => cast(2));
      await sleep(2500);
      const held = await film('out-held', [200, 900], () => sleep(50));
      return `${n} companions; ${out}, ${held}`;
    });

    await c.step('Pack: the Lash Points a foe and calls the pack in; closed, then running dry', async () => {
      const [m] = (await p.probe()).mobs.filter((e) => e.kind === 'monster' && !PETS.includes(e.archetype));
      // Fanned out, the pack's hits build the Rapport the Lash needs to call it in.
      for (let i = 0; i < 20 && (await p.snap()).hud.mana < 55; i++) await sleep(1000);
      const ready_ = await film('ready-to-close', [200], () => sleep(50));
      const call = await film('call-in', [150, 350, 700, 1200], () => slash(m));
      await sleep(1500);
      const held = await film('in-held', [200, 900], () => sleep(50));
      for (let i = 0; i < 40 && (await p.snap()).hud.mana > 14; i++) await sleep(300);
      const dry = await film('in-dry', [200, 500, 800], () => sleep(50));
      return `${ready_}, ${call}, ${held}, ${dry}`;
    });

    await c.step('Pack: Pounce, Bound and Crowded Margin', async () => {
      await next();
      await sketch(p, 3);
      const [m] = await pack([
        [4.5, -1],
        [5, 1.5],
      ]);
      await p.target(m.slot);
      await ready();
      const a = await film('pounce', [250, 550], () => cast(3));
      await sleep(900);
      await ready();
      const b = await film('bound', [200, 550, 800], () => cast(4));
      await sleep(900);
      await ready();
      const d = await film('crowded-margin', [300, 800, 1400], () => cast(5));
      return `${a}, ${b}, ${d}`;
    });

    await c.step('Pack Leader: the whole pack falls together', async () => {
      await next();
      await sketch(p, 3);
      await sleep(800);
      const own = await p.dbg((d) => d.probe().ownId ?? 0);
      const list = (await pets()).slice(0, 3).map((e) => ({
        kind: PET_FELL,
        actor: own,
        other: e.slot,
        x: e.x,
        z: e.z,
        value: 0,
      }));
      return film('pack-down', [100, 350, 700], () => p.dbg((d, l) => d.zoneEvents(l), list));
    });

    await c.step('Great Beast: sketched, and the ram down its lane', async () => {
      await build('tamer-beast');
      await next();
      await sketch();
      await sleep(900);
      const [, m] = await pack([
        [3.5, 0],
        [5.5, 0],
        [7.4, 0.3],
      ]);
      await p.target(m.slot);
      await ready();
      return film('ram', [300, 500, 650, 800, 1100, 1700], () => cast(2));
    });

    await c.step('Great Beast: Pointed, and a Tandem blow', async () => {
      await next();
      await sketch();
      const [m] = await pack([[2.4, 0]], ROCK);
      await slash(m);
      await sleep(1600);
      const a = await film('pointed-beast', [200], () => sleep(50));
      const b = await film('tandem', [250, 450, 600, 800, 1000, 1300, 1600, 2000], async () => {
        for (let i = 0; i < 4; i++) {
          await slash(m);
          await sleep(480);
        }
      });
      return `${a}, ${b}`;
    });

    await c.step('Great Beast: Back to Back, blows split between the two', async () => {
      await next();
      await sketch();
      // Only Tandem blows give the great beast's Tamer Rapport, and Back to Back costs some.
      const [dummy] = await pack([[2.4, 0]], ROCK);
      for (let i = 0; i < 16 && (await p.snap()).hud.mana < 45; i++) {
        await slash(dummy);
        await sleep(520);
      }
      const had = Math.round((await p.snap()).hud.mana);
      await next();
      await sketch();
      await sleep(900);
      await ready();
      const lay = await film('back-to-back', [150, 400, 900], () => cast(3));
      await c.debug.op(p.id, 'god', { on: false });
      await pack(
        [
          [1.2, -0.8],
          [1.2, 0.8],
          [-1.2, 0],
        ],
        { level: 64, rank: 1, monster: 'cragling' },
      );
      const split = await film('split', [600, 1100, 1600, 2100, 2600, 3100], async () => {
        for (let i = 0; i < 5; i++) {
          await c.debug.op(p.id, 'heal');
          await sleep(600);
        }
      });
      await c.debug.op(p.id, 'god', { on: true });
      return `${had} Rapport; ${lay}, ${split}`;
    });

    await c.step('Great Beast: Bold Strokes, The Great Sketch and One Life Between Two', async () => {
      await next();
      await sketch();
      await ready();
      const a = await film('bold-strokes', [300, 800], () => cast(4));
      await sleep(900);
      await ready();
      const b = await film('great-sketch', [400, 900], () => cast(5));
      await sleep(900);
      const own = await p.dbg((d) => d.probe().ownId ?? 0);
      const beast = (await pets())[0];
      if (!beast) return `${a}, ${b}; no beast in view`;
      const list = [
        { kind: PACK_SIGN, actor: own, other: beast.slot, x: beast.x, z: beast.z, value: INSTEAD },
        { kind: PET_FELL, actor: own, other: beast.slot, x: beast.x, z: beast.z, value: 0 },
      ];
      const d = await film('instead', [100, 300, 550, 800, 1200], () => p.dbg((q, l) => q.zoneEvents(l), list));
      return `${a}, ${b}, ${d}`;
    });

    await c.step('Lead-Lash: The Lead on a foe, slack, then taut and ready to reel in', async () => {
      await build('tamer-lash');
      await next();
      await sketch();
      const [m] = await pack([[3, 0]], ROCK);
      await p.target(m.slot);
      await ready();
      const lay = await film('lead', [150, 300, 450, 900], () => cast(2));
      await sleep(600);
      // Walking away drags the foe, and an elite drags at half speed: the line stretches.
      const taut = await film('taut', [300, 800, 1300, 1900], () =>
        p.dbg((d, [x, z]) => d.moveTo(x, z), [k.at.x - 7 * side, k.at.z]),
      );
      await sleep(400);
      await ready();
      const reel = await film('reel-in', [150, 300, 450, 700], () => cast(4));
      return `${lay}, ${taut}, ${reel}`;
    });

    await c.step(
      'Lead-Lash: Set Them On, the turned foe and who it goes for; Whipcrack round the held one',
      async () => {
        await next();
        await sketch();
        await bar(4, 'set_them_on');
        const [m] = await pack(
          [
            [3, -0.5],
            [4.6, 1.6],
            [4.8, -2],
          ],
          { monster: 'cragling' },
        );
        await p.target(m.slot);
        await ready();
        await cast(2);
        await sleep(800);
        const idle = await film('can-turn', [150], () => sleep(50));
        await ready();
        const turn = await film('set-them-on', [200, 450, 900, 1600, 2400], () => cast(4));
        await sleep(1200);
        await ready();
        const crack = await film('whipcrack-held', [250, 480, 620, 850], () => cast(3));
        return `${idle}, ${turn}, ${crack}`;
      },
    );

    await c.step('Lead-Lash: The Whole String on five foes, and a Tandem blow', async () => {
      await next();
      await sketch();
      const five = await pack(
        [
          [2.6, -2.4],
          [3, -1.2],
          [3.2, 0.1],
          [3, 1.4],
          [2.6, 2.6],
        ],
        TOUGH,
      );
      await p.target(five[2].slot);
      // A line goes only to a foe already fought: they come, and a crack finds them.
      await sleep(1500);
      await ready();
      await cast(3);
      await sleep(800);
      await ready();
      const string = await film('the-string', [150, 350, 550, 900, 1800], () => cast(5));
      const tandem = await film('lash-tandem', [250, 450, 700, 900, 1200], async () => {
        for (let i = 0; i < 3; i++) {
          await slash(five[2]);
          await sleep(480);
        }
      });
      await bar(4, 'reel_in');
      return `${string}, ${tandem}`;
    });

    let q;
    await c.step("A stranger's Tamers: pointing, fanning out, a lead and a ram, quieter", async ({ shot }) => {
      await next();
      q = await hero('Bryn');
      await c.debug.op(q.id, 'god', { on: true });
      await build('tamer-pack', q);
      await c.debug.op(q.id, 'teleport', { x: k.at.x - 2, z: k.at.z - 3 });
      await sleep(1500);
      const drawn = await sketch(q, 3);
      const [m] = await pack(
        [
          [3, -2],
          [4, 0.5],
        ],
        TOUGH,
      );
      await sleep(900);
      await c.debug.op(q.id, 'clearCooldowns');
      const fan = await film('stranger-fan', [200, 600, 1500], () => q.cast(2));
      await shot(q, 'its-own-fan');
      await sleep(2500);
      const seen = (await q.probe()).mobs.find((e) => e.slot === m.slot) ?? m;
      const point = await film('stranger-point', [250, 700, 1200], () => slash(seen, 0, q));
      await build('tamer-lash', q);
      await sleep(800);
      await sketch(q);
      const again = (await q.probe()).mobs.find((e) => e.kind === 'monster' && !PETS.includes(e.archetype));
      if (again) await q.target(again.slot);
      await c.debug.op(q.id, 'clearCooldowns');
      const lead = await film('stranger-lead', [250, 600, 1100], () => q.cast(2));
      return `${drawn} of its companions out; ${fan}, ${point}, ${lead}`;
    });

    await c.step("A duel: an enemy Tamer's lead, crack and ram on the hero", async ({ shot }) => {
      await build('tamer-lash', q);
      await build('tamer-lash');
      await c.debug.op(p.id, 'god', { on: false });
      await c.debug.op(p.id, 'teleport', { x: k.ground.x, z: k.ground.z });
      await c.debug.op(q.id, 'teleport', { x: k.ground.x - 3 * side, z: k.ground.z });
      await sleep(1500);
      const them = await seeOther(p, q.character.name);
      await p.send({ kind: 'pvp', op: 1, a: them.slot });
      await q.waitFor('s.social.duelOffer', 15_000);
      await stores(q, (d) => d.social.answerDuel(true));
      await Promise.all([p, q].map((h) => h.waitFor('s.social.pk.duelPhase === 3', 20_000)));
      await c.debug.op(p.id, 'heal');
      const me = await seeOther(q, p.character.name);
      await q.target(me.slot);
      await sketch(q);
      await c.debug.op(q.id, 'clearCooldowns');
      const lead = await film('enemy-lead', [150, 350, 700, 1300], () => q.cast(2));
      await c.debug.op(p.id, 'heal');
      await c.debug.op(q.id, 'clearCooldowns');
      const crack = await film('enemy-crack', [250, 480, 700], () => q.cast(3));
      await c.debug.op(p.id, 'heal');
      await shot(q, 'the-enemy-sees');
      await build('tamer-beast', q);
      await sleep(800);
      await sketch(q);
      const mine = await seeOther(q, p.character.name);
      await q.target(mine.slot);
      await c.debug.op(q.id, 'clearCooldowns');
      const ram = await film('enemy-ram', [350, 600, 800, 1100], () => q.cast(2));
      await c.debug.op(p.id, 'god', { on: true });
      await q.close();
      return `${lead}, ${crack}, ${ram}`;
    });

    await c.step('The skill panel of each branch, and the branch tab', async ({ shot }) => {
      const r = await hero('Corin');
      for (const name of ['tamer-pack', 'tamer-beast', 'tamer-lash']) {
        await build(name, r);
        await r.openPanel('skills');
        await sleep(600);
        await shot(r, `skills-${name}`);
        await r.openPanel(false);
        await sleep(300);
      }
      await r.openPanel('skills');
      await r.page.locator('[data-testid=panel-skills] [data-tab=branch]').click();
      await sleep(400);
      await shot(r, 'branches');
      await r.close();
    });
  },
});
