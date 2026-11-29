// The site pages' only script: the game's fonts and paper styles, the language switch that remembers the choice, and
// the slow fade between scenes behind the landing title. It never loads the game; that starts at /play/.
import '@fontsource/alegreya/400.css';
import '@fontsource/alegreya/400-italic.css';
import '@fontsource/alegreya/700.css';
import '@fontsource/patrick-hand/400.css';
import '../../features/world/styles/ui.css';
import './site.css';

import { LANG_STORAGE_KEY } from '../pages.ts';

/** Seconds each scene stays behind the landing title. */
const SCENE_SECONDS = 7;

// The switch remembers the language, so the next visit to an English page opens its twin (render/layout.ts).
for (const link of document.querySelectorAll<HTMLAnchorElement>('a[data-lang]')) {
  link.addEventListener('click', () => {
    try {
      localStorage.setItem(LANG_STORAGE_KEY, link.dataset['lang'] ?? 'en');
    } catch {
      // Storage blocked: the link still goes to the other language.
    }
  });
}

const scenes = document.querySelector('[data-scenes]');
const still = matchMedia('(prefers-reduced-motion: reduce)');
if (scenes && scenes.children.length > 1) {
  let at = 0;
  setInterval(() => {
    if (still.matches || document.hidden) return;
    scenes.children[at]?.classList.remove('on');
    at = (at + 1) % scenes.children.length;
    scenes.children[at]?.classList.add('on');
  }, SCENE_SECONDS * 1000);
}
