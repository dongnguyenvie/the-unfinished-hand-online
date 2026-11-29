// Entry of the web client.
import { noPageZoom } from './app/no-page-zoom';
import { start } from './app/start';

noPageZoom();
start(document.querySelector<HTMLCanvasElement>('#game'), document.querySelector<HTMLElement>('#hud'));
