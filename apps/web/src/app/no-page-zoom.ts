// The game page never zooms (client.md §9.5); the site pages stay zoomable. iOS Safari ignores `maximum-scale=1`
// and `user-scalable=no` (an accessibility choice), so a quick second tap on Attack or a skill zoomed the page in,
// and a pinch on the HUD scaled it. WebKit's own pinch events (`gesture*`) and the double tap's `dblclick` are
// cancelled here; `touch-action: manipulation` in play/index.html drops the double-tap wait. The game's own pinch
// (camera zoom on the canvas) runs on pointer events and is not touched. Listeners are added once at start.

const cancel = (e: Event): void => e.preventDefault();

export function noPageZoom(): void {
  for (const type of ['gesturestart', 'gesturechange', 'gestureend', 'dblclick']) {
    document.addEventListener(type, cancel, { passive: false });
  }
}
