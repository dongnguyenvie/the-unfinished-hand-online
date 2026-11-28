// The zone map: the zone's square with the training spots from content (spots.json, P18), each marked with its
// level band, and the hero. World coordinates: zone cell (cx, cz) spans [cx·1024 − 512, cx·1024 + 512).
import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import spots from '../../../../../content/spots.json';
import zones from '../../../../../content/zones.json';

const ZONE_SIZE = 1024;

interface Spot {
  id: string;
  zone: string;
  level: [number, number];
  at: [number, number];
  r: number;
}

/** The spots of zone `key`, with their world positions. */
export function spotsOf(key: string): readonly Spot[] {
  return (spots as unknown as Spot[]).filter((s) => s.zone === key);
}

export function ZoneMap({
  zoneKey,
  hero,
  content,
  onClose,
}: {
  zoneKey: string;
  hero: { x: number; z: number };
  content: ContentText;
  onClose: () => void;
}) {
  const cell = (zones as unknown as { id: string; at?: [number, number] }[]).find((z) => z.id === zoneKey)?.at ?? [
    0, 0,
  ];
  const x0 = cell[0] * ZONE_SIZE - ZONE_SIZE / 2;
  const z0 = cell[1] * ZONE_SIZE - ZONE_SIZE / 2;
  const pct = (v: number, o: number): string => `${(((v - o) / ZONE_SIZE) * 100).toFixed(2)}%`;
  const list = spotsOf(zoneKey);
  return (
    <section class="plate mmo-panel wide" role="dialog" aria-label={t('map.title')} id="zone-map">
      <header>
        <h2>{t('map.title')}</h2>
        <button type="button" class="btn small" aria-label={t('social.close')} onClick={onClose}>
          ✕
        </button>
      </header>
      <div class="body">
        <div class="map-sheet">
          {list.map((s) => (
            <i
              key={s.id}
              class="map-spot"
              data-spot={s.id}
              style={{ left: pct(s.at[0], x0), top: pct(s.at[1], z0) }}
              title={`${content[`spot.${s.id}.name`] ?? s.id} · ${t('map.spot.level', { lo: s.level[0], hi: s.level[1] })}`}
            >
              <b>
                {s.level[0]}–{s.level[1]}
              </b>
            </i>
          ))}
          <u class="map-you" title={t('map.you')} style={{ left: pct(hero.x, x0), top: pct(hero.z, z0) }} />
        </div>
        {list.length === 0 && <p class="mmo-hint">{t('map.none')}</p>}
        <ul class="map-legend">
          {list.map((s) => (
            <li key={s.id}>
              {content[`spot.${s.id}.name`] ?? s.id} — {t('map.spot.level', { lo: s.level[0], hi: s.level[1] })}
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}
