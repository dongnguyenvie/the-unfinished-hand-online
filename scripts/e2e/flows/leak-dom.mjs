// Which action leaves DOM nodes behind (the soak's node count, docs/performance.md "Heat"): each action of the soak
// three times on its own, then the nodes Chrome counts (CDP, after a GC: attached and detached-but-alive), the
// elements in the document, and the classes whose element count grew.
import { PROBE, pageMetrics } from '../lib/power.mjs';

const HIST = () => {
  const h = {};
  for (const el of globalThis.document.getElementsByTagName('*')) {
    const k = `${el.tagName.toLowerCase()}.${el.classList[0] ?? ''}`;
    h[k] = (h[k] ?? 0) + 1;
  }
  return h;
};

export default {
  title: 'Which action leaves DOM nodes behind: the soak actions three times each.',
  async run(c) {
    const p = await c.newPlayer({ name: 'Leak', cls: 'tamer', preset: 'lvl30-geared', init: [PROBE] });
    await c.debug.op(p.id, 'zone', { zx: 0, zz: 0, x: 0, z: 0 });
    await p.waitFor("s.zone.key === 'ow:0:0' && s.probe && s.probe.tick > 0", 45_000);
    await c.sleep(4000);
    const read = async () => ({ ...(await pageMetrics(p.page)), hist: await p.page.evaluate(HIST) });
    let last = await read();
    const PANELS = ['bag', 'character', 'skills', 'journal', 'social', 'map', 'menu', 'settings', 'tier', 'ladder'];
    const actions = {
      idle: async () => c.sleep(5000),
      panels: async () => {
        for (const n of PANELS) {
          await p.dbg((d, x) => d.openPanel(x), n);
          await c.sleep(500);
          await p.dbg((d) => d.openPanel(false));
          await c.sleep(200);
        }
      },
      transfer: async () => {
        await c.debug.op(p.id, 'zone', { zx: 0, zz: -1, x: 0, z: 0 });
        await p.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000);
        await c.debug.op(p.id, 'zone', { zx: 0, zz: 0, x: 0, z: 0 });
        await p.waitFor("s.zone.key === 'ow:0:0' && s.probe && s.probe.tick > 0", 45_000);
        await c.sleep(1500);
      },
      fight: async () => {
        await c.debug.op(p.id, 'god', { on: true });
        await c.debug.op(p.id, 'spawn', { monster: 'inkblot', rank: 1, level: 30, count: 3 });
        const end = Date.now() + 8000;
        while (Date.now() < end) {
          await c.debug.op(p.id, 'clearCooldowns', {});
          await p.target('nearest');
          for (let i = 0; i < 4; i++) await p.cast(i);
          await c.sleep(300);
        }
        await c.sleep(3000);
      },
      reconnect: async () => {
        await p.dbg((d) => d.net('drop', 0));
        await c.sleep(1000);
        await p.waitFor('s.probe && s.probe.netState === 3', 30_000).catch(() => {});
        await c.sleep(2000);
      },
    };
    for (const [name, fn] of Object.entries(actions)) {
      await c.step(`${name} ×3`, async () => {
        for (let i = 0; i < 3; i++) await fn();
        await c.sleep(1500);
        const now = await read();
        const grew = Object.entries(now.hist)
          .map(([k, v]) => [k, v - (last.hist[k] ?? 0)])
          .filter(([, d]) => d !== 0)
          .sort((a, b) => Math.abs(b[1]) - Math.abs(a[1]))
          .slice(0, 8)
          .map(([k, d]) => `${k} ${d > 0 ? '+' : ''}${d}`);
        const attached = (h) => Object.values(h).reduce((a, b) => a + b, 0);
        const line =
          `CDP nodes ${last.nodes} → ${now.nodes}, elements ${attached(last.hist)} → ${attached(now.hist)}, ` +
          `listeners ${last.listeners} → ${now.listeners}, heap ${last.heapMB.toFixed(1)} → ${now.heapMB.toFixed(1)} MB; ` +
          `${grew.join(', ') || 'no class changed'}`;
        last = now;
        return line;
      });
    }
  },
};
