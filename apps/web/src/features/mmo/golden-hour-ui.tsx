// Golden hour HUD sign (mmo.md §14.12): a small plate showing the multiplier and time left while golden hour runs.
// Reads only `GoldenHour` signals; non-interactive so it never covers controls on a phone.
import { t } from '../../shared/i18n';
import { clockText } from './endgame';
import { GOLDEN_HOUR_XP_MUL, type GoldenHour } from './golden-hour';
import './golden-hour.css';

/** Shown in the signs' column while golden hour runs. */
export function GoldenHourSign({ g }: { g: GoldenHour }) {
  if (!g.active.value) return null;
  return (
    <section id="golden-hour" class="plate mmo-golden" aria-label={t('golden.title')}>
      <header>
        <strong>{t('golden.title')}</strong>
        <span class="mmo-golden-mul">
          ×{GOLDEN_HOUR_XP_MUL} {t('golden.xpTag')}
        </span>
        <time>{clockText(g.seconds.value)}</time>
      </header>
      <p class="mmo-golden-note">{t('golden.hud.note', { mul: GOLDEN_HOUR_XP_MUL })}</p>
    </section>
  );
}
