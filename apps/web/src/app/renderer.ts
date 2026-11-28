// Renderer selection. Each renderer is its own dynamic-import chunk, so a page loads only one.
import type { RendererAdapter } from '@repo/engine';

export const loadRenderer: (search: string, touch: boolean) => Promise<RendererAdapter> = load3d;

function load3d(): Promise<RendererAdapter> {
  return import('@repo/renderer-three').then((m) => m.createThreeRenderer());
}
