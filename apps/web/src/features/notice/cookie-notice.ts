// The notice at /play/: a slip of paper with one button and a link to the site's privacy page. Plain DOM, so it works
// over every boot. The site pages have their own copy in their HTML (site/render/layout.ts).
import { markNoticeSeen, noticeSeen } from '../../shared/cookie-notice';
import { lang, t } from '../../shared/i18n';
import { privacyUrl } from '../../site/pages';
import './cookie-notice.css';

export function showCookieNotice(): void {
  if (noticeSeen()) return;

  const box = document.createElement('section');
  box.id = 'cookie-notice';
  box.className = 'plate';
  box.setAttribute('aria-label', t('notice.label'));

  const text = document.createElement('p');
  const link = document.createElement('a');
  link.href = privacyUrl(lang);
  // A new tab: the game stays where it is.
  link.target = '_blank';
  link.rel = 'noopener';
  link.textContent = t('notice.privacy');
  text.append(t('notice.text'), ' ', link);

  const ok = document.createElement('button');
  ok.type = 'button';
  ok.className = 'btn primary';
  ok.dataset['testid'] = 'notice-ok';
  ok.textContent = t('notice.ok');

  box.append(text, ok);
  document.body.append(box);

  // The title screens make room for it (cookie-notice.css), so it never covers a button of theirs.
  const size = new ResizeObserver(() => document.body.style.setProperty('--notice-h', `${box.offsetHeight}px`));
  size.observe(box);
  document.body.classList.add('noticed');
  ok.addEventListener('click', () => {
    markNoticeSeen();
    size.disconnect();
    box.remove();
    document.body.classList.remove('noticed');
    document.body.style.removeProperty('--notice-h');
  });
}
