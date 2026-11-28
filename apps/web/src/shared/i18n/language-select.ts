// The language picker for plain DOM screens (the online lobby). The pencil title screen has its own in Preact.
import { chooseLang, lang, LANG_NAMES, LANGS, t } from './index';

export function languageSelect(): HTMLSelectElement {
  const select = document.createElement('select');
  select.name = 'lang';
  select.setAttribute('aria-label', t('lang.label'));
  for (const l of LANGS) {
    const option = new Option(LANG_NAMES[l], l, l === lang, l === lang);
    option.lang = l;
    select.append(option);
  }
  select.addEventListener('change', () => chooseLang(select.value as (typeof LANGS)[number]));
  return select;
}
