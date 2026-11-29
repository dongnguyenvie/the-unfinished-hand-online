// Plays a story chapter through the quest UI. Quests are read, accepted, answered and handed in by real clicks and
// keys on the dialogue window; puzzles and objects are used with E. The debug kit only does what is not quest UI:
// travel (`teleport`), bringing monsters to kill (`spawn`) and the world clock of a night-only quest (`warp`).
import { readdirSync, readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';

import { ROOT, sleep } from './stack.mjs';

const read = (p) => JSON.parse(readFileSync(join(ROOT, 'content', p), 'utf8'));
const table = (name) => [
  ...(existsSync(join(ROOT, 'content', `${name}.json`)) ? read(`${name}.json`) : []),
  ...(existsSync(join(ROOT, 'content', name))
    ? readdirSync(join(ROOT, 'content', name)).flatMap((f) => read(`${name}/${f}`))
    : []),
];
const byId = (name) => Object.fromEntries(table(name).map((row) => [row.id, row]));

const QUESTS = byId('quests');
const AREAS = byId('areas');
const NPCS = byId('npcs');
const MONSTERS = byId('monsters');
const PUZZLES = byId('puzzles');
const GROUPS = byId('spawn_groups');
// Training grounds of the first zone: where to fight when an objective names no area (the town is safe).
const SPOTS = table('spots').filter((x) => x.zone === 'hearthmere' && !x.night);

const HOUR_MS = 300_000;

const circle = (id) => {
  const s = AREAS[id]?.shape;
  if (s?.rect) return { x: (s.rect.x0 + s.rect.x1) / 2, z: (s.rect.z0 + s.rect.z1) / 2, r: 4 };
  return s?.circle ?? null;
};
const dist = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
const AROUND = [
  [0, 2],
  [-2, 0],
  [2, 0],
  [0, -2],
  [-2, 2],
  [2, 2],
  [-2, -2],
  [2, -2],
  [0, 3],
  [-3, 0],
];

export class Story {
  /**
   * @param {any} c the flow context
   * @param {any} p the player
   * @param {string[]} quests the chapter's quest ids in order
   */
  constructor(c, p, quests) {
    this.c = c;
    this.p = p;
    this.quests = quests;
    /** Where a quest stood an NPC up (its spawn actions). */
    this.stood = {};
    /** How far the room clock has been moved. */
    this.warped = 0;
    this.shots = new Set();
    /** The cutscene cues that came up, in order. */
    this.cues = [];
    /** The companions seen at the hero's side. */
    this.allies = new Set();
    /** Objectives the walk could not finish through play: reported as gaps. */
    this.gaps = [];
  }

  state = () => this.p.dbg((d) => d.snapshot().quests);
  page = () => this.p.page;
  has = async (sel) => (await this.page().locator(sel).count()) > 0;
  click = async (sel) => {
    await this.page()
      .locator(sel)
      .first()
      .click({ timeout: 4000 })
      .catch(() => {});
    await sleep(350);
  };
  press = async (key, wait = 600) => {
    await this.page().keyboard.press(key);
    await sleep(wait);
  };

  /** Watches a cutscene that is up (one picture per cue), then skips it. */
  async cutscene(waitMs = 0) {
    const up = this.page().locator('[data-testid=cutscene]');
    if (waitMs) await up.waitFor({ timeout: waitMs }).catch(() => {});
    if ((await up.count()) === 0) return false;
    const cue = await up.getAttribute('data-cue').catch(() => null);
    if (cue && !this.cues.includes(cue)) {
      this.cues.push(cue);
      await sleep(900);
      await this.shot(`cutscene-${cue}`);
    }
    return this.p.skipCutscene();
  }

  async shot(label) {
    if (this.shots.has(label)) return null;
    this.shots.add(label);
    return this.p.shot(label);
  }

  async teleport(x, z) {
    await this.c.debug.op(this.p.id, 'teleport', { x: Math.round(x * 10) / 10, z: Math.round(z * 10) / 10 });
    for (let i = 0; i < 20; i++) {
      await sleep(150);
      const q = await this.p.probe();
      if (Math.hypot(q.x - x, q.z - z) < 4) break;
    }
    await sleep(500);
  }

  /**
   * Brings the hero within `within` of a point. A teleport into a house or a tree lands on the nearest free ground,
   * which can be far off: so try the sides of the point, then walk the rest.
   */
  async approach(at, within = 3) {
    const near = async () => dist(await this.p.probe(), at) <= within;
    if (await near()) return true;
    // A short way is walked first: a teleport lands on the nearest free point, which may not be any closer.
    if (dist(await this.p.probe(), at) < 25) {
      await this.p.walkTo(at.x, at.z, { within, timeoutMs: 12_000 }).catch(() => {});
      if (await near()) return true;
    }
    for (const [dx, dz] of AROUND) {
      await this.teleport(at.x + dx, at.z + dz);
      if (await near()) return true;
    }
    await this.p.walkTo(at.x, at.z, { within, timeoutMs: 20_000 }).catch(() => {});
    return near();
  }

  // ---- Dialogue --------------------------------------------------------------------------------------------

  talkOpen = () => this.has('[data-testid=panel-dialogue]');

  /** Reads the open window to its end, accepting `want` when it is offered and handing in what is ready. */
  async converse(want) {
    for (let i = 0; i < 60; i++) {
      // A cutscene hides the window until it is over.
      if (await this.cutscene()) continue;
      if (!(await this.talkOpen())) break;
      const page = this.page();
      if (await this.has('[data-testid=quest-offer]')) {
        const q = await page.locator('[data-testid=quest-offer]').getAttribute('data-quest');
        await this.shot('offer');
        await this.click(`[data-testid=quest-offer] [data-act=${this.quests.includes(q) ? 'accept' : 'decline'}]`);
        continue;
      }
      if (await this.has('[data-testid=quest-handin]')) {
        await this.shot('hand-in');
        await this.click('[data-act=turn-in]');
        continue;
      }
      const direct = `[data-testid=panel-dialogue] [data-act=offer][data-offer="${want}"]`;
      if (want && (await this.has(direct))) {
        await this.click(direct);
        continue;
      }
      const choices = page.locator('[data-testid=panel-dialogue] [data-act=choice]');
      const n = await choices.count();
      if (n === 0) {
        await sleep(500);
        if ((await choices.count()) === 0 && !(await this.has('[data-testid=quest-offer]'))) {
          await this.click('[data-act=goodbye]');
          return;
        }
        continue;
      }
      await this.shot('dialogue');
      const offers = [];
      for (let k = 0; k < n; k++) offers.push(await choices.nth(k).getAttribute('data-offer'));
      let pick = want ? offers.indexOf(want) : -1;
      // A greeting with offers we do not want ends with goodbye; a story line reads on with the first answer.
      if (pick < 0) pick = offers.some(Boolean) ? n - 1 : 0;
      await choices
        .nth(pick)
        .click({ timeout: 4000 })
        .catch(() => {});
      await sleep(450);
    }
  }

  npcSpot(key) {
    const spec = NPCS[key];
    const at = this.stood[key] ? circle(this.stood[key]) : null;
    if (at) return at;
    const home = circle(spec.area);
    return { x: home.x + (spec.at?.[0] ?? 0), z: home.z + (spec.at?.[1] ?? 0) };
  }

  /** Goes to NPC `key` and talks: E, or a click on the figure when someone else is nearer. */
  async talk(key, want = null) {
    const seen = async () => (await this.p.probe()).npcs.find((n) => n.key === key);
    let n = await seen();
    await this.approach(n ?? this.npcSpot(key), n ? 3 : 5);
    n = await seen();
    if (n) await this.approach(n, 3.2);
    await this.press('e', 900);
    if (!(await this.talkOpen())) {
      n = await seen();
      if (n && n.sx > 0) await this.page().mouse.click(n.sx, n.sy);
      await sleep(900);
    }
    if (!(await this.talkOpen())) return;
    const who = await this.page().locator('[data-testid=dialogue-line]').getAttribute('data-npc');
    const other = `[data-act=also][data-npc="${key}"]`;
    if (who !== key && (await this.has(other))) await this.click(other);
    await this.converse(want);
  }

  // ---- Combat ----------------------------------------------------------------------------------------------

  matcher(kill) {
    return (m) => {
      const id = m.key || m.name;
      return kill.monster ? id === kill.monster : !!MONSTERS[id]?.tags?.includes(kill.tag);
    };
  }

  pickMonster(kill) {
    if (kill.monster) return kill.monster;
    return Object.values(MONSTERS).find((m) => m.tags?.includes(kill.tag))?.id;
  }

  /** Out to the ground where `monster` lives, or to the first one. */
  async outside(monster) {
    const spot = SPOTS.find((x) => x.pack.some((e) => e.monster === monster)) ?? SPOTS[0];
    await this.approach({ x: spot.at[0], z: spot.at[1] }, spot.r);
  }

  /** Kills what `match` accepts around the hero; brings `monster` when there is none. */
  async fight(match, monster) {
    const near = async () => {
      const q = await this.p.probe();
      return q.mobs
        .filter((m) => m.kind === 'monster' && !m.dead && match(m) && dist(m, q) < 18)
        .sort((a, b) => dist(a, q) - dist(b, q))[0];
    };
    let m = await near();
    if (!m && monster) {
      const q = await this.p.probe();
      await this.c.debug.op(this.p.id, 'spawn', { monster, count: 3, x: Math.round(q.x) + 2, z: Math.round(q.z) });
      await sleep(900);
      m = await near();
    }
    if (!m) return sleep(800);
    await this.p.target(m.slot);
    for (let i = 0; i < 40; i++) {
      await this.p.cast(i % 4 === 3 ? 1 : 0);
      await sleep(300);
      const q = await this.p.probe();
      const still = q.mobs.find((x) => x.slot === m.slot && x.gen === m.gen);
      if (!still || still.dead) break;
      if (dist(still, q) > 3 && i % 5 === 4) await this.teleport(still.x + 1, still.z + 1);
    }
  }

  async pickUp() {
    for (let i = 0; i < 8; i++) {
      const q = await this.p.probe();
      const d = (q.drops ?? []).filter((x) => dist(x, q) < 14).sort((a, b) => dist(a, q) - dist(b, q))[0];
      if (!d) return;
      if (dist(d, q) > 1.6) await this.p.walkTo(d.x, d.z, { within: 1.6, timeoutMs: 8000 }).catch(() => {});
      const now = (await this.p.probe()).drops?.find((x) => x.slot === d.slot);
      if (!now || now.sx <= 0) continue;
      await this.page().mouse.click(now.sx, now.sy);
      await sleep(400);
    }
  }

  // ---- Objectives ------------------------------------------------------------------------------------------

  async objective(qid, stage, o) {
    const kind = typeof o.kind === 'string' ? o.kind : Object.keys(o.kind)[0];
    const arg = typeof o.kind === 'string' ? null : o.kind[kind];
    const area = o.area ? circle(o.area) : null;
    const goTo = (at, within) => this.approach(at, within);
    if (kind === 'talk') return this.talk(arg);
    if (kind === 'deliver') return this.talk(arg.npc);
    if (kind === 'reach') {
      // Step out and in again, so the arrival counts even if the hero already stood there.
      await this.teleport(area.x, area.z + (area.r ?? 3) + 4);
      await this.teleport(area.x, area.z);
      return sleep(800);
    }
    if (kind === 'interact') {
      await goTo(area, Math.max(1.5, (area.r ?? 3) * 0.6));
      await this.shot('use');
      return this.press('e', 900);
    }
    if (kind === 'puzzle') {
      const puzzle = PUZZLES[arg];
      const c = circle(puzzle.area);
      for (const el of puzzle.elements) {
        await this.teleport(c.x + el.at[0], c.z + el.at[1]);
        await this.press('e', 500);
        await this.shot('puzzle');
        const s = await this.state();
        const a = s.active.find((x) => x.key === qid);
        if (!a || QUESTS[qid].stages[a.stage].id !== stage.id) break;
      }
      return;
    }
    if (kind === 'kill') {
      if (area) await goTo(area, area.r);
      else await this.outside(this.pickMonster(arg));
      // The monsters this objective counts, ringed in gold (quest-glow.ts).
      if (!this.shots.has('quest-foes')) await sleep(900).then(() => this.shot('quest-foes'));
      return this.fight(this.matcher(arg), this.pickMonster(arg));
    }
    if (kind === 'collect') {
      const material = arg.item.material;
      const drops = (id) => MONSTERS[id]?.mats?.some((x) => x.material === material);
      const monster = Object.keys(MONSTERS).find(drops);
      if (area) await goTo(area, area.r);
      else await this.outside(monster);
      if (area && !this.shots.has('map-area')) {
        // The map washes the area of a collect in red under its pin.
        await this.press('m', 1200);
        await this.shot('map-area');
        await this.press('m', 500);
      }
      await this.pickUp();
      await this.fight((m) => drops(m.key || m.name), monster);
      // A drop this objective needs, ringed in gold among the loot.
      if ((await this.p.probe()).drops?.length) await this.shot('quest-drop');
      return this.pickUp();
    }
    if (kind === 'use_skill') {
      const q = await this.p.probe();
      if (!q.mobs.some((m) => m.kind === 'monster' && !m.dead && dist(m, q) < 8)) {
        await this.c.debug.op(this.p.id, 'spawn', {
          monster: 'sproutling',
          count: 3,
          x: Math.round(q.x) + 2,
          z: Math.round(q.z),
        });
        await sleep(900);
      }
      await this.p.target('nearest');
      for (const key of ['1', '2', '1', '2']) await this.press(key, 700);
      return;
    }
    if (kind === 'escort') {
      // The one walked moves only with the hero near, and is lost when left: short steps, one hop to stay close.
      let q = await this.p.probe();
      let n = q.npcs.find((x) => x.key === arg.npc);
      if (!n) {
        await this.approach(this.npcSpot(arg.npc), 5);
        return sleep(500);
      }
      // Walked, not teleported: the kit's teleport lands on a free point that can be outside the follow radius.
      if (dist(n, q) > 4) {
        await this.p.moveTo(n.x, n.z);
        await sleep(300);
        q = await this.p.probe();
      }
      await this.shot('escort');
      const foe = q.mobs.find((m) => m.kind === 'monster' && !m.dead && dist(m, n) < 8);
      if (foe) {
        await this.p.target(foe.slot);
        await this.p.cast(0);
        await this.p.cast(1);
      }
      return sleep(500);
    }
    if (kind === 'defend' || kind === 'survive') {
      await goTo(area, area.r * 0.8);
      await this.shot(kind);
      return this.fight(() => true, null);
    }
    throw new Error(`no way to play a ${kind} objective`);
  }

  standUp(qid, stageId) {
    for (const s of QUESTS[qid].stages) {
      for (const a of s.on_enter ?? []) {
        if (!a.spawn?.at?.area) continue;
        for (const m of GROUPS[a.spawn.group]?.members ?? []) {
          if (m.who.npc) this.stood[m.who.npc.npc] = a.spawn.at.area;
        }
      }
      if (s.id === stageId) return;
    }
  }

  /** Moves the room clock to world hour `hour`. The HUD clock keeps the device's time. */
  async warpTo(hour) {
    const now = (((Date.now() + this.warped) % (24 * HOUR_MS)) / HOUR_MS + 24) % 24;
    const ms = Math.round(((hour - now + 24) % 24) * HOUR_MS);
    this.warped += ms;
    await this.c.debug.op(this.p.id, 'warp', { ms });
    await sleep(2000);
  }

  // ---- One quest -------------------------------------------------------------------------------------------

  /** Plays `qid` from wherever it stands to turned in. Returns a line for the report. */
  async play(qid, timeoutMs = 240_000) {
    const q = QUESTS[qid];
    const t0 = Date.now();
    let last = '';
    let lastAt = Date.now();
    let warped = false;
    while (Date.now() - t0 < timeoutMs) {
      await this.cutscene();
      if (await this.talkOpen()) await this.converse(null);
      for (const n of (await this.p.probe()).npcs) {
        if (n.key !== 'linnet_ally' && n.key !== 'dunstan') continue;
        if (!this.allies.has(n.key)) {
          this.allies.add(n.key);
          if (this.allies.size === 2) await this.shot('companions');
        }
      }
      const s = await this.state();
      if (s.done.includes(qid)) {
        const secs = ((Date.now() - t0) / 1000).toFixed(0);
        // The turn-in's own cutscene comes with the event.
        while (await this.cutscene(700)) if (await this.talkOpen()) await this.converse(null);
        return `done in ${secs} s`;
      }
      const a = s.active.find((x) => x.key === qid);
      if (!a) {
        const hours = JSON.stringify(q.requires ?? {}).match(/"world_hour_in":\[(\d+),(\d+)\]/);
        if (!s.open.includes(qid)) {
          if (hours && !warped) {
            await this.warpTo(Number(hours[1]) + 0.5);
            warped = true;
          } else await sleep(1000);
          continue;
        }
        if (q.giver.npc) await this.talk(q.giver.npc, qid);
        else if (q.giver.area) {
          const c = circle(q.giver.area);
          await this.teleport(c.x, c.z + (c.r ?? 3) + 4);
          await this.teleport(c.x, c.z);
          await sleep(1200);
        } else await sleep(1000);
        continue;
      }
      const stage = q.stages[a.stage];
      this.standUp(qid, stage.id);
      const i = stage.objectives.findIndex((_, k) => !((a.done >> k) & 1));
      if (i < 0) {
        await sleep(600);
        continue;
      }
      const mark = `${a.stage}:${a.done}:${a.counters?.join(',')}`;
      if (mark !== last) {
        last = mark;
        lastAt = Date.now();
      } else if (Date.now() - lastAt > 90_000) {
        // Not a quest UI step that is stuck, or the report says so: finish the objective with the kit and go on.
        this.gaps.push(`${qid} ${stage.id}: ${JSON.stringify(stage.objectives[i].kind)} needed completeObjective`);
        await this.c.debug.op(this.p.id, 'completeObjective', { quest: qid });
        lastAt = Date.now();
        await sleep(1500);
        continue;
      }
      await this.objective(qid, stage, stage.objectives[i]);
    }
    const s = await this.state();
    throw new Error(
      `${qid} not done in ${timeoutMs} ms: ${JSON.stringify(s.active.filter((x) => x.key === qid))}, open ${s.open.includes(qid)}`,
    );
  }
}
