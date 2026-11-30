// The online list's panel and buttons (mmo.md §11.6, issue 115): heroes in the world, each with Go to (walk there and
// follow), Whisper and Invite to party. It reads only `Online`, `Social` and `AutoWalk` signals.
import { useEffect } from 'preact/hooks';

import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { zoneLabel } from '../../shared/i18n/content-text';
import { hud } from '../world/hud-store';
import type { AutoWalk } from './auto-walk';
import { canGoTo, type Online } from './online';
import type { Social } from './social';
import type { OnlinePlayer } from './social-api';
import { Btn, DetailsButton, Panel } from './social-ui';

/** The small "Online" button beside the chat tabs and in the Social panel. */
export function OnlineButton({ o, id }: { o: Online; id: string }) {
  return (
    <Btn class="btn small" id={id} aria-expanded={o.open} title={t('online.title')} onClick={() => o.toggle()}>
      {t('online.button')}
    </Btn>
  );
}

function Row({
  p,
  s,
  o,
  walk,
  content,
  ownZone,
}: {
  p: OnlinePlayer;
  s: Social;
  o: Online;
  walk: AutoWalk;
  content: ContentText;
  ownZone: string;
}) {
  const zone = zoneLabel(content, p.zoneKey, p.zoneKey);
  const cls = content[`class.${p.class}.name`] ?? p.class;
  const can = canGoTo(p, ownZone);
  const going = walk.state.value?.follow ? walk.state.value.label === p.name : false;
  const busy = s.busy.value;
  return (
    <div class="row mmo-online-row" data-name={p.name} data-same={p.sameZone ? '1' : '0'}>
      <span class="who">
        <span>
          {p.guildTag && <span class="dim">[{p.guildTag}] </span>}
          {p.name}
          {p.party && (
            <b class="mmo-mark party" title={t('online.mark.party')}>
              {' ◆'}
            </b>
          )}
          {p.guild && (
            <b class="mmo-mark guild" title={t('online.mark.guild')}>
              {' ⚑'}
            </b>
          )}
        </span>
        <span class="dim small info">
          {t('hud.level', { level: p.level })} · {cls} · {p.sameZone ? t('online.here', { zone }) : zone}
        </span>
      </span>
      <span class="mmo-actions">
        {going ? (
          <Btn class="btn small on" data-act="goto-stop" onClick={() => walk.stop()}>
            {t('online.stop')}
          </Btn>
        ) : (
          <Btn
            class="btn small primary"
            data-act="goto"
            disabled={!can}
            title={can ? t('online.goToHint', { name: p.name }) : t('online.noWay', { zone })}
            onClick={() => {
              o.goTo(p);
              s.panel.value = '';
            }}
          >
            {t('online.goTo')}
          </Btn>
        )}
        <Btn class="btn small" data-act="whisper" onClick={() => void s.whisper(p.name)}>
          {t('social.player.whisper')}
        </Btn>
        <Btn class="btn small" data-act="party" disabled={busy || p.party} onClick={() => void s.inviteToParty(p.name)}>
          {t('social.player.inviteParty')}
        </Btn>
        <DetailsButton
          s={s}
          name={p.name}
          open={() =>
            s.openPerson({
              characterId: p.characterId,
              name: p.name,
              level: p.level,
              class: p.class,
              zoneKey: p.zoneKey,
              online: true,
            })
          }
        />
      </span>
    </div>
  );
}

/** The panel: our zone instance first, read again every few seconds while it is open. */
export function OnlinePanel({ s, o, walk, content }: { s: Social; o: Online; walk: AutoWalk; content: ContentText }) {
  const open = s.panel.value === 'online';
  useEffect(() => {
    if (open) void o.refresh();
  }, [open, o]);
  if (!open || hud.screen.value !== 'game') return null;
  const players = o.players.value;
  const ownZone = o.zoneKey.value;
  return (
    <Panel s={s} title={t('online.title')} cls="online">
      <p class="dim small">{t('online.hint')}</p>
      {!o.loaded.value ? (
        <p class="dim small">{t('online.loading')}</p>
      ) : players.length === 0 ? (
        <p class="dim small">{t('online.none')}</p>
      ) : (
        <div class="mmo-list mmo-online" data-testid="online-list">
          {players.map((p) => (
            <Row key={p.characterId} p={p} s={s} o={o} walk={walk} content={content} ownZone={ownZone} />
          ))}
        </div>
      )}
    </Panel>
  );
}
