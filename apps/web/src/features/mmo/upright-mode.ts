// Upright play (client.md §9.5 "Upright"): the player chose to play with the phone held upright ("Chơi luôn" on the
// rotate screen). It sets `body.upright` for the page's life; mmo.css lays the upright HUD out by
// `@media (orientation: portrait) { body.touch.upright … }`, so turning the phone sideways goes back to the landscape
// HUD and turning it back brings the upright one, with no listener. Rotated mode (the game turned inside an upright
// page) never sets it: its frame is a landscape viewport.
import { signal } from '@preact/signals';

/** True once the player chose to play upright: the rotate hint stays away for this page's life. */
export const uprightChosen = signal(false);

/** Plays upright from now on (the rotate screen's "Chơi luôn"). */
export function playUpright(): void {
  uprightChosen.value = true;
  document.body.classList.add('upright');
}
