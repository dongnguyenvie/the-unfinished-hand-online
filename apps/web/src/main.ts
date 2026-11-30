// Entry of the web client. An upright phone that chose rotated mode becomes its host and boots the game in a turned
// frame of itself instead (app/rotated-mode.ts).
import { noPageZoom } from './app/no-page-zoom';
import { rotatedHost } from './app/rotated-mode';
import { standaloneGap } from './app/standalone-gap';
import { start } from './app/start';

noPageZoom();
if (!rotatedHost()) {
  standaloneGap();
  start(document.querySelector<HTMLCanvasElement>('#game'), document.querySelector<HTMLElement>('#hud'));
}
