// The character sheet (C): attributes with their points to spend, and what they add up to. The layout is
// procedural-rpg src/ui/panels.tsx `CharacterPanel` (MIT, THIRD_PARTY_NOTICES.md). The numbers are the server's.
import { content, story } from '@repo/contract';

import { t, type MessageKey } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { hud } from '../world/hud-store';
import { ATTR_KEYS, SHEET, type Economy } from './economy';
import { Btn } from './economy-ui';
import { GOLDEN_HOUR_XP_MUL, type GoldenHour } from './golden-hour';
import { Panel } from './pencil-panel';
import { SageWay } from './sage-ui';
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

/** The two saved loadouts: a skill bar and the worn gear. Points and ranks are the same in both. */
export function Loadouts({ e, c }: { e: Economy; c: ContentText }) {
  const skillName = (id: number): string => text(c, `skill.${content.SKILL_KEYS[id] ?? ''}.name`);
  return (
    <div data-testid="loadouts">
      <div class="label">{t('sheet.loadouts')}</div>
      {e.loadouts.value.map((lo, i) => (
        <div class="offer mmo-quest" key={i} data-slot={i} data-saved={lo.saved ? '1' : '0'}>
          <strong>{t('sheet.loadout', { n: i + 1 })}</strong>
          <small data-testid="loadout-bar">
            {lo.saved
              ? t('sheet.loadout.holds', {
                  skills: lo.bar.flatMap((id) => (id < 0 ? [] : [skillName(id)])).join(', ') || '—',
                  items: lo.items,
                })
              : t('sheet.loadout.empty')}
          </small>
          <div class="mmo-actions">
            <Btn class="btn small" data-act="loadout-save" onClick={() => e.saveLoadout(i)}>
              {t('sheet.loadout.save')}
            </Btn>
            <Btn
              class="btn small primary"
              data-act="loadout-use"
              disabled={!lo.saved}
              onClick={() => e.switchLoadout(i)}
            >
              {t('sheet.loadout.use')}
            </Btn>
          </div>
        </div>
      ))}
    </div>
  );
}

/** Shown only where the server allows meditation (`MMO_AFK_XP`, off by default). */
function Meditate({ e }: { e: Economy }) {
  const m = e.meditation.value;
  if (!m.allowed) return null;
  return (
    <div data-testid="meditation" data-sitting={m.sitting ? '1' : '0'} data-today={m.todayS}>
      <div class="label">{t('sheet.meditation')}</div>
      <p class="dim">
        {t('sheet.meditation.today', { done: Math.floor(m.todayS / 60), cap: Math.floor(m.capS / 60) })}
      </p>
      <div class="mmo-actions">
        <Btn
          class={`btn small ${m.sitting ? '' : 'primary'}`}
          data-act="meditate"
          onClick={() => e.meditate(!m.sitting)}
        >
          {t(m.sitting ? 'sheet.meditation.stop' : 'sheet.meditation.start')}
        </Btn>
      </div>
    </div>
  );
}

export function CharacterSheetPanel({ e, c, golden }: { e: Economy; c: ContentText; golden?: GoldenHour }) {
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
        {golden?.active.value && <Line k="golden.sheet" v={`×${GOLDEN_HOUR_XP_MUL}`} />}
      </div>
      <Loadouts e={e} c={c} />
      <Meditate e={e} />
      <p class="dim">{t('economy.tier.line', { n: e.worldTier.value })}</p>
      <SageWay e={e} />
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
