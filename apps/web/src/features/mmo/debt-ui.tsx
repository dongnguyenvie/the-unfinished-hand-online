// Who wrote Debt on the player, and how much (mmo.md §15.14): up to four lines under the own frame, the most first, in the
// same tally strokes as over a foe's head, and shaking before one lapses. A Bramble's waiting doses are in the same list
// as violet drops; with nothing but doses it is not called Debt. Nothing while nobody wrote.
import { t } from '../../shared/i18n';
import { debtsOnMe } from './branch-fx';

const TITLE = t('zone.debt.onYou');
const DOSE_TITLE = t('zone.dose.onYou');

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

/** `n` doses as drops, a gap after five; past ten the number says the rest. */
function Drops({ n }: { n: number }) {
  const shown = Math.min(10, n);
  const wide = shown * 9 + (shown > 5 ? 4 : 0);
  return (
    <svg viewBox={`0 0 ${wide} 20`} style={{ width: `${wide}px` }} aria-hidden="true">
      {Array.from({ length: shown }, (_, i) => (
        <path key={i} d={`M${i * 9 + (i >= 5 ? 4 : 0) + 4.5} 3q-3.6 6.4-3.6 9.4a3.6 3.6 0 0 0 7.2 0q0-3-3.6-9.4z`} />
      ))}
    </svg>
  );
}

export function DebtsOnMe() {
  const list = debtsOnMe.value;
  if (list.length === 0) return null;
  const doses = list.every((d) => d.venom);
  const title = doses ? DOSE_TITLE : TITLE;
  return (
    <section
      id="debts"
      class={`plate ${doses ? 'doses' : ''}`}
      aria-label={title}
      title={title}
      data-testid="debts-on-me"
    >
      {list.map((d, i) => (
        <div
          key={i}
          class={`${d.count >= 10 ? 'ten' : d.count >= 5 ? 'five' : ''} ${d.fading ? 'fading' : ''} ${d.venom ? 'venom' : ''}`}
        >
          {d.venom ? <Drops n={d.count} /> : <Strokes n={d.count} />}
          <b>{d.count}</b>
          <span>{d.name}</span>
        </div>
      ))}
    </section>
  );
}
