// `?world`: the pen-and-pencil world with its HUD, run locally by the demo game (docs/specs/look-port.md). The frame
// loop and the minimap layout follow procedural-rpg src/main.ts (MIT, THIRD_PARTY_NOTICES.md). URL options:
// `at=x,z` start position, `hour=h` start hour, `view=above|behind` camera, `lite` the cheaper shader path, `debug`
// exposes `window.__world`.
import '@fontsource/alegreya/700.css';
import '@fontsource/patrick-hand/400.css';
import '@fontsource/atkinson-hyperlegible/400.css';
import '@fontsource/atkinson-hyperlegible/700.css';
import './world.css';

import { PencilView } from '@repo/renderer-three/pencil';
import { loadSettings } from '../mmo/mmo-settings';
import { loadProps } from '../mmo/world-props';
import { render } from 'preact';

import { loadContentText } from '../../shared/i18n/content-text';
import { lang, t } from '../../shared/i18n';
import { DemoGame, type DemoOptions } from './demo-game';
import { App, type HudActions } from './hud';
import { hud, showToast } from './hud-store';
import { Plates } from './plates';
import { attachWorldInput } from './world-input';

/** Longest step the game takes, so a background tab does not jump. */
const MAX_DT = 0.1;

function readOptions(search: string): DemoOptions & { lite: boolean } {
  const q = new URLSearchParams(search);
  const opts: DemoOptions & { lite: boolean } = { lite: q.has('lite') };
  const at = q.get('at')?.split(',').map(Number);
  if (at && at.length === 2 && at.every(Number.isFinite)) opts.at = [at[0] as number, at[1] as number];
  const v = q.get('view');
  if (v === 'above' || v === 'behind') opts.view = v;
  const cls = q.get('class');
  if (cls) opts.heroClass = cls;
  const hour = Number(q.get('hour'));
  if (q.has('hour') && Number.isFinite(hour)) opts.hour = ((hour % 24) + 24) % 24;
  return opts;
}

export async function bootWorld(canvas: HTMLCanvasElement, hudRoot: HTMLElement): Promise<void> {
  const content = await loadContentText(lang);
  const opts = readOptions(location.search);
  // The vendored styles target these ids (canvas#view, #app).
  canvas.id = 'view';
  canvas.setAttribute('role', 'img');
  canvas.setAttribute('aria-label', t('world.canvas'));
  hudRoot.id = 'app';
  document.title = t('app.title');
  document.body.classList.add('titled');

  // The stored Graphics setting, as in the game (Low by default); `?lite` forces Low.
  const view = new PencilView(canvas, { graphics: loadSettings().graphics, lite: opts.lite, props: loadProps });
  let game: DemoGame | null = null;
  const act: HudActions = {
    begin: () => {
      if (!game || game.started) return;
      document.body.classList.remove('titled');
      game.begin();
      requestAnimationFrame(() => layout());
    },
    useSlot: (i) => game?.useSlot(i),
    menu: (id) => showToast(t(id === 'map' ? 'hud.map' : 'demo.menu.notHere'), t('demo.menu.worldOnly'), 2),
  };
  render(<App act={act} />, hudRoot);

  const plateRoot = document.getElementById('plates');
  const floatRoot = document.getElementById('floaters');
  if (!plateRoot || !floatRoot) throw new Error('pencil HUD did not mount');
  const plates = new Plates(view, plateRoot, floatRoot);
  game = new DemoGame(view, content, (a, x, y, z, text, cls) => plates.float(a, x, y, z, text, cls), opts);
  const g = game;
  view.fill(g.player.x, g.player.z);
  const input = attachWorldInput(canvas, view, g);
  // For pictures of a known state (the look-port screenshots): the game and the view.
  if (new URLSearchParams(location.search).has('debug')) Object.assign(window, { __world: { game: g, view } });

  const layout = (): void => {
    view.resize(canvas.clientWidth, canvas.clientHeight, devicePixelRatio);
    const ring = document.getElementById('map-ring');
    if (!ring) {
      view.setMapRect(0, 0, 0, 0);
      return;
    }
    const r = ring.getBoundingClientRect();
    const c = canvas.getBoundingClientRect();
    const shown = hud.screen.value === 'game' && r.width > 0;
    view.setMapRect(r.left - c.left + r.width / 2, r.top - c.top + r.height / 2, shown ? r.width / 2 - 3 : 0, r.width);
  };
  const observer = new ResizeObserver(layout);
  observer.observe(canvas);
  window.addEventListener('resize', layout);
  layout();

  let last = performance.now();
  let frames = 0;
  const frame = (now: number): void => {
    const real = Math.min(MAX_DT, Math.max(0, (now - last) / 1000));
    last = now;
    if (++frames % 30 === 0) layout();
    input.frame(real);
    g.step(real);
    plates.update(real, g.actors, g.player.x, g.player.z, g.target);
    view.render(g.scene, real);
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
}
