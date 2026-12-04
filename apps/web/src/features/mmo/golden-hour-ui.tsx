// Golden hour HUD sign (mmo.md §14.12): a small plate under the minimap with the multiplier and the time left. It runs
// for an hour, so it stays out of the middle, where the target, the toasts and the panels are.
import { t } from '../../shared/i18n';
import { clockText } from './endgame';
import { GOLDEN_HOUR_XP_MUL, type GoldenHour } from './golden-hour';
import './golden-hour.css';

export function GoldenHourSign({ g }: { g: GoldenHour }) {
  if (!g.active.value) return null;
  return (
    <div id="golden-hour" class="plate small mmo-golden" title={t('golden.hud.note', { mul: GOLDEN_HOUR_XP_MUL })}>
      <strong>{t('golden.title')}</strong>
      <span>
        ×{GOLDEN_HOUR_XP_MUL} {t('golden.xpTag')}
      </span>
      <time>{clockText(g.seconds.value)}</time>
    </div>
  );
}
