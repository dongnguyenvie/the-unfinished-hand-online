// The iPhone home-screen app's bottom gap (client.md §9.5). Installed on an iPhone (standalone, `viewport-fit=cover`)
// and held sideways, WebKit can lay the page out shorter than the screen by the home indicator's safe area while
// still reporting that area in `env(safe-area-inset-bottom)`: the canvas (`100dvh`) and the HUD (`position: fixed;
// inset: 0`) stop about 21 px above the screen's edge and the page's background shows as a strip under the game.
// This measures the shortfall (the screen's height in the current orientation less the layout viewport's; a
// standalone app has no browser bars, so the two match when the page fills the screen) and sets `--gap-b` on the
// root, which the canvas and `#ui` add below themselves. Everywhere else it stays unset (0). It runs at start and on
// a resize or a turn, never per frame.

/** More than this is not the home indicator's strip (a window in Split View or Stage Manager): left alone. */
const MAX_GAP = 48;

/** Sets or clears `--gap-b`; true when it changed. */
function measure(): boolean {
  const root = document.documentElement;
  const shortSide = Math.min(screen.width, screen.height);
  const longSide = Math.max(screen.width, screen.height);
  const landscape = innerWidth > innerHeight;
  const fullW = landscape ? longSide : shortSide;
  const fullH = landscape ? shortSide : longSide;
  const gap = fullH - root.clientHeight;
  // Only a window as wide as the screen (the app full screen) and a gap the size of a safe area.
  const value = Math.abs(innerWidth - fullW) <= 1 && gap > 1 && gap <= MAX_GAP ? `${gap}px` : '';
  if (root.style.getPropertyValue('--gap-b') === value) return false;
  if (value) root.style.setProperty('--gap-b', value);
  else root.style.removeProperty('--gap-b');
  return true;
}

export function standaloneGap(): void {
  // `navigator.standalone` is iOS WebKit's, true only when opened from the home screen.
  if ((navigator as { standalone?: boolean }).standalone !== true) return;
  measure();
  // Added before the game's own resize listener (main.ts calls this first), so the canvas has its new height when the
  // game reads it. A turn can settle after its resize event: measured again a moment later, and a change is announced
  // as a resize so the game lays out once more.
  addEventListener('resize', () => void measure());
  addEventListener('orientationchange', () =>
    setTimeout(() => {
      if (measure()) dispatchEvent(new Event('resize'));
    }, 300),
  );
}
