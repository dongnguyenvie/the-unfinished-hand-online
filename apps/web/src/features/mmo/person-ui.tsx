// The Details card (client.md §11.2): one card for a person, opened by "Details" on a friend row, a party-frame row,
// a row of the party tab and a row of the online list. A panel over the HUD with a mouse, a full sheet on touch (like
// the player sheet). It says who they are (level, class, where, party and friend status) and offers what applies:
// Follow first, then Go to, Whisper, the party and friend actions, Duel and Block chat. It is built when it opens and
// redraws on the lists' reads, never per frame.
import { useEffect } from 'preact/hooks';

import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { zoneLabel } from '../../shared/i18n/content-text';
import { hud } from '../world/hud-store';
import type { AutoWalk } from './auto-walk';
import { canGoTo, FOLLOW, type Online } from './online';
import { PARTY_MAX, type Person, type Social } from './social';
import { Btn, RemoveFriend } from './social-ui';
import { chatOpen, touchMode } from './touch-mode';

/** What the card shows of `p`: the row that opened it, brought up to date by the newer lists. */
function view(s: Social, o: Online | null, p: Person) {
  const key = p.name.toLowerCase();
  const same = (n: { name: string }): boolean => n.name.toLowerCase() === key;
  const ov = s.overview.value;
  const party = ov?.party ?? null;
  const self = p.characterId === s.characterId || key === s.name.toLowerCase();
  const row = o?.players.value.find(same) ?? null;
  const member = party?.members.find((m) => m.characterId === p.characterId || same(m)) ?? null;
  const friend = s.friends.value?.friends.find(same) ?? null;
  const level = row?.level ?? member?.level ?? friend?.level ?? p.level;
  const cls = row?.class || member?.class || friend?.class || p.class;
  const zoneKey =
    row?.zoneKey || (member?.online ? member.zoneKey : '') || (friend?.online ? friend.zoneKey : '') || p.zoneKey;
  const online = self || row !== null || (member?.online ?? friend?.online ?? p.online);
  const own = o?.zoneKey.value || s.zoneKey.value;
  const here = self || (row ? row.sameZone : online && zoneKey !== '' && zoneKey === own);
  return {
    self,
    row,
    member,
    friend,
    party,
    level,
    cls,
    zoneKey,
    online,
    here,
    sent: ov?.friendRequestsSent?.some(same) ?? false,
    asks: ov?.friendRequests?.find(same) ?? null,
  };
}

