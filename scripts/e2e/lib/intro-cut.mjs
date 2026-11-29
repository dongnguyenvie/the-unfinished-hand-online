// Cuts the intro video from the clips flows/intro-video.mjs recorded (lib/recorder.mjs): each segment of the script
// (lib/intro-script.mjs) from its clip, crossfaded in order; the game's sound under an offline Vietnamese voice
// (macOS `say -v Linh`, when it is there; `INTRO_VOICE=0` leaves it out); the WebVTT captions in Vietnamese and
// English; an H.264 mp4 and a VP9 WebM small enough for the site, a WebP poster and three stills for the report.
//
//   node scripts/e2e/lib/intro-cut.mjs    cut again from the last recording (node_modules/.cache/intro-video)
import { execFileSync, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

import { SEGMENTS } from './intro-script.mjs';
import { ROOT } from './stack.mjs';

export const CLIPS_DIR = join(ROOT, 'node_modules/.cache/intro-video');
const OUT = join(ROOT, 'apps/web/public/site');
const REPORT = join(ROOT, 'docs/playtest/runs/intro-video');
const FPS = 30;
/** The crossfade between segments, in seconds. */
const XF = 0.4;
/** Where the voice starts in its segment, and the quiet it keeps before the next one. */
const VOICE_IN = 0.35;
const VOICE_OUT = 0.45;
/** The site's budget for the mp4 (the task asks for under 8 MB). */
const MP4_BYTES = 6.8 * 1024 * 1024;
const AUDIO_KBPS = 96;

const ff = (args) => {
  const r = spawnSync('ffmpeg', ['-hide_banner', '-loglevel', 'error', '-y', ...args], { encoding: 'utf8' });
  if (r.status !== 0) throw new Error(`ffmpeg ${args.slice(0, 6).join(' ')} ...: ${r.stderr.slice(-1500)}`);
};
const seconds = (file) =>
  Number(
    execFileSync('ffprobe', ['-v', 'error', '-show_entries', 'format=duration', '-of', 'csv=p=0', file])
      .toString()
      .trim(),
  );
const has = (cmd, args) => spawnSync(cmd, args, { encoding: 'utf8' }).status === 0;

/** `HH:MM:SS.mmm` for WebVTT. */
const vttTime = (t) => {
  const ms = Math.max(0, Math.round(t * 1000));
  const h = Math.floor(ms / 3_600_000);
  const m = Math.floor((ms % 3_600_000) / 60_000);
  const s = Math.floor((ms % 60_000) / 1000);
  const pad = (n, w = 2) => String(n).padStart(w, '0');
  return `${pad(h)}:${pad(m)}:${pad(s)}.${pad(ms % 1000, 3)}`;
};

/** The voice line of each segment as a 48 kHz WAV, or nulls when there is no offline voice. */
function voices(work) {
  if (process.env.INTRO_VOICE === '0') return SEGMENTS.map(() => null);
  if (!has('say', ['-v', 'Linh', '-o', join(work, 'probe.aiff'), 'a'])) {
    console.log('[intro-cut] no offline Vietnamese voice (macOS `say -v Linh`): captions only');
    return SEGMENTS.map(() => null);
  }
  return SEGMENTS.map((s, i) => {
    const aiff = join(work, `vo-${i}.aiff`);
    const wav = join(work, `vo-${i}.wav`);
    execFileSync('say', ['-v', 'Linh', '-r', '195', '-o', aiff, s.voice ?? s.vi]);
    ff(['-i', aiff, '-ar', '48000', '-ac', '2', wav]);
    return { file: wav, len: seconds(wav) };
  });
}

/** A clip's frames at a steady 30 fps, from the moment it started (`t0`). */
function clipVideo(work, name, clip) {
  const file = join(work, `clip-${name}.mp4`);
  // CDP's frame time is the moment of drawing; when it is off from the arrival time (another clock), arrival it is.
  const drawn = clip.frames.every((f) => Math.abs(f.t - f.w) < 1000);
  const at = clip.frames.map((f) => ((drawn ? f.t : f.w) - clip.t0) / 1000);
  const lines = ['ffconcat version 1.0'];
  clip.frames.forEach((f, i) => {
    const next = i + 1 < at.length ? at[i + 1] : at[i] + 1 / FPS;
    const from = i === 0 ? 0 : at[i];
    lines.push(`file '${f.file}'`, `duration ${Math.max(0.001, next - from).toFixed(4)}`);
  });
  lines.push(`file '${clip.frames.at(-1).file}'`);
  const list = join(work, `clip-${name}.txt`);
  writeFileSync(list, `${lines.join('\n')}\n`);
  ff([
    '-f',
    'concat',
    '-safe',
    '0',
    '-i',
    list,
    '-vf',
    `fps=${FPS},scale=1280:720:flags=lanczos,format=yuv420p`,
    '-c:v',
    'libx264',
    '-preset',
    'veryfast',
    '-crf',
    '12',
    file,
  ]);
  return file;
}

/** One segment, exactly `len` seconds: its stretch of the clip (sped up between two marks) and the clip's sound. */
function segment(work, i, seg, len, clips, videos) {
  const clip = clips[seg.clip];
  if (!clip) throw new Error(`no clip "${seg.clip}" for segment ${i}`);
  const ss = clip.marks[seg.mark];
  if (ss === undefined) throw new Error(`clip "${seg.clip}" has no mark "${seg.mark}"`);
  const srcLen = seg.to ? clip.marks[seg.to] - ss : len;
  const speed = srcLen / len;
  const file = join(work, `seg-${i}.mkv`);
  const args = ['-ss', ss.toFixed(3), '-t', (srcLen + 1).toFixed(3), '-i', videos[seg.clip]];
  let audio;
  if (clip.audio && existsSync(clip.audio.file)) {
    // The sound file starts at `audio.t0` (wall clock), the clip at `t0`. The sound is never sped up: the music
    // plays on at its own pace under a sped-up stretch.
    const as = ss + (clip.t0 - clip.audio.t0) / 1000;
    args.push('-i', clip.audio.file);
    audio =
      `[1:a]aresample=48000,aformat=channel_layouts=stereo,atrim=start=${Math.max(0, as).toFixed(3)},` +
      `asetpts=PTS-STARTPTS,adelay=${Math.round(Math.max(0, -as) * 1000)}:all=1,apad,atrim=duration=${len.toFixed(3)}[a]`;
  } else {
    audio = `anullsrc=r=48000:cl=stereo,atrim=duration=${len.toFixed(3)}[a]`;
  }
  const video =
    `[0:v]setpts=(PTS-STARTPTS)/${speed.toFixed(5)},fps=${FPS},tpad=stop_mode=clone:stop_duration=${len.toFixed(3)},` +
    `trim=duration=${len.toFixed(3)},setpts=PTS-STARTPTS[v]`;
  ff([
    ...args,
    '-filter_complex',
    `${video};${audio}`,
    '-map',
    '[v]',
    '-map',
    '[a]',
    '-c:v',
    'libx264',
    '-preset',
    'veryfast',
    '-crf',
    '12',
    '-c:a',
    'pcm_s16le',
    file,
  ]);
  return { file, speed };
}

/** Captions: one cue per segment, from just after its crossfade in to the middle of the next one. */
function vtt(lang, plan, total) {
  const cues = plan.map((p, i) => {
    const from = p.start + (i === 0 ? 0.3 : XF / 2);
    const to = i + 1 < plan.length ? plan[i + 1].start + XF / 2 - 0.05 : total - 0.2;
    return `${i + 1}\n${vttTime(from)} --> ${vttTime(to)}\n${p.seg[lang]}`;
  });
  return `WEBVTT\n\n${cues.join('\n\n')}\n`;
}

/**
 * Cuts the video. `clips` is the recorder's manifest (`clips.json`), `report` the run folder for the stills.
 * Returns the facts for the report.
 */
export async function cut({ clips, report = REPORT } = {}) {
  clips ??= JSON.parse(readFileSync(join(CLIPS_DIR, 'clips.json'), 'utf8'));
  const work = join(CLIPS_DIR, 'cut');
  mkdirSync(work, { recursive: true });
  mkdirSync(report, { recursive: true });

  const vo = voices(work);
  let start = 0;
  const plan = SEGMENTS.map((seg, i) => {
    const len = Math.max(seg.dur, vo[i] ? VOICE_IN + vo[i].len + VOICE_OUT + XF : 0);
    const p = { seg, len, start };
    start += len - XF;
    return p;
  });
  const total = start + XF;

  const used = [...new Set(SEGMENTS.map((s) => s.clip))];
  const videos = Object.fromEntries(used.map((name) => [name, clipVideo(work, name, clips[name])]));
  const segs = plan.map((p, i) => segment(work, i, p.seg, p.len, clips, videos));

  // The master: crossfades, the game's sound ducked under the voice, loudness to -16 LUFS, fades at both ends.
  const inputs = segs.flatMap((s) => ['-i', s.file]);
  const voiced = plan.map((p, i) => (vo[i] ? { i, at: p.start + VOICE_IN } : null)).filter(Boolean);
  for (const v of voiced) inputs.push('-i', vo[v.i].file);
  const f = [];
  let vPrev = '[0:v]';
  let aPrev = '[0:a]';
  for (let i = 1; i < segs.length; i++) {
    const vOut = i === segs.length - 1 ? '[vx]' : `[v${i}]`;
    const aOut = i === segs.length - 1 ? '[ax]' : `[a${i}]`;
    f.push(`${vPrev}[${i}:v]xfade=transition=fade:duration=${XF}:offset=${plan[i].start.toFixed(3)}${vOut}`);
    f.push(`${aPrev}[${i}:a]acrossfade=d=${XF}:c1=tri:c2=tri${aOut}`);
    vPrev = vOut;
    aPrev = aOut;
  }
  f.push(`[vx]fade=t=in:d=0.6,fade=t=out:st=${(total - 0.9).toFixed(3)}:d=0.9,format=yuv420p[v]`);
  if (voiced.length) {
    voiced.forEach((v, k) => {
      const ms = Math.round(v.at * 1000);
      f.push(`[${segs.length + k}:a]adelay=${ms}:all=1[vo${k}]`);
    });
    f.push(
      `${voiced.map((_, k) => `[vo${k}]`).join('')}amix=inputs=${voiced.length}:normalize=0,apad,atrim=duration=${total.toFixed(3)},asplit=2[voice][key]`,
    );
    f.push('[ax]volume=2.2[game]');
    f.push('[game][key]sidechaincompress=threshold=0.015:ratio=10:attack=30:release=500:makeup=1[duck]');
    f.push('[duck][voice]amix=inputs=2:normalize=0[mix]');
  } else {
    f.push('[ax]volume=2.2[mix]');
  }
  f.push(
    `[mix]loudnorm=I=-16:TP=-1.5:LRA=11,aresample=48000,afade=t=in:d=0.6,afade=t=out:st=${(total - 0.9).toFixed(3)}:d=0.9[a]`,
  );
  const master = join(work, 'master.mkv');
  ff([
    ...inputs,
    '-filter_complex',
    f.join(';'),
    '-map',
    '[v]',
    '-map',
    '[a]',
    '-c:v',
    'libx264',
    '-preset',
    'veryfast',
    '-crf',
    '12',
    '-c:a',
    'pcm_s16le',
    master,
  ]);
  const length = seconds(master);

  // The site's files: two passes each, to a bitrate that keeps the mp4 inside its budget.
  const vKbps = Math.floor((MP4_BYTES * 8) / 1000 / length - AUDIO_KBPS - 8);
  const mp4 = join(OUT, 'intro-vi.mp4');
  const webm = join(OUT, 'intro-vi.webm');
  const x264 = [
    '-c:v',
    'libx264',
    '-preset',
    'slow',
    '-profile:v',
    'high',
    '-pix_fmt',
    'yuv420p',
    '-b:v',
    `${vKbps}k`,
    '-maxrate',
    `${Math.round(vKbps * 1.6)}k`,
    '-bufsize',
    `${vKbps * 3}k`,
    '-g',
    String(FPS * 4),
    '-passlogfile',
    join(work, 'x264'),
  ];
  ff(['-i', master, ...x264, '-pass', '1', '-an', '-f', 'null', '/dev/null']);
  ff(['-i', master, ...x264, '-pass', '2', '-c:a', 'aac', '-b:a', `${AUDIO_KBPS}k`, '-movflags', '+faststart', mp4]);
  const vp9 = [
    '-c:v',
    'libvpx-vp9',
    '-b:v',
    `${Math.round(vKbps * 0.8)}k`,
    '-row-mt',
    '1',
    '-deadline',
    'good',
    '-cpu-used',
    '2',
    '-g',
    String(FPS * 4),
    '-pix_fmt',
    'yuv420p',
    '-passlogfile',
    join(work, 'vp9'),
  ];
  ff(['-i', master, ...vp9, '-pass', '1', '-an', '-f', 'null', '/dev/null']);
  ff(['-i', master, ...vp9, '-pass', '2', '-c:a', 'libopus', '-b:a', '80k', webm]);

  // Poster: the title card, two seconds in.
  const posterPng = join(work, 'poster.png');
  ff(['-ss', '2.2', '-i', master, '-frames:v', '1', posterPng]);
  const poster = join(OUT, 'intro-poster.webp');
  execFileSync('cwebp', ['-quiet', '-q', '72', posterPng, '-o', poster]);
  copyFileSync(poster, join(report, 'intro-poster.webp'));

  writeFileSync(join(OUT, 'intro.vi.vtt'), vtt('vi', plan, length));
  writeFileSync(join(OUT, 'intro.en.vtt'), vtt('en', plan, length));

  // Stills for the report: the middle of the fight, the camera turn and the market.
  const stills = [];
  for (const [name, at] of [
    ['combat', 'combat'],
    ['camera-rotate', 'rotate'],
    ['market', 'market'],
  ]) {
    const p = plan.find((x) => x.seg.mark === at);
    const file = `still-${name}.jpg`;
    ff(['-ss', (p.start + p.len / 2).toFixed(3), '-i', master, '-frames:v', '1', '-q:v', '3', join(report, file)]);
    stills.push(file);
  }

  const mb = (file) => (statSync(file).size / 1024 / 1024).toFixed(2);
  const summary =
    `${length.toFixed(1)} s, ${plan.length} segments, voice ${voiced.length ? 'Linh (offline)' : 'none'}; ` +
    `intro-vi.mp4 ${mb(mp4)} MB (H.264 ${vKbps} kbps), intro-vi.webm ${mb(webm)} MB (VP9), ` +
    `poster ${Math.round(statSync(poster).size / 1024)} KB; stills ${stills.join(', ')}`;
  writeFileSync(
    join(work, 'plan.json'),
    JSON.stringify(
      plan.map((p, i) => ({ mark: p.seg.mark, start: p.start, len: p.len, speed: segs[i].speed })),
      null,
      2,
    ),
  );
  console.log(`[intro-cut] ${summary}`);
  return { summary, length, mp4, webm, poster, stills };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  await cut();
}
