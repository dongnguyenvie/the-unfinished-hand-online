// Entry of the web client.
import { noPageZoom } from './app/no-page-zoom';
import { standaloneGap } from './app/standalone-gap';
import { start } from './app/start';

noPageZoom();
standaloneGap();
start(document.querySelector<HTMLCanvasElement>('#game'), document.querySelector<HTMLElement>('#hud'));
