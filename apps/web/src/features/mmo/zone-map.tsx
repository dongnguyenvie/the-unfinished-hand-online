// The zone map: the zone's square with the training spots from content (spots.json, P18), each marked with its
// level band, and the hero. World coordinates: zone cell (cx, cz) spans [cx·1024 − 512, cx·1024 + 512).
import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import type { Mark } from './quests';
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

interface ZoneDef {
  id: string;
  at?: [number, number];
}

/** The content zone of a room key `ow:<cx>:<cz>` (mmo.md §4): its id and grid cell. */
export function zoneOfKey(key: string): { id: string; cell: [number, number] } | null {
  const m = /^ow:(-?\d+):(-?\d+)$/.exec(key);
  if (!m) return null;
  const cell: [number, number] = [Number(m[1]), Number(m[2])];
  const z = (zones as unknown as ZoneDef[]).find((d) => d.at && d.at[0] === cell[0] && d.at[1] === cell[1]);
  return z ? { id: z.id, cell } : null;
}

/** The training spots of a zone id. */
export function spotsOf(id: string): readonly Spot[] {
  return (spots as unknown as Spot[]).filter((s) => s.zone === id);
}

export function ZoneMap({
  zoneKey,
  hero,
  content,
  marks,
  onClose,
}: {
  zoneKey: string;
  hero: { x: number; z: number };
  content: ContentText;
  /** Where the quests point. */
  marks: readonly Mark[];
  onClose: () => void;
}) {
  const zone = zoneOfKey(zoneKey);
  const cell = zone?.cell ?? [0, 0];
  const x0 = cell[0] * ZONE_SIZE - ZONE_SIZE / 2;
  const z0 = cell[1] * ZONE_SIZE - ZONE_SIZE / 2;
  const pct = (v: number, o: number): string => `${(((v - o) / ZONE_SIZE) * 100).toFixed(2)}%`;
  const list = zone ? spotsOf(zone.id) : [];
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
          {marks.map((m, i) => (
            <s
              key={i}
              class="map-quest"
              data-testid="map-quest"
              style={{ left: pct(m.x, x0), top: pct(m.z, z0) }}
              title={m.label}
            >
              {i + 1}
            </s>
          ))}
          <u class="map-you" title={t('map.you')} style={{ left: pct(hero.x, x0), top: pct(hero.z, z0) }} />
        </div>
        {list.length === 0 && <p class="mmo-hint">{t('map.none')}</p>}
        {marks.length > 0 && (
          <>
            <h3>{t('map.quests')}</h3>
            <ol class="map-legend">
              {marks.map((m, i) => (
                <li key={i}>{m.label}</li>
              ))}
            </ol>
          </>
        )}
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
