// The Glossator's three branches, played: lib/class-branches.mjs with the Glossator's rows.
import { classBranches } from '../lib/class-branches.mjs';

/** Flick of the Nib is the trunk's basic, so its ranks stay through every change of branch. */
export default classBranches({
  cls: 'glossator',
  title: "The Glossator's branches: chosen, played, changed, borrowed from and kept over a reload.",
  branches: [
    {
      key: 'sketch_guard',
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
    {
      key: 'red_pen',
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
    {
      key: 'blank_page',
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
  ],
  // Rub Out erases a soldier, and a reading needs a Word on the ground.
  prep: { rub_out: 'Draft: Swordsman', read_aloud: 'Write a Word' },
  showcase: 'Form Up',
  ultimate: {
    learn: [
      ['Write a Word', 2],
      ['Palimpsest', 1],
    ],
    name: 'Palimpsest',
    key: 'palimpsest',
  },
  repick: {
    learn: [
      ['Two Strokes', 3],
      ['Rubric', 4],
      ['Hand It Back', 3],
      ['Circle It', 2],
      ['The Red Pen', 1],
    ],
    name: 'The Red Pen',
    key: 'redpen',
    slot: 5,
  },
  borrow: {
    take: [
      ['Draft: Swordsman', 'draft_sword', 1],
      ['Rub Out', 'rub_out', 3],
    ],
    third: 'Blot',
    thirdSlot: 4,
  },
  presets: [
    ['glossator-guard', 0],
    ['glossator-red', 1],
    ['glossator-blank', 2],
  ],
});
