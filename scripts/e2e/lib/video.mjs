// ffmpeg helpers the recorded videos share (lib/intro-cut.mjs, lib/class-video/cut.mjs): run ffmpeg, read a length,
// and turn a recorder clip (lib/recorder.mjs) into one file with the game's sound laid under its frames.
import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

export const ff = (args) => {
  const r = spawnSync('ffmpeg', ['-hide_banner', '-loglevel', 'error', '-y', ...args], { encoding: 'utf8' });
  if (r.status !== 0) throw new Error(`ffmpeg ${args.slice(0, 6).join(' ')} ...: ${r.stderr.slice(-1500)}`);
};

export const seconds = (file) =>
  Number(
    execFileSync('ffprobe', ['-v', 'error', '-show_entries', 'format=duration', '-of', 'csv=p=0', file])
      .toString()
      .trim(),
  );

/**
 * A clip as one file, `<work>/clip-<name>.mkv`: its frames at a steady `fps` from the moment it started (`t0`), full
 * length, scaled to `width`x`height`, with the game's sound laid under them at the same clock (silence when the clip
 * has none). No captions, no voice: this is the raw material a cut works from. `range: 'tv'` brings the JPEG frames'
 * full-range colour to the range players expect.
 */
export function clipMedia(work, name, clip, { width, height, fps = 30, range }) {
  const to = range ? `:out_range=${range}` : '';
  const silent = join(work, `clip-${name}.video.mkv`);
  const file = join(work, `clip-${name}.mkv`);
  // CDP's frame time is the moment of drawing; when it is off from the arrival time (another clock), arrival it is.
  const drawn = clip.frames.every((f) => Math.abs(f.t - f.w) < 1000);
  const at = clip.frames.map((f) => ((drawn ? f.t : f.w) - clip.t0) / 1000);
  const lines = ['ffconcat version 1.0'];
  clip.frames.forEach((f, i) => {
    const next = i + 1 < at.length ? at[i + 1] : at[i] + 1 / fps;
    const from = i === 0 ? 0 : at[i];
    lines.push(`file '${f.file}'`, `duration ${Math.max(0.001, next - from).toFixed(4)}`);
  });
  lines.push(`file '${clip.frames.at(-1).file}'`);
  const list = join(work, `clip-${name}.txt`);
  writeFileSync(list, `${lines.join('\n')}\n`);
  ff([
    ...['-f', 'concat', '-safe', '0', '-i', list],
    ...['-vf', `fps=${fps},scale=${width}:${height}:flags=lanczos${to},format=yuv420p`],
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
