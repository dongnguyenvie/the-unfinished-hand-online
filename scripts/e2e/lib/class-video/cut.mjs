// Cuts a class video from the clips flows/class-video.mjs recorded: the opening, one part for each branch and the end
// card, at the speed they were played. A branch's part is its clip from `in` to `out` under the caption band: its title
// card first, then the caption of each beat from the moment the beat starts. A still freezes one moment and draws it
// nearer, laid over the picture for its time while the game's sound runs on. The parts cross-fade, the game's own music
// and sound are brought to -16 LUFS, and the result is `<videos>/<class>.mp4` (H.264, AAC, 1920x1080 at 30 fps) with a
// contact sheet of one frame a second, `<class>.jpg`.
//
//   node scripts/e2e/lib/class-video/cut.mjs <class>    cut again from the last recording, no stack needed
import { spawnSync } from 'node:child_process';
import { mkdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

import { ROOT } from '../stack.mjs';
import { clipMedia, ff, seconds } from '../video.mjs';
import { BAND, FRAME, renderCards } from './cards.mjs';
import { PICTURE } from './kit.mjs';
import { captionsFor, loadWords, videosDir } from './words.mjs';

export const clipsDir = (cls) => join(ROOT, 'node_modules/.cache/class-video', cls);

const FPS = 30;
/** The loudness the video is set to. */
const LUFS = -16;
/** The cross-fade between parts. */
const XF = 0.4;
const OPENING_S = 2.9;
const END_S = 3.4;
const GAME = 'The Unfinished Hand';
const URL = 'unfinishedhand.birchapps.com/play';
const PART = { min: 17, max: 22 };
const TOTAL = { min: 60, max: 80 };
/** Captions slower to read than this, in characters a second. */
const READ = 18;

const still = ['-c:v', 'libx264', '-preset', 'veryfast', '-crf', '12', '-c:a', 'pcm_s16le', '-r', String(FPS)];

/**
 * The frozen moment `s` of `media` as its own video: zooms from the whole picture to `s.zoom` times round (`s.x`,
 * `s.y`) in a third of a second, holds, and comes back. The source is enlarged first, or `zoompan` shakes.
 */
function zoomed(work, name, media, s) {
  const frame = join(work, `${name}.png`);
  ff(['-ss', s.t.toFixed(3), '-i', media, '-frames:v', '1', frame]);
  const n = Math.round(s.hold * FPS);
  const k = 3;
  const [W, H] = [PICTURE.width, PICTURE.height];
  const share = (at, size) => Math.min(1, Math.max(0, (at - size / (2 * s.zoom)) / (size - size / s.zoom)));
  const ease = (x) => `(0.5-0.5*cos(PI*min(1,max(0,${x}))))`;
  const z = `1+${(s.zoom - 1).toFixed(3)}*min(${ease('on/10')},${ease(`(${n - 1}-on)/8`)})`;
  const out = join(work, `${name}.mkv`);
  ff([
    ...['-i', frame, '-vf'],
    `scale=${W * k}:${H * k}:flags=lanczos,zoompan=z='${z}':x='(iw-iw/zoom)*${share(s.x, W).toFixed(4)}':` +
      `y='(ih-ih/zoom)*${share(s.y, H).toFixed(4)}':d=${n}:s=${W}x${H}:fps=${FPS},format=yuv420p`,
    ...['-c:v', 'libx264', '-preset', 'veryfast', '-crf', '12', out],
  ]);
  return out;
}

/** A branch's part: `{file, len, beats}`; `cards` holds its title card and one band for each beat. */
function branchPart(work, part, media, cards, color) {
  const { marks, scene } = part.clip;
  const len = marks.out - marks.in;
  const beats = scene.beats.map((b) => b.t - marks.in);
  const inputs = ['-ss', marks.in.toFixed(3), '-t', len.toFixed(3), '-i', media];
  const f = ['[0:v]setpts=PTS-STARTPTS[v0]'];
  let n = 0;
  let input = 1;
  const next = () => `[v${++n}]`;
  const lay = (from, rest) => {
    const base = `[v${n}]`;
    f.push(`${base}${from}overlay=${rest}${next()}`);
  };
  scene.stills.forEach((s, i) => {
    const at = s.t - marks.in;
    inputs.push('-i', zoomed(work, `${part.id}-still-${i}`, media, s));
    f.push(
      `[${input}:v]format=yuva420p,fade=t=out:st=${(s.hold - 0.15).toFixed(3)}:d=0.15:alpha=1,` +
        `setpts=PTS-STARTPTS+${at.toFixed(3)}/TB[s${i}]`,
    );
    lay(`[s${i}]`, `eof_action=pass:enable='between(t,${at.toFixed(3)},${(at + s.hold).toFixed(3)})'`);
    input++;
  });
  f.push(`[v${n}]pad=${FRAME.width}:${FRAME.height}:0:${BAND}:color=0x${color.slice(1)}${next()}`);
  // One text at a time: the title card comes once the part before has faded out, with what it had written, and it is
  // gone before the first caption comes.
  beats.forEach((from, i) => {
    const to = i + 1 < beats.length ? beats[i + 1] : len;
    inputs.push('-i', cards.bands[i]);
    lay(`[${input}:v]`, `0:0:enable='between(t,${from.toFixed(3)},${to.toFixed(3)})'`);
    input++;
  });
  inputs.push('-loop', '1', '-framerate', String(FPS), '-t', len.toFixed(3), '-i', cards.title);
  f.push(
    `[${input}:v]format=rgba,fade=t=in:st=${XF}:d=0.15:alpha=1,` +
      `fade=t=out:st=${(beats[0] - 0.25).toFixed(3)}:d=0.25:alpha=1[title]`,
  );
  lay('[title]', `0:0:enable='between(t,${XF},${beats[0].toFixed(3)})'`);
  f.push(`[v${n}]trim=duration=${len.toFixed(3)},format=yuv420p[v]`);
  f.push(`[0:a]asetpts=PTS-STARTPTS,apad,atrim=duration=${len.toFixed(3)}[a]`);
  const file = join(work, `part-${part.id}.mkv`);
  ff([...inputs, '-filter_complex', f.join(';'), '-map', '[v]', '-map', '[a]', ...still, file]);
  return { file, len, beats };
}

/** The opening or the end card: the picture filling the whole frame (its sides cut), the card fading in over it. */
function cardPart(work, part, media, card, len, fadeAt) {
  const wide = Math.round((PICTURE.width * FRAME.height) / PICTURE.height);
  const file = join(work, `part-${part.id}.mkv`);
  ff([
    ...['-ss', part.clip.marks.in.toFixed(3), '-t', len.toFixed(3), '-i', media],
    ...['-loop', '1', '-framerate', String(FPS), '-t', len.toFixed(3), '-i', card],
    ...[
      '-filter_complex',
      `[0:v]setpts=PTS-STARTPTS,scale=${wide}:${FRAME.height}:flags=lanczos,crop=${FRAME.width}:${FRAME.height},` +
        `tpad=stop_mode=clone:stop_duration=1[bg];` +
        `[1:v]format=rgba,fade=t=in:st=${fadeAt}:d=0.3:alpha=1[card];` +
        `[bg][card]overlay=0:0,trim=duration=${len},format=yuv420p[v];` +
        `[0:a]asetpts=PTS-STARTPTS,apad,atrim=duration=${len}[a]`,
    ],
    ...['-map', '[v]', '-map', '[a]', ...still, file],
  ]);
  return { file, len };
}

/** The loudness of `file`'s sound (EBU R128): integrated, true peak and range. */
export function loudness(file) {
  const r = spawnSync(
    'ffmpeg',
    ['-hide_banner', '-nostats', '-i', file, '-vn', '-af', 'ebur128=peak=true', '-f', 'null', '-'],
    { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 },
  );
  const summary = r.stderr.slice(r.stderr.lastIndexOf('Summary:'));
  const value = (re) => Number(summary.match(re)?.[1] ?? NaN);
  return {
    lufs: value(/I:\s+(-?[\d.]+) LUFS/),
    peak: value(/Peak:\s+(-?[\d.]+) dBFS/),
    range: value(/LRA:\s+(-?[\d.]+) LU\b/),
  };
}

/** The sound raised by `gain` dB, its peaks held (at four times the rate, so that those between samples count too). */
const raised = (gain) =>
  `volume=${gain.toFixed(2)}dB,aresample=192000,alimiter=limit=0.75:level=false:attack=3:release=80,aresample=48000`;

/**
 * One gain that brings `mixed` to `LUFS`: the game's own ups and downs stay as they were, and only the loudest blows
 * meet the limiter. What the limiter takes off is measured and given back.
 */
function gainFor(work, mixed) {
  let gain = LUFS - loudness(mixed).lufs;
  const trial = join(work, 'trial.wav');
  ff(['-i', mixed, '-vn', '-af', raised(gain), '-c:a', 'pcm_s16le', trial]);
  gain += LUFS - loudness(trial).lufs;
  return gain;
}

/** Joins the parts with cross-fades into `out`. */
function join_(work, parts, out) {
  const inputs = parts.flatMap((p) => ['-i', p.file]);
  const f = [];
  let [v, a] = ['[0:v]', '[0:a]'];
  let at = 0;
  for (let i = 1; i < parts.length; i++) {
    at += parts[i - 1].len - XF;
    parts[i].start = at;
    f.push(`${v}[${i}:v]xfade=transition=fade:duration=${XF}:offset=${at.toFixed(3)}[v${i}]`);
    f.push(`${a}[${i}:a]acrossfade=d=${XF}:c1=tri:c2=tri[a${i}]`);
    [v, a] = [`[v${i}]`, `[a${i}]`];
  }
  parts[0].start = 0;
  const total = at + parts.at(-1).len;
  const mixed = join(work, 'mixed.mkv');
  f.push(`${v}fade=t=out:st=${(total - 0.4).toFixed(3)}:d=0.4,format=yuv420p[v]`);
  f.push(`${a}afade=t=in:d=0.3,afade=t=out:st=${(total - 0.8).toFixed(3)}:d=0.8[a]`);
  ff([...inputs, '-filter_complex', f.join(';'), '-map', '[v]', '-map', '[a]', ...still, mixed]);
  ff([
    ...['-i', mixed, '-af', raised(gainFor(work, mixed))],
    ...['-c:v', 'libx264', '-preset', 'slow', '-profile:v', 'high', '-pix_fmt', 'yuv420p', '-crf', '21'],
    ...['-maxrate', '14M', '-bufsize', '28M', '-g', String(FPS * 2), '-r', String(FPS)],
    ...['-c:a', 'aac', '-b:a', '192k', '-movflags', '+faststart', out],
  ]);
  return total;
}

/** One frame a second (the middle of it), six to a row. */
function contactSheet(video, out) {
  const n = Math.floor(seconds(video));
  const cols = 6;
  ff([
    ...['-ss', '0.5', '-i', video, '-vf'],
    `fps=1:round=up,scale=480:270:flags=lanczos,tile=${cols}x${Math.ceil(n / cols)}:padding=6:margin=6:color=0x2b1a0c`,
    ...['-frames:v', '1', '-q:v', '3', out],
  ]);
}

/**
 * Cuts the video of `cls` from `manifest` (what the flow recorded; read from the clips folder without one). Returns the
 * facts for the report; `warnings` names what misses the video's rules (lengths, reading speed).
 */
export async function cut(cls, { manifest, out = videosDir() } = {}) {
  const dir = clipsDir(cls);
  manifest ??= JSON.parse(readFileSync(join(dir, 'manifest.json'), 'utf8'));
  const work = join(dir, 'cut');
  mkdirSync(work, { recursive: true });
  mkdirSync(out, { recursive: true });
  const words = loadWords(cls, {}, out);
  const branches = manifest.parts.filter((p) => p.branch);
  const warnings = [];

  const cards = [
    { kind: 'opening', className: words.className, hook: words.hook },
    { kind: 'end', line: words.end, game: GAME, url: URL },
  ];
  const slots = branches.map((part) => {
    // Without a words file the captions are the names of each beat's skills.
    const told =
      words.branches.find((b) => b.id === part.id) ??
      loadWords(cls, { [part.id]: part.clip.scene.beats.map((b) => b.skills) }, out).branches.find(
        (b) => b.id === part.id,
      );
    const texts = captionsFor(told, part.clip.scene.beats);
    const look = { color: part.color, icon: part.icon, name: told.name };
    const slot = { at: cards.length, texts };
    cards.push({ kind: 'title', ...look, idea: told.idea }, ...texts.map((text) => ({ kind: 'band', ...look, text })));
    return slot;
  });
  const files = await renderCards(cards, work);

  const media = (part) => clipMedia(work, part.id, part.clip, { ...PICTURE, fps: FPS, range: 'tv' });
  const find = (id) => manifest.parts.find((p) => p.id === id);
  const parts = [
    { id: 'opening', ...cardPart(work, find('opening'), media(find('opening')), files[0], OPENING_S, 0.1) },
  ];
  const captions = [];
  branches.forEach((part, i) => {
    const { at, texts } = slots[i];
    const bands = files.slice(at + 1, at + 1 + texts.length);
    const made = branchPart(work, part, media(part), { title: files[at], bands }, part.color);
    if (made.len < PART.min || made.len > PART.max) warnings.push(`${part.id} runs ${made.len.toFixed(1)} s`);
    const held = made.beats[0] - XF;
    if (held < 2.8) warnings.push(`${part.id}: its title card holds only ${held.toFixed(1)} s`);
    texts.forEach((text, k) => {
      const long = (made.beats[k + 1] ?? made.len) - made.beats[k];
      const cps = [...text].length / long;
      if (cps > READ) warnings.push(`caption too fast to read (${cps.toFixed(1)} a second): ${text}`);
      captions.push({ part: parts.length, from: made.beats[k], long, text });
    });
    parts.push({ id: part.id, ...made });
  });
  parts.push({ id: 'end', ...cardPart(work, find('end'), media(find('end')), files[1], END_S, 0.15) });

  const mp4 = join(out, `${cls}.mp4`);
  const total = join_(work, parts, mp4);
  if (total < TOTAL.min || total > TOTAL.max) warnings.push(`the video runs ${total.toFixed(1)} s`);
  const sheet = join(out, `${cls}.jpg`);
  contactSheet(mp4, sheet);
  const sound = loudness(mp4);
  if (sound.peak > -1) warnings.push(`the sound's true peak is ${sound.peak} dBFS`);
  const plan = {
    words: words.from,
    parts: parts.map((p) => ({ id: p.id, start: Number(p.start.toFixed(2)), seconds: Number(p.len.toFixed(2)) })),
    captions: captions.map((c) => ({
      at: Number((parts[c.part].start + c.from).toFixed(2)),
      seconds: Number(c.long.toFixed(2)),
      text: c.text,
    })),
  };
  const mb = (statSync(mp4).size / 1024 / 1024).toFixed(1);
  const summary =
    `${total.toFixed(1)} s, ${mb} MB; ${plan.parts.map((p) => `${p.id} ${p.seconds}`).join(', ')}; ` +
    `sound ${sound.lufs} LUFS, true peak ${sound.peak} dBFS, range ${sound.range} LU; words from ${words.from}`;
  console.log(`[class-video] ${summary}`);
  for (const w of warnings) console.log(`[class-video] WARNING ${w}`);
  console.log(`[class-video] ${mp4}\n[class-video] ${sheet}`);
  return { summary, warnings, plan, mp4, sheet, total, sound };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const cls = process.argv[2];
  if (!cls) throw new Error('usage: node scripts/e2e/lib/class-video/cut.mjs <class>');
  const r = await cut(cls);
  console.log(JSON.stringify(r.plan, null, 2));
}
