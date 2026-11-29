// The intro video (home page and How to play): a Vietnamese tour of the game, recorded and cut by
// `pnpm e2e intro-video` (docs/debug-kit.md) into public/site. Nothing loads before the reader presses play
// (`preload="none"`, a poster), it never plays by itself, and it carries Vietnamese and English captions: the track
// in the page's language is the one shown.
import { esc, prose } from './html.ts';
import type { Ctx } from './layout.ts';

/** The files in public/site, as the cut writes them (scripts/e2e/lib/intro-cut.mjs). */
export const INTRO_VIDEO = {
  webm: '/site/intro-vi.webm',
  mp4: '/site/intro-vi.mp4',
  poster: '/site/intro-poster.webp',
  captions: { vi: '/site/intro.vi.vtt', en: '/site/intro.en.vtt' },
  width: 1280,
  height: 720,
} as const;

/** A section with a heading, the video and its caption. `id` names the section for its heading and links. */
export function introVideo(c: Ctx, id: string, cls = ''): string {
  const v = c.s.video;
  const order = c.lang === 'vi' ? (['vi', 'en'] as const) : (['en', 'vi'] as const);
  const tracks = order.map(
    (lang) =>
      `<track kind="captions" srclang="${lang}" label="${esc(v.tracks[lang])}" src="${INTRO_VIDEO.captions[lang]}"${lang === c.lang ? ' default' : ''}>`,
  );
  return `<section class="intro-video${cls ? ` ${cls}` : ''}" id="${id}" aria-labelledby="${id}-title">
  <h2 id="${id}-title">${esc(v.title)}</h2>
  <figure class="video-frame">
    <video controls preload="none" playsinline poster="${INTRO_VIDEO.poster}" width="${INTRO_VIDEO.width}" height="${INTRO_VIDEO.height}" aria-label="${esc(v.label)}" aria-describedby="${id}-caption">
      <source src="${INTRO_VIDEO.webm}" type='video/webm; codecs="vp9, opus"'>
      <source src="${INTRO_VIDEO.mp4}" type="video/mp4">
      ${tracks.join('\n      ')}
      <a href="${INTRO_VIDEO.mp4}">${esc(v.download)}</a>
    </video>
    <figcaption id="${id}-caption">${prose(v.caption)}</figcaption>
  </figure>
</section>`;
}
