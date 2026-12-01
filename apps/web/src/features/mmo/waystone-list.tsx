// The zone map's waystones (mmo.md §7.1, issue #239): every zone whose waystone the hero attuned, each with a teleport
// button that says the price before it is pressed. Free from a waystone; from elsewhere the server channels the jump and
// takes the fare. It refuses what it must (a fight, a red name, the level, the purse) with its reason in a toast.
import { content as ids, story } from '@repo/contract';

import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import type { Quests } from './quests';
import { waystoneFare, zoneBit } from './waystones';

export function WaystoneList({
  zoneKey,
  atStone,
  quests,
  gold,
  content,
  onTravel,
}: {
  zoneKey: string;
  atStone: boolean;
  quests: Quests;
  gold: number;
  content: ContentText;
  onTravel: (zx: number, zz: number) => void;
}) {
  // No jump out of a dungeon, rift or other instance: their keys are not `ow:` cells.
  const cell = /^ow:(-?\d+):(-?\d+)$/.exec(zoneKey);
  if (!cell) return null;
  const here = [Number(cell[1]), Number(cell[2])] as const;
  const level = quests.level.value;
  const ways = quests.ways.value;
  const rows: { id: number; zx: number; zz: number; own: boolean; fare: number }[] = [];
  story.ZONE_CELLS.forEach((at, id) => {
    if (!at) return;
    const [zx = 0, zz = 0] = at;
    if (!ways.has(zoneBit(zx, zz))) return;
    const own = zx === here[0] && zz === here[1];
    // At a waystone there is nowhere to go inside the zone.
    if (own && atStone) return;
    rows.push({ id, zx, zz, own, fare: atStone ? 0 : waystoneFare(here, at, level) });
  });
  rows.sort((a, b) => Number(b.own) - Number(a.own) || a.fare - b.fare || a.id - b.id);
  const note = (r: (typeof rows)[number]): string => {
    const need = story.ZONE_MIN_LEVELS[r.id] ?? 1;
    if (level < need) return t('map.way.level', { level: need });
    if (r.fare > gold) return t('map.way.noGold');
    return r.own ? t('map.way.here') : '';
  };
  return (
    <>
      <h3>{t('map.way.title')}</h3>
      {ways.size === 0 ? (
        <p class="mmo-hint">{t('map.way.none')}</p>
      ) : (
        <>
          <p class="mmo-hint map-way-hint">
            {atStone ? t('map.way.hintFree') : t('map.way.hintPaid', { seconds: story.WAYSTONE_CAST_S })}
          </p>
          <ul class="map-list map-ways" data-testid="map-ways">
            {rows.map((r) => (
              <li key={r.id}>
                <span class="map-way-name">
                  {content[`zone.${ids.ZONE_KEYS[r.id] ?? ''}.name`] ?? ''}
                  <small>{note(r)}</small>
                </span>
                <button
                  type="button"
                  class="btn small map-teleport"
                  data-act="map-teleport"
                  data-zone={`ow:${r.zx}:${r.zz}`}
                  onClick={() => onTravel(r.zx, r.zz)}
                >
                  {r.fare > 0 ? t('map.way.teleport', { gold: r.fare }) : t('map.way.free')}
                </button>
              </li>
            ))}
          </ul>
        </>
      )}
    </>
  );
}
