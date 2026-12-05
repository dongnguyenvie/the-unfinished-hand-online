// The game's keys (mmo-zone.ts `onKeyDown`, social-ui.tsx's Enter, shared/fullscreen.ts's F10), listed in the Esc menu
// and in Settings. A key that changes there changes here.
import { t, type MessageKey } from '../../shared/i18n';
import { canFullscreen, FULLSCREEN_KEY } from '../../shared/fullscreen';

const KEYS: readonly (readonly [string, MessageKey])[] = [
  ['W A S D', 'keys.move'],
  ['1 2 3 4 5 6', 'keys.skills'],
  ['R F', 'keys.tonics'],
  ['Tab', 'keys.cycleTarget'],
  ['Space', 'keys.evade'],
  ['E', 'keys.interact'],
  ['Alt', 'keys.showLabels'],
  ['C', 'keys.character'],
  ['I', 'keys.bag'],
  ['K', 'keys.tree'],
  ['J', 'keys.journal'],
  ['M', 'keys.map'],
  ['Z', 'keys.autoHunt'],
  ['Enter', 'keys.chat'],
  [FULLSCREEN_KEY, 'keys.fullscreen'],
  ['Esc', 'keys.menu'],
];

/** The reference's keys list (`world/styles/ui.css` `.keys-list`): the keys, then what they do. */
export function KeyList() {
  const full = canFullscreen();
  const rows = KEYS.filter(([, what]) => full || what !== 'keys.fullscreen');
  return (
    <div class="keys-list" data-testid="key-list">
      <Row keys={[t('keys.leftClick')]} what={t('keys.click')} />
      <Row keys={[t('keys.drag')]} what={t('keys.turn')} />
      {rows.map(([keys, what]) => (
        <Row key={what} keys={keys.split(' ')} what={t(what)} />
      ))}
    </div>
  );
}

function Row({ keys, what }: { keys: readonly string[]; what: string }) {
  return (
    <>
      <span class="keys">
        {keys.map((k) => (
          <kbd key={k}>{k}</kbd>
        ))}
      </span>
      <span>{what}</span>
    </>
  );
}
