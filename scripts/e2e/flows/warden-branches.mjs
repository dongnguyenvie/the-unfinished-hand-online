// The Warden's three branches, played: lib/class-branches.mjs has the steps.
import { classBranches } from '../lib/class-branches.mjs';

export default classBranches({
  title: "The Warden's branches: chosen, played, changed, borrowed from and kept over a reload.",
  hero: 'Aria',
  cls: 'warden',
  branches: [
    {
      key: 'wall',
      name: 'The Wall',
      basic: 'Shield Bash',
      look: 'Keep the Door',
      /** The points a level 15 hero puts in, in an order the tree's gates allow. */
      learn: [
        ['Shield Bash', 4],
        ['Shield Wall', 1],
        ['Keep the Door', 2],
        ['Rallying Cry', 1],
        ['Earthsplitter', 1],
      ],
      /** Content keys, by name on the bar. */
      cast: {
        bash: 'Shield Bash',
        rally: 'Rallying Cry',
        shieldwall: 'Shield Wall',
        earthsplitter: 'Earthsplitter',
        keep_door: 'Keep the Door',
      },
    },
    {
      key: 'debt_ledger',
      name: 'Debt Ledger',
      basic: 'Write It Down',
      learn: [
        ['Write It Down', 4],
        ['Reaping', 1],
        ['Whirl', 1],
        ['Call It In', 1],
        ['Leap', 1],
      ],
      cast: { debt_cut: 'Write It Down', reaping: 'Reaping', call_in: 'Call It In', leap: 'Leap', whirl: 'Whirl' },
    },
    {
      key: 'cinder_oath',
      name: 'Cinder Oath',
      basic: 'Cinder Stroke',
      learn: [
        ['Cinder Stroke', 4],
        ['Pyre Line', 2],
        ['Take Up the Fire', 2],
        ['Gather the Line', 1],
        ['Hearthfire Brand', 1],
      ],
      cast: {
        cinderstroke: 'Cinder Stroke',
        pyreline: 'Pyre Line',
        hauling: 'Gather the Line',
        take_fire: 'Take Up the Fire',
        brand: 'Hearthfire Brand',
      },
    },
  ],
  late: {
    title: 'Level 30: Avalanche, the ultimate of the Cinder Oath',
    learn: [
      ['Pyre Line', 3],
      ['Avalanche', 1],
    ],
    place: [['Avalanche', 1]],
    cast: { avalanche: 'Avalanche' },
  },
  back: {
    title: 'Back to the Debt Ledger at the sage, now at a price; Page-Ripper',
    branch: 1,
    learn: [
      ['Write It Down', 4],
      ['Reaping', 3],
      ['Whirl', 3],
      ['Call It In', 3],
      ['Page-Ripper', 1],
    ],
    cast: { page_ripper: 'Page-Ripper' },
  },
  borrow: {
    from: 0,
    learn: [
      ['Shield Wall', 1],
      ['Earthsplitter', 1],
      ['Keep the Door', 1],
    ],
    take: ['Shield Wall', 'Earthsplitter'],
    third: 'Keep the Door',
    keep: ['Page-Ripper'],
    cast: { shieldwall: 'Shield Wall', earthsplitter: 'Earthsplitter' },
  },
  presets: [
    ['warden-wall', 0],
    ['warden-ledger', 1],
    ['warden-cinder', 2],
  ],
});
