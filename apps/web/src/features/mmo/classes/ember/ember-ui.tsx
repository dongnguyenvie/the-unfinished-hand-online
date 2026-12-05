// The Emberwright's plate under the own frame (docs/content/skill-effects.md §4.11): the Kiln's shut door, the Frost-Ink's
// count toward a Freeze and waiting vented Heat, the Storm-Nib's nibs. Nothing for anyone else. It renders when a signal
// changes, never in a frame.
import { t } from '../../../../shared/i18n';
import { kilnHud, nibHud, temperHud, ventHud, type KilnHud, type NibHud, type TemperHud } from './ember-hud';

const ELEMENTS = ['', t('zone.ember.element.1'), t('zone.ember.element.2'), t('zone.ember.element.3')] as const;
const ELEMENT_CLASS = ['', 'fire', 'frost', 'storm'] as const;
/** Bricks drawn at the most; past them the number says the rest. */
const BRICKS = 10;

const tenths = (n: number): string => `scaleX(${n / 10})`;

function Kiln({ k }: { k: KilnHud }) {
  return (
    <div class={`kiln ${k.low ? 'low' : ''} ${k.full ? 'full' : ''}`} data-testid="ember-kiln">
      <h4>{t('zone.ember.kiln.title')}</h4>
      <div class="bricks" aria-hidden="true">
        {Array.from({ length: Math.min(BRICKS, k.casts) }, (_, i) => (
          <i key={i} />
        ))}
        <b>{k.casts}</b>
      </div>
      <p class="gain">
        {k.from > 0 ? t('zone.ember.kiln.wait', { n: k.from }) : t('zone.ember.kiln.vent', { n: k.vent })}
      </p>
      <p class="cost">
        {k.safe > 0 ? t('zone.ember.kiln.safe', { n: k.safe }) : t('zone.ember.kiln.burn', { n: k.burn })}
      </p>
      {k.low && (
        <p class="cost warn">{k.last ? t('zone.ember.kiln.last') : t('zone.ember.kiln.low', { n: k.floor })}</p>
      )}
    </div>
  );
}

function Temper({ s }: { s: TemperHud }) {
  const last = ELEMENT_CLASS[s.last] ?? '';
  return (
    <div class={`temper ${s.ready ? 'ready' : ''} ${s.held ? 'held' : ''}`} data-testid="ember-temper">
      <h4>{t('zone.ember.temper.title')}</h4>
      <div class="pips" aria-label={`${s.count}/${s.target}`}>
        {Array.from({ length: s.target }, (_, i) => (
          <i key={i} class={i < s.count ? 'on' : ''} />
        ))}
        {s.last > 0 && <span class={`element ${last}`}>{ELEMENTS[s.last]}</span>}
      </div>
      <div class="left" aria-hidden="true">
        <i style={{ transform: tenths(s.window) }} />
      </div>
      {s.ready ? (
        <p class="gain">{t('zone.ember.temper.ready')}</p>
      ) : (
        s.cooling > 0 && (
          <p class="cost">{t(s.held ? 'zone.ember.temper.held' : 'zone.ember.temper.cooling', { n: s.cooling })}</p>
        )
      )}
    </div>
  );
}

function Nibs({ s }: { s: NibHud }) {
  return (
    <div class={`nibs ${s.steady ? 'steady' : ''}`} data-testid="ember-nibs">
      <h4>{t('zone.ember.nib.title')}</h4>
      <div class={`pair p${s.pair}`}>
        {[s.first, s.second].map((left, i) => (
          <span key={i} class={left > 0 ? 'nib on' : 'nib'} aria-hidden="true">
            <i style={{ transform: tenths(left) }} />
          </span>
        ))}
        {s.pair > 0 && <em>{s.pair === 1 ? t('zone.ember.nib.joined') : t('zone.ember.nib.far')}</em>}
      </div>
      {s.steady > 0 && <p class="gain">{t('zone.ember.nib.steady', { n: s.steady })}</p>}
      {s.triangle > 0 && <p class={s.triangle > 1 ? 'gain' : 'cost'}>{t('zone.ember.nib.triangle')}</p>}
    </div>
  );
}

export function EmberPlate() {
  const kiln = kilnHud.value;
  const temper = temperHud.value;
  const vent = ventHud.value;
  const nibs = nibHud.value;
  if (!kiln && !temper && !vent && !nibs) return null;
  return (
    <section id="ember" class="plate" data-testid="ember-plate">
      {kiln && <Kiln k={kiln} />}
      {temper && <Temper s={temper} />}
      {vent && (
        <p class="gain vent" data-testid="ember-vent">
          {t('zone.ember.vent', { n: vent.pct, element: ELEMENTS[vent.element] ?? '' })}
        </p>
      )}
      {nibs && <Nibs s={nibs} />}
    </section>
  );
}
