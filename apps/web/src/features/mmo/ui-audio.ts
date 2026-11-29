// Interface sounds (docs/audio.md): a click on any button, tab or setting, and sheets opening and closing.
import { effect } from '@preact/signals';

import { gameAudio } from '../../shared/audio';

const CLICKABLE = 'button, [role="tab"], a[href], summary';
const CHANGEABLE = 'select, input[type="range"], input[type="checkbox"], input[type="radio"]';

export function installUiSounds(root: Document): void {
  // Capture, so a handler that re-renders or stops the event does not silence it.
  root.addEventListener(
    'click',
    (e) => {
      const el = e.target instanceof Element ? e.target.closest(CLICKABLE) : null;
      // A hotbar button casts: the skill is its sound.
      if (el && !el.matches(':disabled') && !el.closest('#hotbar')) gameAudio.play('ui:click');
    },
    true,
  );
  // A slider ticks once when let go, which also lets its new level be heard.
  root.addEventListener(
    'change',
    (e) => {
      if (e.target instanceof Element && e.target.matches(CHANGEABLE)) gameAudio.play('ui:click');
    },
    true,
  );
}

/**
 * Watches which sheets are open: `ui:open` when one appears, `ui:close` when one only goes away. It compares after the
 * current task, so changing sheets (the old one closes, the new one opens) sounds once.
 */
export function panelSounds(open: () => readonly (string | false | null | undefined)[]): void {
  let shown: readonly string[] = [];
  let latest: readonly string[] = [];
  let queued = false;
  const compare = (): void => {
    queued = false;
    const before = shown;
    shown = latest;
    if (latest.some((name) => !before.includes(name))) gameAudio.play('ui:open');
    else if (before.some((name) => !latest.includes(name))) gameAudio.play('ui:close');
  };
  effect(() => {
    latest = open().filter((name): name is string => typeof name === 'string' && name !== '');
    if (queued) return;
    queued = true;
    queueMicrotask(compare);
  });
}
