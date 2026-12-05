// Corrections written on the player (docs/content/skill-effects.md §4.10): under the own frame, per writer, the three
// signs (cut, red, ring): a held one filled, a missing one a dashed ghost. Nothing while nobody wrote one.
import { t } from '../../../../shared/i18n';
import { marksOnMe } from './gloss-red';

const TITLE = t('zone.mark.onYou');
const NAMES = [t('zone.mark.cut'), t('zone.mark.red'), t('zone.mark.ring')] as const;
const MISSING = t('zone.mark.missing');
/** The sign of each kind, in a 20 by 20 box centred on (10, 10): two slashes, a drop and a ring with an overshoot. */
const PATHS = [
  'M7 15L9 5M12 15L14 5',
  'M10 3.5c-3 4-5 7-5 9a5 5 0 0 0 10 0c0-2-2-5-5-9z',
  'M14.5 6.5A5.5 5.5 0 1 0 15.5 11.5M14 4.5l2.2 2',
] as const;
const BITS = [1, 2, 4] as const;

function Signs({ kinds }: { kinds: number }) {
  return (
    <svg viewBox="0 0 54 20" aria-hidden="true">
      {BITS.map((bit, i) => {
        const held = (kinds & bit) !== 0;
        return (
          <g key={bit} transform={`translate(${i * 18} 0)`} class={held ? 'held' : 'missing'}>
            <title>{held ? NAMES[i] : `${NAMES[i]}: ${MISSING}`}</title>
            <circle cx="10" cy="10" r="8" class="disc" />
            <path d={PATHS[i]} />
          </g>
        );
      })}
    </svg>
  );
}

export function CorrectionsOnMe() {
  const list = marksOnMe.value;
  if (list.length === 0) return null;
  return (
    <section id="marks" class="plate" aria-label={TITLE} title={TITLE} data-testid="marks-on-me">
      {list.map((m, i) => (
        <div key={i} class={m.fading ? 'fading' : ''}>
          <Signs kinds={m.kinds} />
          <span>{m.name}</span>
        </div>
      ))}
    </section>
  );
}
