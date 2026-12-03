// Entry of the web client. The game boots in the page itself, held either way (client.md §9.5).
import { clearMeshSwitch } from './app/legacy-mesh-switch';
import { clearRotated } from './app/legacy-rotated';
import { noPageZoom } from './app/no-page-zoom';
import { standaloneGap } from './app/standalone-gap';
import { start } from './app/start';

noPageZoom();
clearMeshSwitch();
if (!clearRotated()) {
  standaloneGap();
  start(document.querySelector<HTMLCanvasElement>('#game'), document.querySelector<HTMLElement>('#hud'));
}
