// The release notice (docs/specs/client.md §9.8): a plate at the top, no scrim, so Back and Sign out stay usable.
import { t } from '../../shared/i18n';
import { clock, type WatchState } from './version-watch';

export function VersionBanner({ state, onRetry }: { state: WatchState; onRetry: () => void }) {
  if (state.kind === 'idle') return null;
  if (state.kind === 'reloading') {
    return (
      <div class="plate mmo-release" role="status" aria-live="polite" data-testid="release-notice">
        <span class="mmo-reconnect-dot" aria-hidden="true" />
        <span>{t('mmo.version.reloading')}</span>
      </div>
    );
  }
  const slow = state.kind === 'slow';
  return (
    <div class="plate mmo-release" role="status" aria-live="polite" data-testid="release-notice">
      <span class="mmo-reconnect-dot" aria-hidden="true" />
      <div class="mmo-release-text">
        <strong>{t(slow ? 'mmo.version.slowTitle' : 'mmo.version.title')}</strong>
        <span>{slow ? t('mmo.version.slowBody') : t('mmo.version.body', { time: clock(state.left) })}</span>
      </div>
      {slow && (
        <button type="button" class="btn primary" onClick={onRetry}>
          {t('mmo.version.retry')}
        </button>
      )}
    </div>
  );
}
