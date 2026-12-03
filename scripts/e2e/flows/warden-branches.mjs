// The Warden's three branches, played: lib/class-branches.mjs with the Warden's rows.
import { classBranches } from '../lib/class-branches.mjs';

export default classBranches({
  cls: 'warden',
  title: "The Warden's branches: chosen, played, changed, borrowed from and kept over a reload.",
  branches: [
    {
      key: 'wall',
      name: 'The Wall',
      basic: 'Shield Bash',
      learn: [
        ['Shield Bash', 4],
        ['Shield Wall', 1],
        ['Keep the Door', 2],
        ['Rallying Cry', 1],
        ['Earthsplitter', 1],
      ],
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
  showcase: 'Keep the Door',
  ultimate: {
    learn: [
      ['Pyre Line', 3],
      ['Avalanche', 1],
    ],
    name: 'Avalanche',
    key: 'avalanche',
  },
  repick: {
    learn: [
      ['Write It Down', 4],
      ['Reaping', 3],
      ['Whirl', 3],
      ['Call It In', 3],
      ['Page-Ripper', 1],
    ],
    name: 'Page-Ripper',
    key: 'page_ripper',
  },
  borrow: {
    take: [
      ['Shield Wall', 'shieldwall', 1],
      ['Earthsplitter', 'earthsplitter', 3],
    ],
    third: 'Keep the Door',
    thirdSlot: 4,
  },
  presets: [
    ['warden-wall', 0],
    ['warden-ledger', 1],
    ['warden-cinder', 2],
  ],
});
