// `?bestiary`: every monster and boss figure of docs/content/bosses.md in a grid on the town ground, named, for the
// screenshot sheet (docs/content/bosses-sheet.png) and for a look at a silhouette while it is being drawn.
// URL options: `set=families|new|older|all` (default all), `cols=n`, `sp=n` spacing, `dist=n` camera distance,
// `pitch=r`, `yaw=r`, `act=0..5` plays that action in a loop, `guard=1` raises shields, `under=1` buries them,
// `only=a,b` just those archetypes, `x`, `z` the grid centre, `look` the camera's z offset, `face` the yaw of the figures, `hour=h`, `lite`,
// `mount=1` adds riders on the paper steed (mount-archetypes.js) in front of the grid, one still and one walking;
// `riders=n` shows only a field of mounted heroes instead (riders-boot.ts). Dev tool: it allocates per frame where it likes.
import '@fontsource/patrick-hand/400.css';

import { content } from '@repo/contract';
import {
  PencilView,
  VARIETY_ARCHETYPES,
  creatureFromRow,
  makeEntity,
  type MonsterLookRow,
  type PencilEntity,
  type PencilScene,
} from '@repo/renderer-three/pencil';

import { lang } from '../../shared/i18n';
import { loadSettings } from '../mmo/mmo-settings';
import { loadContentText } from '../../shared/i18n/content-text';
import { bootRiders } from './riders-boot';

/** The first six archetypes of `VARIETY_ARCHETYPES` are the new monster families, the next eight the new bosses. */
const FAMILIES = 6;
const NEW_BOSSES = 8;
const MAX_DT = 0.1;

