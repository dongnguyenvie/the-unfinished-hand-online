// The mailbox tab inside the market panel.
import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { Economy } from './economy';
import type { MailView } from './economy-api';
import { Btn, ItemIcon, viewName, viewPower, viewRef } from './economy-shared';

export function MailTab({ e, c }: { e: Economy; c: ContentText }) {
  const mail = e.mail.value;
  return (
    <>
      {mail.length === 0 && <p class="mmo-hint">{t('mmo.mail.none')}</p>}
      {mail.map((m: MailView) => (
        <div class="offer" key={m.id}>
          <strong>{t(`mmo.mail.kind.${m.kind}` as 'mmo.mail.kind.gm')}</strong>
          <small>
            {m.gold > 0 ? t('economy.gold', { gold: m.gold }) : ''}
            {m.items.map((i) => (
              <span class="mmo-mail-item" key={i.uid}>
                <ItemIcon item={viewRef(i)} rarity={i.rarity} upgrade={i.upgrade} />
                <span>
                  {viewName(i, c)}
                  {i.uniqueId && <em class="mmo-power">{viewPower(i, c)}</em>}
                </span>
              </span>
            ))}
          </small>
          <Btn class="btn small primary" data-act="claim" data-id={m.id} onClick={() => e.claim(m)}>
            {t('mmo.mail.take')}
          </Btn>
        </div>
      ))}
    </>
  );
}
