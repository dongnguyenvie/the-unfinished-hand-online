// The debug kit's fake release (docs/debug-kit.md); `debugSeen` is undefined without `VITE_DEBUG_TOOLS=1`.
import type { ServerSeen, WebVersion } from './version-watch';

/**
 * The debug kit (`VITE_DEBUG_TOOLS=1`) fakes what one side answers, to see a release without one:
 * `localStorage['debug.version'] = {"server": {...}|"none"|null, "web": {...}|null}`. Undefined: read the network.
 */
export function debugSeen(side: 'server'): Promise<ServerSeen> | undefined;
export function debugSeen(side: 'web'): Promise<WebVersion | null> | undefined;
export function debugSeen(side: 'server' | 'web'): Promise<unknown> | undefined {
  if (import.meta.env.VITE_DEBUG_TOOLS !== '1') return undefined;
  const raw = localStorage.getItem('debug.version');
  if (!raw) return undefined;
  const fake = JSON.parse(raw) as Record<string, unknown>;
  return side in fake ? Promise.resolve(fake[side]) : undefined;
}
