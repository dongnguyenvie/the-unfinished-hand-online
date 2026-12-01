// `?bestiary&riders=n`: n heroes on the town ground, each on a 3D mount, for the owner's screenshots and for
// `scripts/perf/mounts-bench.mjs`. The mounts come from mount-looks.ts, as in the zone; the heroes wear no gear.
// URL options: `riders=n`, `mount=mix` (default: the three figures in turn) | `all` (every mount base) | `<item base
// key>` | `none` (the same heroes walking with no mount: how the game draws a rider without the 3D mounts),
// `still=1` (standing), `burst=ms` (all get down, in scraps, and up again, half of `ms` each), `labels=1`,
// `gfx=low|auto|medium|high`, `cols`, `sp`, `dist`, `pitch`, `face`, `warm=1` (only the humanoid compiles until a
// figure is asked for). Dev tool: it allocates per frame where it likes.
import '@fontsource/patrick-hand/400.css';

import { content } from '@repo/contract';
import {
  PencilView,
  makeEntity,
  type PencilEntity,
  type PencilGraphics,
  type PencilScene,
} from '@repo/renderer-three/pencil';

import { lang } from '../../shared/i18n';
import { loadContentText } from '../../shared/i18n/content-text';
import { MOUNT_LIFT, makeMountEntity } from '../mmo/mount-looks';
import { loadSettings } from '../mmo/mmo-settings';

const MAX_DT = 0.1;
/** The first base of each figure, for `mount=mix`. */
const MIX = ['paper_steed', 'ink_stag', 'quillwing'];

export async function bootRiders(canvas: HTMLCanvasElement, hudRoot: HTMLElement, q: URLSearchParams): Promise<void> {
  const text = await loadContentText(lang);
  canvas.id = 'view';
  canvas.style.cssText = 'position:fixed;inset:0;width:100vw;height:100vh;display:block';
  document.body.style.margin = '0';
  hudRoot.id = 'app';
  hudRoot.style.cssText =
    'position:fixed;inset:0;pointer-events:none;font:700 14px "Patrick Hand",sans-serif;color:#2b2a33';
  document.title = 'riders';
  document.body.classList.remove('titled');
  const num = (k: string, d: number): number => {
    const v = Number(q.get(k));
    return q.has(k) && Number.isFinite(v) ? v : d;
  };
  const view = new PencilView(canvas, {
    graphics: (q.get('gfx') as PencilGraphics | null) ?? loadSettings().graphics,
  });

  const mount = q.get('mount') ?? 'mix';
  const keys: readonly string[] =
    mount === 'none'
      ? []
      : mount === 'mix'
        ? MIX
        : mount === 'all'
          ? content.ITEM_BASE_KEYS.filter((_, i) => content.ITEM_BASE_ART[i]?.slot === 'mount')
          : [mount];
  const rows = keys.map((k) => (content.ITEM_BASE_KEYS as readonly string[]).indexOf(k));
  if (rows.includes(-1)) throw new Error(`unknown mount base in "${mount}"`);

  const count = Math.max(0, Math.round(num('riders', 10)));
  const cols = Math.max(1, Math.round(num('cols', Math.min(count, Math.ceil(Math.sqrt(count * 1.6))))));
  const lines = Math.ceil(count / cols);
  const sp = num('sp', 2.4);
  const cx = num('x', 3.5);
  const cz = num('z', 8);
  const riders = Array.from({ length: count }, (_, i) => {
    const e = makeEntity('player', 'humanoid');
    e.x = cx + ((i % cols) - (cols - 1) / 2) * sp;
    e.z = cz + (Math.floor(i / cols) - (lines - 1) / 2) * sp * 1.1;
    e.y = view.world.surface(e.x, e.z);
    e.yaw = num('face', Math.PI * 0.5);
    e.seed = (i * 0.37) % 1;
    const row = rows.length ? (rows[i % rows.length] as number) : -1;
    const steed = row < 0 ? null : makeMountEntity(row);
    if (steed) {
      steed.x = e.x;
      steed.y = e.y;
      steed.z = e.z;
      steed.yaw = e.yaw;
      steed.seed = e.seed;
    }
    let label: HTMLDivElement | null = null;
    if (q.has('labels') && row >= 0) {
      const key = content.ITEM_BASE_KEYS[row] as string;
      label = document.createElement('div');
      label.textContent = text[`item_base.${key}.name`] ?? key;
      label.style.cssText =
        'position:absolute;left:0;top:0;white-space:nowrap;padding:0 5px;background:rgba(244,238,224,.82);border-radius:3px';
      hudRoot.appendChild(label);
    }
    return { e, steed, label };
  });
  // As a zone: only what is on screen compiles. `warm=1` leaves the mount figures to the caller.
  view.wantFigures(['humanoid', ...(q.has('warm') ? [] : riders.flatMap((r) => (r.steed ? [r.steed.archetype] : [])))]);

  const player = makeEntity('player', 'humanoid');
  player.x = cx;
  player.z = cz;
  player.y = view.world.surface(cx, cz);
  player.grow = 0;
  const entities: PencilEntity[] = [];
  const scene: PencilScene = { entities, player, target: null, hour: 11, time: 0, hurt: 0, fade: 1, paused: true };
  view.fill(cx, cz);
  view.camera.goal.pitch = num('pitch', 0.7);
  view.camera.goal.distance = num('dist', 24);
  view.camera.goal.yaw = num('yaw', 0);
  view.snap(player.x, player.y, player.z);

  const layout = (): void => view.resize(canvas.clientWidth, canvas.clientHeight, devicePixelRatio);
  new ResizeObserver(layout).observe(canvas);
  layout();
  const stats = { dismounts: 0 };
  Object.assign(globalThis, { __riders: { view, stats } });

  const still = q.has('still');
  const burst = num('burst', 0);
  const pt = { x: 0, y: 0, w: 0 };
  let wasRiding = true;
  let last = performance.now();
  const frame = (now: number): void => {
    const dt = Math.min(MAX_DT, Math.max(0, (now - last) / 1000));
    last = now;
    scene.time += dt;
    const riding = burst <= 0 || (now % burst) * 2 < burst;
    entities.length = 0;
    for (const { e, steed, label } of riders) {
      const move = still ? 0 : 1;
      e.walk = scene.time * 3;
      if (steed && riding) {
        if (!wasRiding) steed.grow = 0;
        steed.grow = Math.min(1, steed.grow + dt * 5);
        steed.walk = scene.time * 3;
        steed.move = move;
        e.move = 0;
        e.lift = MOUNT_LIFT * steed.grow;
        entities.push(steed);
      } else {
        if (steed && wasRiding) {
          view.fx.scraps(steed, steed.colors[0]);
          stats.dismounts++;
        }
        e.move = move;
        e.lift = 0;
      }
      entities.push(e);
      if (label && view.project(e.x, e.y - 0.15, e.z, pt))
        label.style.transform = `translate(${pt.x * canvas.clientWidth}px,${pt.y * canvas.clientHeight}px) translate(-50%,0)`;
    }
    wasRiding = riding;
    view.render(scene, dt);
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
}
