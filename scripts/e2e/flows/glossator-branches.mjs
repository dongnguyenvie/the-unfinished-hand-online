// The Glossator's three branches, played: `lib/class-branches.mjs` with what the Glossator plays.
import { classBranchesFlow } from '../lib/class-branches.mjs';

/**
 * `learn`: the points a level 15 hero puts in, in an order the tree's gates allow. `cast`: content keys, by name on the
 * bar, in the order they are used (a reading needs a Word on the ground). Flick of the Nib is the trunk's basic, so its
 * ranks stay through every change.
 */
export default classBranchesFlow({
  cls: 'glossator',
  name: 'Glossator',
  branches: {
    sketch_guard: {
      name: 'Sketch-Guard',
      basic: 'Flick of the Nib',
      learn: [
        ['Flick of the Nib', 4],
        ['Draft: Swordsman', 3],
        ['Rub Out', 2],
        ['Draft: Archer', 1],
        ['Form Up', 1],
      ],
      cast: {
        inkflick: 'Flick of the Nib',
        draft_sword: 'Draft: Swordsman',
        draft_archer: 'Draft: Archer',
        form_up: 'Form Up',
        rub_out: 'Rub Out',
      },
    },
    red_pen: {
      name: 'Red-Pen',
      basic: 'Two Strokes',
      learn: [
        ['Two Strokes', 2],
        ['Rubric', 3],
        ['Hand It Back', 2],
        ['Circle It', 1],
        ['Redline', 1],
      ],
      cast: {
        nibstroke: 'Two Strokes',
        rubric: 'Rubric',
        circle: 'Circle It',
        redline: 'Redline',
        hand_back: 'Hand It Back',
        strikethrough: 'Strikethrough',
      },
    },
    blank_page: {
      name: 'Blank Page',
      basic: 'Flick of the Nib',
      learn: [
        ['Write a Word', 3],
        ['Word of Mending', 3],
        ['Stand By You', 2],
        ['Read Aloud', 1],
      ],
      cast: {
        write_word: 'Write a Word',
        word_mending: 'Word of Mending',
        stet_other: 'Stand By You',
        read_aloud: 'Read Aloud',
      },
    },
  },
  ultimate: {
    branch: 'blank_page',
    key: 'palimpsest',
    name: 'Palimpsest',
    learn: [
      ['Write a Word', 2],
      ['Palimpsest', 1],
    ],
  },
  back: {
    branch: 'sketch_guard',
    key: 'first_draft',
    name: 'The First Draft',
    learn: [
      ['Draft: Swordsman', 5],
      ['Draft: Archer', 5],
      ['Rub Out', 3],
      ['Form Up', 1],
      ['The First Draft', 1],
    ],
  },
  borrow: {
    branch: 'red_pen',
    two: [
      ['rubric', 'Rubric'],
      ['circle', 'Circle It'],
    ],
    third: 'Redline',
  },
  // The main index is the row in content/branches.json.
  presets: [
    ['glossator-guard', 'sketch_guard', 3],
    ['glossator-red', 'red_pen', 4],
    ['glossator-blank', 'blank_page', 5],
  ],
});
