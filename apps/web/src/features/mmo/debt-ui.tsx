// Who wrote Debt on the player, and how much (mmo.md §15.14): up to four lines under the own frame, the most first, in the
// same tally strokes as over a foe's head, and shaking before one lapses. Nothing while nobody did.
import { t } from '../../shared/i18n';
import { debtsOnMe } from './branch-fx';

const TITLE = t('zone.debt.onYou');

/** The strokes of `n` in fives, the fifth across the four; past ten the number says the rest. */
function Strokes({ n }: { n: number }) {
  const shown = Math.min(10, n);
  const groups = Math.ceil(shown / 5);
  return (
    <svg viewBox={`0 0 ${groups * 26} 20`} style={{ width: `${groups * 26}px` }} aria-hidden="true">
      {Array.from({ length: shown }, (_, i) => {
        const x = Math.floor(i / 5) * 26;
        return i % 5 === 4 ? (
          <path key={i} d={`M${x + 1} 16L${x + 23} 5`} />
        ) : (
          <path key={i} d={`M${x + 5 + (i % 5) * 5} 3l-1 15`} />
        );
      })}
    </svg>
  );
}

export function DebtsOnMe() {
  const list = debtsOnMe.value;
  if (list.length === 0) return null;
  return (
    <section id="debts" class="plate" aria-label={TITLE} title={TITLE} data-testid="debts-on-me">
      {list.map((d, i) => (
        <div key={i} class={`${d.count >= 10 ? 'ten' : d.count >= 5 ? 'five' : ''} ${d.fading ? 'fading' : ''}`}>
          <Strokes n={d.count} />
          <b>{d.count}</b>
          <span>{d.name}</span>
        </div>
      ))}
    </section>
  );
}
