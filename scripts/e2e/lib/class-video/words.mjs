// The words of a class video: `<videos>/words/<class>.json` (`{hook, branches: [{id, name, idea, captions: [{text,
// skills}]}], end, post}`), written apart from the code. Without the file, the game's own Vietnamese names stand in:
// each beat's caption is the names of its skills. And where the videos go: `.local/class-videos` of the main checkout,
// so that every worktree finds the same words and the videos outlive the worktree (`CLASS_VIDEO_DIR` for another).
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

import { ROOT } from '../stack.mjs';

const read = (file) => JSON.parse(readFileSync(join(ROOT, file), 'utf8'));

export function videosDir() {
  if (process.env.CLASS_VIDEO_DIR) return process.env.CLASS_VIDEO_DIR;
  const git = execFileSync('git', ['rev-parse', '--path-format=absolute', '--git-common-dir'], { cwd: ROOT });
  return join(dirname(git.toString().trim()), '.local/class-videos');
}

/** The branch keys of content, in row order (what the skill panel's cards count in). */
export const branchRows = () => read('content/branches.json');

const vietnamese = () => read('content/text/vi.json');

/** The words of `cls`; `beats` are the scenes' own skill lists by branch, for a class without a words file. */
export function loadWords(cls, beats, dir = videosDir()) {
  const vi = vietnamese();
  const className = vi[`class.${cls}.name`];
  const file = join(dir, 'words', `${cls}.json`);
  if (existsSync(file)) return { ...JSON.parse(readFileSync(file, 'utf8')), className, from: file };
  const branches = branchRows()
    .filter((b) => b.class === cls)
    .map(({ id }) => ({
      id,
      name: vi[`branch.${id}.name`],
      idea: vi[`branch.${id}.line`],
      captions: (beats[id] ?? []).map((skills) => ({
        text: skills.map((s) => vi[`skill.${s}.name`]).join(' · '),
        skills,
      })),
    }));
  const hook = vi[`class.${cls}.tagline`];
  return { hook, branches, end: hook, className, from: 'content/text/vi.json' };
}

/** The caption of each beat, in order: the one that names the most of the beat's skills, each used once. */
export function captionsFor(branch, beats) {
  const used = new Set();
  return beats.map((beat) => {
    let best = -1;
    let score = 0;
    branch.captions.forEach((c, i) => {
      const n = c.skills.filter((s) => beat.skills.includes(s)).length;
      if (!used.has(i) && n > score) [best, score] = [i, n];
    });
    if (best < 0) throw new Error(`${branch.id}: no caption names ${beat.skills.join(', ')}`);
    used.add(best);
    return branch.captions[best].text;
  });
}
