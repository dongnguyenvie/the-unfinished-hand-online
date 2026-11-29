// The intro video (home page and How to play): a Vietnamese tour of the game, recorded and cut by
// `pnpm e2e intro-video` (docs/debug-kit.md) into public/site. No voice: the Vietnamese captions are burned into the
// picture, so no caption track is on by default (it would double the burned text). English pages offer an English
// track, off until the reader picks it (the *CC* button). Nothing loads before the reader presses play
// (`preload="none"`, a poster) and it never plays by itself.
import { esc, prose } from './html.ts';
import { type Ctx, siteFile } from './layout.ts';

/** The files' names in public/site (served through `siteFile`), as the cut writes them (scripts/e2e/lib/intro-cut.mjs). */
export const INTRO_VIDEO = {
  webm: 'intro-vi.webm',
  mp4: 'intro-vi.mp4',
  poster: 'intro-poster.webp',
  captionsEn: 'intro.en.vtt',
  width: 1280,
  height: 720,
} as const;

/** A section with a heading, the video and its caption. `id` names the section for its heading and links. */
export function introVideo(c: Ctx, id: string, cls = ''): string {
  const v = c.s.video;
  // Never `default`: the Vietnamese captions are in the picture. English pages get the English translation, off.
  const track =
    c.lang === 'en'
      ? `<track kind="captions" srclang="en" label="${esc(v.track)}" src="${siteFile(c, INTRO_VIDEO.captionsEn)}">`
      : '';
  return `<section class="intro-video${cls ? ` ${cls}` : ''}" id="${id}" aria-labelledby="${id}-title">
  <h2 id="${id}-title">${esc(v.title)}</h2>
  <figure class="video-frame">
    <video controls preload="none" playsinline poster="${siteFile(c, INTRO_VIDEO.poster)}" width="${INTRO_VIDEO.width}" height="${INTRO_VIDEO.height}" aria-label="${esc(v.label)}" aria-describedby="${id}-caption">
      <source src="${siteFile(c, INTRO_VIDEO.webm)}" type='video/webm; codecs="vp9, opus"'>
      <source src="${siteFile(c, INTRO_VIDEO.mp4)}" type="video/mp4">
      ${track}
      <a href="${siteFile(c, INTRO_VIDEO.mp4)}">${esc(v.download)}</a>
    </video>
    <figcaption id="${id}-caption">${prose(v.caption)}</figcaption>
  </figure>
</section>`;
}
