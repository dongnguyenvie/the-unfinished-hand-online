// The character sheet (C): attributes with their points to spend, and what they add up to. The layout is
// procedural-rpg src/ui/panels.tsx `CharacterPanel` (MIT, THIRD_PARTY_NOTICES.md). The numbers are the server's.
import { content, story } from '@repo/contract';

import { t, type MessageKey } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { hud } from '../world/hud-store';
import { ATTR_KEYS, SHEET, type Economy } from './economy';
import { Btn } from './economy-ui';
import { Panel } from './pencil-panel';
import { text } from './story-text';

const pct = (v: number, d = 0): string => `${(v * 100).toFixed(d)}%`;

function Line({ k, v }: { k: MessageKey; v: string }) {
  return (
    <div>
      <span>{t(k)}</span>
      {v}
    </div>
  );
}

export function CharacterSheetPanel({ e, c }: { e: Economy; c: ContentText }) {
  const s = e.sheet.value;
  const n = (i: number): number => s[i] ?? 0;
  const points = e.points.value;
  const spent = e.attrs.value;
  const classId = (content.CLASS_KEYS as readonly string[]).indexOf(e.classKey);
  const primary = story.CLASS_PRIMARY[classId] ?? 0;
  const resource = text(c, `class.${e.classKey}.resource`);
  const need = n(SHEET.xpToNext);
  return (
    <Panel id="character" side="left" title={t('hud.menu.character')} onClose={() => e.close()}>
      <div class="row">
        <p>
          <strong>{e.ownName}</strong> ·{' '}
          {t('sheet.levelClass', { level: e.level.value, name: text(c, `class.${e.classKey}.name`) })}
        </p>
        <p class="dim">{need > 0 ? t('sheet.xp', { xp: e.xp.value, need }) : t('sheet.maxLevel')}</p>
      </div>
      <p class="dim" id="stat-points">
        {t('economy.stats.points', { n: points })}
      </p>
      <div class="attrs">
        {ATTR_KEYS.map((key, i) => (
          <div class={`attr ${i === primary ? 'primary' : ''}`} key={key} data-attr={key}>
            <div>
              <strong>{text(c, `stat.${key}.name`)}</strong>
              <small>
                {t(`sheet.hint.${key}`)} {spent[i] ? t('sheet.spent', { n: spent[i] ?? 0 }) : ''}
              </small>
            </div>
            <div class="val">{n(SHEET.attrs + i)}</div>
            <Btn
              class="plus"
              data-act="stat"
              data-attr={i}
              aria-label={t('sheet.raise', { name: text(c, `stat.${key}.name`) })}
              disabled={points < 1}
              onClick={() => e.spendStat(i)}
            >
              +
            </Btn>
          </div>
        ))}
      </div>
      <div class="label">{t('sheet.offence')}</div>
      <div class="sheet">
        <Line k="sheet.weapon" v={`${Math.round(n(SHEET.weaponMin))}–${Math.round(n(SHEET.weaponMax))}`} />
        <Line k="sheet.mainBonus" v={`×${n(SHEET.mainMult).toFixed(2)}`} />
        <Line k="sheet.critChance" v={pct(n(SHEET.critChance), 1)} />
        <Line k="sheet.critDamage" v={`+${pct(n(SHEET.critMult) - 1)}`} />
        <Line k="sheet.attackSpeed" v={pct(n(SHEET.attackSpeed) - 1, 1)} />
        <Line k="sheet.cooldowns" v={pct(n(SHEET.cdr))} />
        <div>
          <span>{resource}</span>
          {Math.round(n(SHEET.maxResource))}
        </div>
      </div>
      <div class="label">{t('sheet.defence')}</div>
      <div class="sheet">
        <Line k="hud.health" v={String(hud.maxHp.value)} />
        <Line k="sheet.regen" v={n(SHEET.lifeRegen).toFixed(1)} />
        <Line k="sheet.armor" v={String(Math.round(n(SHEET.armor)))} />
        <Line k="sheet.dodge" v={pct(n(SHEET.dodge), 1)} />
        <Line k="sheet.block" v={pct(n(SHEET.block))} />
        <Line k="sheet.damageTaken" v={pct(n(SHEET.taken))} />
        <Line k="sheet.resistance" v={pct(n(SHEET.resist))} />
        <Line k="sheet.thorns" v={String(Math.round(n(SHEET.thorns)))} />
      </div>
      <div class="label">{t('sheet.fortune')}</div>
      <div class="sheet">
        <Line k="sheet.movement" v={pct(n(SHEET.moveSpeed) - 1)} />
        <Line k="sheet.goldFound" v={`+${pct(n(SHEET.goldFind) - 1)}`} />
        <Line k="sheet.finds" v={`+${pct(n(SHEET.magicFind) - 1)}`} />
        <Line k="sheet.experience" v={`+${pct(n(SHEET.xpMul) - 1)}`} />
      </div>
      <p class="dim">{t('economy.tier.line', { n: e.worldTier.value })}</p>
      {e.sage.value && (
        <div class="mmo-actions">
          <Btn class="btn small" onClick={() => e.respec('stats')}>
            {t('economy.respec.stats')}
          </Btn>
        </div>
      )}
    </Panel>
  );
}
