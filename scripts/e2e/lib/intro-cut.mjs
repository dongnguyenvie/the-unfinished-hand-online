// Cuts the intro video from the clips flows/intro-video.mjs recorded (lib/recorder.mjs): each segment of the script
// (lib/intro-script.mjs) from its clip, crossfaded in order, at its natural length; the game's own music and sound,
// no voice (`INTRO_VOICE=1` adds the offline Vietnamese voice, macOS `say -v Linh`, and stretches a segment to fit
// its line); the Vietnamese captions burned into the frames (lib/intro-captions.mjs); an optional English WebVTT
// track; an H.264 mp4 and a VP9 WebM small enough for the site, a WebP poster and three stills for the report.
//
//   node scripts/e2e/lib/intro-cut.mjs    cut again from the last recording (node_modules/.cache/intro-video)
import { execFileSync, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

import { MARGIN_BOTTOM, renderCaptions } from './intro-captions.mjs';
import { CLIP_SCENES, SEGMENTS } from './intro-script.mjs';
import { ROOT } from './stack.mjs';

export const CLIPS_DIR = join(ROOT, 'node_modules/.cache/intro-video');
/** The raw material of the last cut: gitignored, outside the committed media. */
export const SOURCE_DIR = join(ROOT, '.local/intro-video-source');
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

/** The voice line of each segment as a 48 kHz WAV, or nulls: no voice unless `INTRO_VOICE=1` (and the voice is there). */
function voices(work) {
  if (process.env.INTRO_VOICE !== '1') return SEGMENTS.map(() => null);
  if (!has('say', ['-v', 'Linh', '-o', join(work, 'probe.aiff'), 'a'])) {
    console.log('[intro-cut] no offline Vietnamese voice (macOS `say -v Linh`): no voice');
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

/**
 * A clip as one file: its frames at a steady 30 fps from the moment it started (`t0`), full length, with the game's
 * sound laid under them at the same clock (silence when the clip has none). No captions, no voice: this is the raw
 * material the cut works from and the source folder keeps.
 */
function clipMedia(work, name, clip) {
  const silent = join(work, `clip-${name}.video.mkv`);
  const file = join(work, `clip-${name}.mkv`);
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
    ...['-f', 'concat', '-safe', '0', '-i', list],
    ...['-vf', `fps=${FPS},scale=1280:720:flags=lanczos,format=yuv420p`],
    ...['-c:v', 'libx264', '-preset', 'veryfast', '-crf', '12', silent],
  ]);
  const len = seconds(silent);
  if (clip.audio && existsSync(clip.audio.file)) {
    // The sound file starts at `audio.t0` (wall clock), the clip at `t0`.
    const as = (clip.t0 - clip.audio.t0) / 1000;
    ff([
      ...['-i', silent, '-i', clip.audio.file],
      ...[
        '-filter_complex',
        `[1:a]aresample=48000,aformat=channel_layouts=stereo,atrim=start=${Math.max(0, as).toFixed(3)},` +
          `asetpts=PTS-STARTPTS,adelay=${Math.round(Math.max(0, -as) * 1000)}:all=1,apad,atrim=duration=${len.toFixed(3)}[a]`,
      ],
      ...['-map', '0:v', '-map', '[a]', '-c:v', 'copy', '-c:a', 'pcm_s16le', file],
    ]);
  } else {
    ff([
      ...['-i', silent, '-f', 'lavfi', '-i', 'anullsrc=r=48000:cl=stereo'],
      ...['-map', '0:v', '-map', '1:a', '-t', len.toFixed(3), '-c:v', 'copy', '-c:a', 'pcm_s16le', file],
    ]);
  }
  return file;
}

/** One segment, exactly `len` seconds: its stretch of the clip (sped up between two marks) and the clip's sound. */
function segment(work, i, seg, len, sources) {
  const src = sources[seg.clip];
  if (!src) throw new Error(`no clip "${seg.clip}" for segment ${i}`);
  const ss = src.marks[seg.mark];
  if (ss === undefined) throw new Error(`clip "${seg.clip}" has no mark "${seg.mark}"`);
  const srcLen = seg.to ? src.marks[seg.to] - ss : len;
  const speed = srcLen / len;
  const file = join(work, `seg-${i}.mkv`);
  // The sound is never sped up: the music plays on at its own pace under a sped-up stretch.
  const audio = `[0:a]aresample=48000,apad,atrim=duration=${len.toFixed(3)},asetpts=PTS-STARTPTS[a]`;
  const video =
    `[0:v]setpts=(PTS-STARTPTS)/${speed.toFixed(5)},fps=${FPS},tpad=stop_mode=clone:stop_duration=${len.toFixed(3)},` +
    `trim=duration=${len.toFixed(3)},setpts=PTS-STARTPTS[v]`;
  ff([
    ...['-ss', ss.toFixed(3), '-t', (srcLen + 1).toFixed(3), '-i', src.file],
    ...['-filter_complex', `${video};${audio}`, '-map', '[v]', '-map', '[a]'],
    ...['-c:v', 'libx264', '-preset', 'veryfast', '-crf', '12', '-c:a', 'pcm_s16le', file],
  ]);
  return { file, speed };
}

/** Captions: one cue per segment, from just after its crossfade in to the middle of the next one. */
function cues(plan, total) {
  return plan.map((p, i) => ({
    seg: p.seg,
    from: p.start + (i === 0 ? 0.6 : XF / 2),
    to: i + 1 < plan.length ? plan[i + 1].start + XF / 2 - 0.05 : total - 0.9,
  }));
}

/**
 * A WebVTT track. The site's English one (the Vietnamese is burned into the picture) puts its cues at the top of the
 * frame (`top`), so they do not cover the burned Vietnamese line at the foot.
 */
function vtt(list, lang, top = false) {
  const body = list.map(
    (c, i) => `${i + 1}\n${vttTime(c.from)} --> ${vttTime(c.to)}${top ? ' line:4% align:center' : ''}\n${c.seg[lang]}`,
  );
  return `WEBVTT\n\n${body.join('\n\n')}\n`;
}

/**
 * Keeps the raw material in `dir` (gitignored): every clip full length with the game's sound and no captions, the
 * sound track of the cut, the clean master (no burned captions, no voice unless `INTRO_VOICE=1`), the caption cues
 * (both WebVTT files, the PNG plates and `cues.json`) and a manifest. A cut from the folder itself (`from`) leaves
 * the clips as they are.
 */
function saveSource({ dir, from, sources, plan, list, caps, clean, length, segs, voice }) {
  const prev = from ? JSON.parse(readFileSync(join(from, 'manifest.json'), 'utf8')) : null;
  mkdirSync(join(dir, 'clips'), { recursive: true });
  rmSync(join(dir, 'captions'), { recursive: true, force: true });
  mkdirSync(join(dir, 'captions'), { recursive: true });
  const clipInfo = prev ? { ...prev.clips } : {};
  for (const [name, src] of Object.entries(sources)) {
    const file = `clips/${name}.mkv`;
    if (resolve(src.file) !== resolve(dir, file)) copyFileSync(src.file, join(dir, file));
    clipInfo[name] = {
      file,
      scene: CLIP_SCENES[name] ?? '',
      seconds: Number(seconds(join(dir, file)).toFixed(2)),
      marks: src.marks,
    };
  }
  for (const [name, c] of Object.entries(clipInfo)) {
    c.segments = plan.flatMap((p, i) => (p.seg.clip === name ? [i] : []));
  }
  copyFileSync(clean, join(dir, 'master-clean.mkv'));
  ff(['-i', clean, '-vn', '-c:a', 'pcm_s16le', join(dir, 'soundtrack.wav')]);
  caps.forEach((c, i) => copyFileSync(c.file, join(dir, 'captions', `caption-${String(i + 1).padStart(2, '0')}.png`)));
  writeFileSync(join(dir, 'captions/intro.vi.vtt'), vtt(list, 'vi'));
  writeFileSync(join(dir, 'captions/intro.en.vtt'), vtt(list, 'en', true));
  const cueRows = list.map((c, i) => ({
    n: i + 1,
    from: Number(c.from.toFixed(3)),
    to: Number(c.to.toFixed(3)),
    png: `captions/caption-${String(i + 1).padStart(2, '0')}.png`,
    size: [caps[i].width, caps[i].height],
    vi: c.seg.vi,
    en: c.seg.en,
  }));
  writeFileSync(join(dir, 'captions/cues.json'), `${JSON.stringify(cueRows, null, 2)}\n`);
  const manifest = {
    made: new Date().toISOString(),
    seconds: Number(length.toFixed(2)),
    voice,
    clips: clipInfo,
    segments: plan.map((p, i) => ({
      index: i + 1,
      clip: p.seg.clip,
      mark: p.seg.mark,
      to: p.seg.to ?? null,
      start: Number(p.start.toFixed(2)),
      seconds: p.len,
      speed: Number(segs[i].speed.toFixed(3)),
      vi: p.seg.vi,
    })),
    files: {
      masterClean: 'master-clean.mkv',
      soundtrack: 'soundtrack.wav',
      captions: 'captions/',
    },
  };
  writeFileSync(join(dir, 'manifest.json'), `${JSON.stringify(manifest, null, 2)}\n`);
  writeFileSync(
    join(dir, 'README.md'),
    `# Intro video, raw material

Written by \`scripts/e2e/lib/intro-cut.mjs\` (docs/debug-kit.md "Re-recording the intro video"). Not in git.

- \`clips/<name>.mkv\`: every recorded clip, full length, 1280x720 at 30 fps, H.264 (crf 12) with the game's own sound
  (PCM 48 kHz) laid under it at the same clock. No captions, no voice, no drawn labels removed: the flow's own
  overlays (labels, hints, cards) are in the picture.
- \`soundtrack.wav\`: the sound of the cut (the game's music and sound, loudness -16 LUFS, with the fades).
- \`master-clean.mkv\`: the final cut with no burned subtitles.
- \`captions/\`: \`intro.vi.vtt\`, \`intro.en.vtt\`, \`cues.json\` (time, text and PNG of each cue) and the PNG plates
  (\`overlay\` them centred, 96 px above the foot: over the game's hotbar and skill bar, for the cue's time).
- \`manifest.json\`: each clip (scene, length, marks, the script segments cut from it) and each segment of the cut.

Cut again without recording (edit \`scripts/e2e/lib/intro-script.mjs\` first, for lengths or text):

    node scripts/e2e/lib/intro-cut.mjs --from .local/intro-video-source
`,
  );
  const mb = (Number(execFileSync('du', ['-sk', dir]).toString().split('\t')[0]) / 1024).toFixed(0);
  return { dir, mb };
}

/**
 * Cuts the video. `clips` is the recorder's manifest (`clips.json`); `from` a source folder instead (what a past cut
 * kept: `clips/<name>.mkv` and `manifest.json`), to cut again without a recording; `report` the run folder for the
 * stills; `keepSource` (default on) the folder for the raw material (`SOURCE_DIR`, `false` to skip). Returns the facts
 * for the report.
 */
export async function cut({ clips, from, report = REPORT, keepSource = process.env.INTRO_KEEP_SOURCE !== '0' } = {}) {
  const work = join(CLIPS_DIR, 'cut');
  mkdirSync(work, { recursive: true });
  mkdirSync(report, { recursive: true });

  /** name -> {file, marks}: each clip as one full-length file with its sound, and where its marks are. */
  const sources = {};
  const used = [...new Set(SEGMENTS.map((s) => s.clip))];
  if (from) {
    const kept = JSON.parse(readFileSync(join(from, 'manifest.json'), 'utf8'));
    for (const name of used) {
      const c = kept.clips[name];
      if (!c) throw new Error(`${from} has no clip "${name}"`);
      sources[name] = { file: join(from, c.file), marks: c.marks };
    }
  } else {
    clips ??= JSON.parse(readFileSync(join(CLIPS_DIR, 'clips.json'), 'utf8'));
    for (const name of Object.keys(clips)) {
      if (clips[name]?.frames?.length)
        sources[name] = { file: clipMedia(work, name, clips[name]), marks: clips[name].marks };
    }
  }

  const vo = voices(work);
  let start = 0;
  const plan = SEGMENTS.map((seg, i) => {
    const len = Math.max(seg.dur, vo[i] ? VOICE_IN + vo[i].len + VOICE_OUT + XF : 0);
    const p = { seg, len, start };
    start += len - XF;
    return p;
  });
  const total = start + XF;

  const segs = plan.map((p, i) => segment(work, i, p.seg, p.len, sources));
  const list = cues(plan, total);
  for (const c of list) {
    const cps = [...c.seg.vi].length / (c.to - c.from);
    if (cps > 18) console.log(`[intro-cut] caption too fast to read (${cps.toFixed(1)} chars/s): ${c.seg.vi}`);
  }
  const caps = await renderCaptions(
    list.map((c) => c.seg.vi),
    work,
  );

  // The clean master (no captions): crossfades, the game's sound (under the voice when there is one), loudness to
  // -16 LUFS, fades at both ends.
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
  const clean = join(work, 'master-clean.mkv');
  ff([
    ...inputs,
    ...['-filter_complex', f.join(';'), '-map', '[v]', '-map', '[a]'],
    ...['-c:v', 'libx264', '-preset', 'veryfast', '-crf', '12', '-c:a', 'pcm_s16le', clean],
  ]);

  // The Vietnamese captions, burned in: each plate centred above the hotbar and skill bar (`MARGIN_BOTTOM`) for its cue.
  const burn = [];
  let vCap = '[0:v]';
  list.forEach((c, k) => {
    const out = k === list.length - 1 ? '[v]' : `[vc${k}]`;
    burn.push(
      `${vCap}[${k + 1}:v]overlay=x=(main_w-overlay_w)/2:y=main_h-overlay_h-${MARGIN_BOTTOM}:` +
        `enable='between(t,${c.from.toFixed(3)},${c.to.toFixed(3)})'${out}`,
    );
    vCap = out;
  });
  const master = join(work, 'master.mkv');
  ff([
    ...['-i', clean, ...caps.flatMap((c) => ['-i', c.file])],
    ...['-filter_complex', burn.join(';'), '-map', '[v]', '-map', '0:a'],
    ...['-c:v', 'libx264', '-preset', 'veryfast', '-crf', '12', '-c:a', 'copy', master],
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

  // Poster: the title card, two seconds in, without the caption (from the first segment, before the captions).
  const posterPng = join(work, 'poster.png');
  ff(['-ss', '2.2', '-i', segs[0].file, '-frames:v', '1', posterPng]);
  const poster = join(OUT, 'intro-poster.webp');
  execFileSync('cwebp', ['-quiet', '-q', '72', posterPng, '-o', poster]);
  copyFileSync(poster, join(report, 'intro-poster.webp'));

  writeFileSync(join(OUT, 'intro.en.vtt'), vtt(list, 'en', true));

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
    `${length.toFixed(1)} s, ${plan.length} segments, voice ${voiced.length ? 'Linh (offline)' : 'none'}, ${list.length} burned captions; ` +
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
  const source = keepSource
    ? saveSource({
        dir: SOURCE_DIR,
        from,
        sources,
        plan,
        list,
        caps,
        clean,
        length,
        segs,
        voice: voiced.length ? 'Linh (offline)' : 'none',
      })
    : null;
  console.log(`[intro-cut] ${summary}`);
  if (source) console.log(`[intro-cut] raw material kept in ${source.dir} (${source.mb} MB)`);
  return {
    summary: source ? `${summary}; source ${source.dir} (${source.mb} MB)` : summary,
    length,
    mp4,
    webm,
    poster,
    stills,
    source,
  };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  // `--from [dir]`: cut again from the kept source folder (default `.local/intro-video-source`), no recording needed.
  const i = process.argv.indexOf('--from');
  const from =
    i < 0
      ? undefined
      : resolve(process.argv[i + 1]?.startsWith('--') ? SOURCE_DIR : (process.argv[i + 1] ?? SOURCE_DIR));
  await cut({ from, keepSource: process.argv.includes('--no-keep-source') ? false : undefined });
}
