// The class resource on the hero plate (#205, docs/content/classes.md §2.1): a pool is spent, a fill starts empty and
// casts add to it, an overflow (Overheat) holds the fill at the top for a while and then empties it. The look and
// the strings are resolved once per hero; each owner frame only works out the hot state.
import { content, story } from '@repo/contract';

import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { hud } from '../world/hud-store';

/** A fill this full (of an overflowing class) is shown as near the top. */
const NEAR = 0.8;

const css = (c: readonly [number, number, number]): string => `rgb(${c[0]}, ${c[1]}, ${c[2]})`;

export class ResourceBar {
  private overflows = false;
  private main = -1;

  constructor(
    private readonly heroClass: string,
    private readonly text: ContentText,
  ) {
    hud.resHot.value = 0;
    this.build();
  }

  /** The main branch (`BRANCHES` row, -1 none): it may have its own line and overflow. */
  setBranch(main: number): void {
    if (main === this.main) return;
    this.main = main;
    this.build();
  }

  private build(): void {
    const { heroClass, text } = this;
    const row = content.CLASS_KEYS.indexOf(heroClass as (typeof content.CLASS_KEYS)[number]);
    const r = content.CLASS_RESOURCE[row];
    const rules = story.BRANCHES[this.main]?.resource ?? r;
    const name = text[`class.${heroClass}.resource`] ?? t('hud.mana');
    const statusKey = rules && rules.overflow >= 0 ? content.STATUS_KEYS[rules.overflow] : undefined;
    const status = statusKey ? (text[`status.${statusKey}.name`] ?? statusKey) : '';
    this.overflows = status !== '';
    hud.resFill.value = r?.fill ?? false;
    hud.resColor.value = r ? css(r.color) : '#4f86b4';
    hud.resMark.value = rules?.mark ?? 0;
    if (!this.overflows) hud.resHot.value = 0;
    hud.resName.value = name;
    hud.resHotName.value = status;
    const base = t(r?.fill ? 'hud.resource.fill' : 'hud.resource.pool', { name });
    hud.resTitles.value = this.overflows
      ? [base, t('hud.resource.near', { name, status }), t('hud.resource.over', { name, status })]
      : [base, base, base];
  }

  /** One owner frame: at the max an overflowing fill is overflowing (it holds there until it empties). */
  update(resource: number, max: number): void {
    if (!this.overflows) return;
    hud.resHot.value = resource >= max ? 2 : resource >= max * NEAR ? 1 : 0;
  }
}
