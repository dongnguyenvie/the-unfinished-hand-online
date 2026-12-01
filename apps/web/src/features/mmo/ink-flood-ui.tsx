// The ink flood's signs (mmo.md §14.11): the plate with the time left and the ink held, and, beside an ink chest, the
// sheet that picks the slot to roll. They read only `InkFlood` signals.
import { t } from '../../shared/i18n';
import { Btn } from './economy-ui';
import { clockText } from './endgame';
import { CHEST_COST, CHEST_SLOTS, type InkFlood } from './ink-flood';
import './ink-flood.css';

function ChestSheet({ f }: { f: InkFlood }) {
  const chest = f.near.value;
  if (chest < 0 || f.dismissed.value === chest) return null;
  const short = f.ink.value < CHEST_COST;
  return (
    <section id="ink-chest" class="plate mmo-ink-chest" aria-label={t('flood.chest.title')}>
      <header>
        <strong>{t('flood.chest.title')}</strong>
        <Btn class="mmo-warning-close" aria-label={t('flood.chest.close')} onClick={() => (f.dismissed.value = chest)}>
          ✕
        </Btn>
      </header>
      <p>{t('flood.chest.cost', { n: CHEST_COST })}</p>
      {short && <p class="mmo-locked">{t('flood.refused.ink', { n: CHEST_COST })}</p>}
      <div class="mmo-ink-slots">
        {CHEST_SLOTS.map(([slot, label]) => (
          <Btn key={slot} class="btn small" data-slot={slot} disabled={short} onClick={() => f.open(slot)}>
            {t(label)}
          </Btn>
        ))}
      </div>
    </section>
  );
}

/** Shown in the signs' column while this zone is flooded. */
export function InkFloodSigns({ f }: { f: InkFlood }) {
  if (!f.active.value) return null;
  const chests = f.chests.value;
  let left = 0;
  for (let i = 0; i < chests; i++) if (!((f.opened.value >> i) & 1)) left++;
  return (
    <>
      <section id="ink-flood" class="plate mmo-ink" aria-label={t('flood.title')}>
        <header>
          <strong>{t('flood.title')}</strong>
          <time>{clockText(f.seconds.value)}</time>
        </header>
        <p>
          <b>{t('flood.hud.ink', { n: f.ink.value })}</b> · {t('flood.hud.chests', { n: left, total: chests })}
        </p>
        <p class="mmo-ink-note">{t('flood.hud.reset')}</p>
      </section>
      <ChestSheet f={f} />
    </>
  );
}