/** The card on `s.person`. `o` is null when the online list is off (no cross-zone follow then). */
export function PersonCard({
  s,
  o,
  walk,
  content,
}: {
  s: Social;
  o: Online | null;
  walk: AutoWalk;
  content: ContentText;
}) {
  const p = s.person.value;
  const name = p?.name ?? '';
  // Opening reads the online list once, so where they are is a few seconds old at most.
  useEffect(() => {
    if (name && o) void o.refresh();
  }, [name, o]);
  if (!p || hud.screen.value !== 'game') return null;
  const v = view(s, o, p);
  const touch = touchMode.value;
  const busy = s.busy.value;
  const close = (): void => {
    s.person.value = null;
  };
  /** A button that hands over to the walk, the chat or a dialog: the card (and the panel under it) close. */
  const away = (run: () => unknown) => () => {
    close();
    s.panel.value = '';
    void run();
  };
  const cls = v.cls ? (content[`class.${v.cls}.name`] ?? v.cls) : '';
  const zone = v.zoneKey ? zoneLabel(content, v.zoneKey, v.zoneKey) : '';
  // The avatar in view, once per draw (a scan of the slots; the card draws on its lists' reads only).
  const seen = v.self || !v.online ? null : (s.findAvatar?.(p.name) ?? null);
  const where = !v.online
    ? t('social.friends.offline')
    : v.here
      ? `${t('person.online')} · ${zone ? t('online.here', { zone }) : ''}${seen ? ` · ${t('person.near')}` : ''}`
      : `${t('person.online')}${zone ? ` · ${zone}` : ''}`;
  const following = walk.state.value?.follow ? walk.state.value.label === p.name : false;
  const ownZone = o?.zoneKey.value ?? '';
  const noWay = !v.here && v.row !== null && !canGoTo(v.row, ownZone);
  const followWhy = !v.online
    ? t('person.why.offline', { name: p.name })
    : noWay
      ? t('online.noWay', { zone })
      : !v.here && !o
        ? t('online.noWay', { zone })
        : '';
  const inParty = v.member !== null;
  const leads = v.party?.leader === s.characterId;
  const full = (v.party?.members.length ?? 0) >= PARTY_MAX;
  const muted = s.isMuted(p.name);
  const tags = [
    inParty && !v.self ? t('online.mark.party') : '',
    v.party && v.member && v.party.leader === v.member.characterId ? t('social.party.leader') : '',
    v.friend ? t('person.tag.friend') : v.sent ? t('person.tag.sent') : v.asks ? t('person.tag.asks') : '',
    v.row?.guild ? t('online.mark.guild') : '',
    muted ? t('person.tag.muted') : '',
  ].filter((x) => x !== '');

  const actions = v.self ? (
    <div class="mmo-actions">
      {inParty && (
        <Btn class="btn small" data-act="leave" disabled={busy} onClick={away(() => s.leaveParty())}>
          {t('social.party.leave')}
        </Btn>
      )}
    </div>
  ) : (
    <div class="mmo-actions">
      {FOLLOW &&
        (following ? (
          <Btn class="btn small on" data-act="follow-stop" onClick={() => walk.stop()}>
            {t('person.followStop')}
          </Btn>
        ) : (
          <Btn
            class="btn small primary"
            data-act="follow"
            disabled={followWhy !== ''}
            title={followWhy || t('person.followHint', { name: p.name })}
            onClick={away(() => s.followPerson(p.name))}
          >
            {t('follow.menu')}
          </Btn>
        ))}
      {v.online && v.here && (
        <Btn
          class="btn small"
          data-act="goto"
          title={t('person.goToHint', { name: p.name })}
          onClick={away(() => s.walkToPerson(p.name))}
        >
          {t('person.goTo')}
        </Btn>
      )}
      {v.online && (
        <Btn
          class="btn small"
          data-act="whisper"
          onClick={away(async () => {
            if ((await s.whisper(p.name)) && touchMode.peek()) chatOpen.value = true;
          })}
        >
          {t('social.player.whisper')}
        </Btn>
      )}
      {inParty
        ? leads && (
            <Btn
              class="btn small"
              data-act="kick"
              disabled={busy}
              onClick={() => void s.kick(v.member?.characterId ?? '')}
            >
              {t('social.party.kick')}
            </Btn>
          )
        : v.online && (
            <Btn
              class="btn small"
              data-act="party"
              disabled={busy || full}
              title={full ? t('person.why.partyFull', { max: PARTY_MAX }) : undefined}
              onClick={() => void s.inviteToParty(p.name)}
            >
              {t('social.player.inviteParty')}
            </Btn>
          )}
      {v.online && s.overview.value?.guild && !v.row?.guild && (
        <Btn class="btn small" data-act="guild" disabled={busy} onClick={() => void s.inviteToGuild(p.name)}>
          {t('social.player.inviteGuild')}
        </Btn>
      )}
      {v.friend ? (
        <RemoveFriend s={s} f={v.friend} />
      ) : v.asks ? (
        <Btn
          class="btn small"
          data-act="friend-accept"
          disabled={busy}
          onClick={() => {
            if (v.asks) void s.answerFriend(v.asks, 'accept');
          }}
        >
          {t('person.acceptFriend')}
        </Btn>
      ) : (
        !v.sent && (
          <Btn class="btn small" data-act="friend" disabled={busy} onClick={() => void s.addFriend(p.name)}>
            {t('social.player.addFriend')}
          </Btn>
        )
      )}
      {v.online && v.here && (
        <Btn
          class="btn small"
          data-act="duel"
          disabled={!seen}
          title={seen ? undefined : t('person.why.duelFar', { name: p.name })}
          onClick={away(() => {
            if (seen) s.confirm.value = { kind: 'duel', pick: seen };
          })}
        >
          {t('social.player.duel')}
        </Btn>
      )}
      <Btn class="btn small" data-act="mute" onClick={() => s.toggleMute(p.name)}>
        {t(muted ? 'social.player.unmute' : 'social.player.mute')}
      </Btn>
    </div>
  );

  return (
    <section
      id="person-card"
      class={`plate mmo-panel mmo-person ${touch ? 'mmo-player-sheet' : ''}`}
      role="dialog"
      aria-label={t('person.detailsOf', { name: p.name })}
      data-testid="person-card"
      data-name={p.name}
      data-online={v.online ? '1' : '0'}
      data-here={v.here ? '1' : '0'}
    >
      <header>
        <h2>
          {p.name} <span class="dim">{t('hud.level', { level: v.level })}</span>
        </h2>
        <Btn class="btn small" data-act="close" aria-label={t('social.close')} onClick={close}>
          ✕
        </Btn>
      </header>
      <div class="body">
        <div class="mmo-person-who">
          <p>
            {cls && <span>{cls} · </span>}
            <span class={`mmo-person-where ${v.online ? 'on' : 'off'}`} data-testid="person-where">
              <i class="mmo-dot" aria-hidden="true" />
              {v.self ? t('person.you') : where}
            </span>
          </p>
          {tags.length > 0 && (
            <p class="mmo-person-tags" data-testid="person-tags">
              {tags.map((tag) => (
                <span class="mmo-person-tag" key={tag}>
                  {tag}
                </span>
              ))}
            </p>
          )}
        </div>
        {actions}
        {!v.self && FOLLOW && !following && followWhy && (
          <p class="dim small" data-testid="person-follow-why">
            {followWhy}
          </p>
        )}
        {following && (
          <p class="dim small" data-testid="person-following">
            {t('follow.badge.following', { name: p.name })}
          </p>
        )}
      </div>
    </section>
  );
}