export async function bootBestiary(canvas: HTMLCanvasElement, hudRoot: HTMLElement): Promise<void> {
  const q = new URLSearchParams(location.search);
  if (q.has('riders')) return bootRiders(canvas, hudRoot, q);
  const text = await loadContentText(lang);
  canvas.id = 'view';
  canvas.style.cssText = 'position:fixed;inset:0;width:100vw;height:100vh;display:block';
  document.body.style.margin = '0';
  hudRoot.id = 'app';
  document.title = 'bestiary';
  document.body.classList.remove('titled');
  const num = (k: string, d: number): number => {
    const v = Number(q.get(k));
    return q.has(k) && Number.isFinite(v) ? v : d;
  };
  // The stored Graphics setting, as in the game (Low by default); `?lite` forces Low.
  const view = new PencilView(canvas, { graphics: loadSettings().graphics, lite: q.has('lite') });
  const set = q.get('set') ?? 'all';
  const only = q.get('only')?.split(',');
  const wanted = (id: string): boolean => {
    const i = VARIETY_ARCHETYPES.indexOf(id);
    if (i < 0) return false;
    if (only) return only.includes(id);
    if (set === 'families') return i < FAMILIES;
    if (set === 'new') return i >= FAMILIES && i < FAMILIES + NEW_BOSSES;
    if (set === 'older') return i >= FAMILIES + NEW_BOSSES;
    return true;
  };

  const picked: { key: string; name: string; row: MonsterLookRow }[] = [];
  const seen = new Set<string>();
  content.MONSTER_LOOK.forEach((row, i) => {
    const arch = row[0];
    if (!wanted(arch) || seen.has(arch)) return;
    seen.add(arch);
    const key = content.MONSTER_KEYS[i] ?? arch;
    picked.push({ key, name: `monster.${key}.name`, row: row as MonsterLookRow });
  });
  // The sketch soldiers are companions, not monsters: their rows come from the pet table.
  content.PET_KEYS.forEach((key, i) => {
    const look = content.PET_LOOK[i];
    if (!content.PET_SKETCH[i] || !look || !wanted(key)) return;
    const [scale = 1, , ...rgb] = look;
    const pencil = (at: number): [number, number, number] => [rgb[at] ?? 0, rgb[at + 1] ?? 0, rgb[at + 2] ?? 0];
    picked.push({ key, name: `pet.${key}.name`, row: [key, scale, 0.4, 1.5, 1, 0, pencil(0), pencil(3), pencil(6)] });
  });
  picked.sort((a, b) => VARIETY_ARCHETYPES.indexOf(a.row[0]) - VARIETY_ARCHETYPES.indexOf(b.row[0]));

  const cols = Math.max(1, Math.round(num('cols', Math.min(7, picked.length))));
  const rows = Math.ceil(picked.length / cols);
  const sp = num('sp', 6);
  const cx = num('x', 3.5);
  const cz = num('z', 12.5);
  const act = Math.round(num('act', 0));
  const ents: PencilEntity[] = [];
  const labels: HTMLDivElement[] = [];
  hudRoot.style.cssText =
    'position:fixed;inset:0;pointer-events:none;font:700 15px "Patrick Hand",sans-serif;color:#2b2a33';
  picked.forEach((p, i) => {
    const look = creatureFromRow(p.key, p.row);
    const e = makeEntity('monster', look.archetype);
    const c = i % cols;
    const r = Math.floor(i / cols);
    e.x = cx + (c - (cols - 1) / 2) * sp;
    e.z = cz + (r - (rows - 1) / 2) * sp * 1.15;
    e.y = view.world.surface(e.x, e.z);
    e.yaw = num('face', Math.PI);
    e.scale = look.scale;
    e.radius = look.radius;
    e.height = look.height;
    e.glow = look.glow;
    e.colors = look.pencils;
    e.seed = (i * 0.37) % 1;
    e.extra = (q.has('guard') ? 1 : 0) | (q.has('under') ? 2 : 0);
    // `rank=1` or `rank=2` draws them all as elites or bosses (their ink, rim and ring).
    e.rank = Math.round(num('rank', 0));
    ents.push(e);
    const label = document.createElement('div');
    label.textContent = text[p.name] ?? p.key;
    label.style.cssText =
      'position:absolute;left:0;top:0;transform:translate(-50%,0);white-space:nowrap;padding:1px 6px;background:rgba(244,238,224,.82);border-radius:3px';
    hudRoot.appendChild(label);
    labels.push(label);
  });

  // Riders on a mount (`mount=1` the paper steed, or a figure id: `mount=ink_stag`, `mount=quillwing`): [mount, rider]
  // pairs, the second one walking. The game seats them in mmo-zone.ts.
  const rides: PencilEntity[] = [];
  if (q.has('mount')) {
    const figure = q.get('mount') === '1' ? 'paper_steed' : (q.get('mount') ?? 'paper_steed');
    for (let k = 0; k < 2; k++) {
      const steed = makeEntity('mount', figure);
      steed.colors = [
        [0.88, 0.84, 0.74],
        [0.6, 0.25, 0.2],
        [0.18, 0.17, 0.2],
      ];
      const rider = makeEntity('player', 'humanoid');
      for (const e of [steed, rider]) {
        e.x = cx + (k - 0.5) * 3;
        e.z = cz - rows * sp * 0.6 - 2;
        e.y = view.world.surface(e.x, e.z);
        e.yaw = num('face', Math.PI) + k * 0.9;
      }
      rider.lift = 0.62;
      steed.move = k;
      rides.push(steed, rider);
    }
  }

  const player = makeEntity('player', 'humanoid');
  player.x = cx;
  player.z = cz + num('look', 0);
  player.y = view.world.surface(cx, cz);
  player.grow = 0;
  const scene: PencilScene = {
    entities: [...ents, ...rides],
    player,
    target: null,
    hour: num('hour', 11),
    time: 0,
    hurt: 0,
    fade: 1,
    paused: true,
  };
  view.fill(cx, cz);
  view.camera.goal.pitch = num('pitch', 0.42);
  view.camera.goal.distance = num('dist', 12 + cols * sp * 0.72);
  view.camera.goal.yaw = num('yaw', 0);
  view.snap(player.x, player.y, player.z);

  const layout = (): void => view.resize(canvas.clientWidth, canvas.clientHeight, devicePixelRatio);
  new ResizeObserver(layout).observe(canvas);
  layout();
  const pt = { x: 0, y: 0, w: 0 };
  let last = performance.now();
  const frame = (now: number): void => {
    const dt = Math.min(MAX_DT, Math.max(0, (now - last) / 1000));
    last = now;
    scene.time += dt;
    for (let i = 0; i < ents.length; i++) {
      const e = ents[i] as PencilEntity;
      e.action = act;
      e.actionT = (scene.time * 0.5 + i * 0.13) % 1;
      e.move = act === 0 ? 0.35 : 0;
      e.walk = scene.time * 3;
      e.flash = 0;
      if (view.project(e.x, e.y - 0.15, e.z, pt)) {
        const l = labels[i] as HTMLDivElement;
        l.style.transform = `translate(${pt.x * canvas.clientWidth}px,${pt.y * canvas.clientHeight}px) translate(-50%,0)`;
      }
    }
    for (let i = 0; i < rides.length; i += 2) (rides[i] as PencilEntity).walk = scene.time * 3;
    view.render(scene, dt);
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
}
