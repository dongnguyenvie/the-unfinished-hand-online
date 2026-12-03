// The Warden's three branches, played: `lib/class-branches.mjs` with what the Warden plays.
import { classBranchesFlow } from '../lib/class-branches.mjs';

/** `learn`: the points a level 15 hero puts in, in an order the tree's gates allow. `cast`: content keys, by name on the bar. */
export default classBranchesFlow({
  cls: 'warden',
  name: 'Warden',
  branches: {
    wall: {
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
    debt_ledger: {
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
    cinder_oath: {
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
  },
  ultimate: {
    branch: 'cinder_oath',
    key: 'avalanche',
    name: 'Avalanche',
    learn: [
      ['Pyre Line', 3],
      ['Avalanche', 1],
    ],
  },
  back: {
    branch: 'debt_ledger',
    key: 'page_ripper',
    name: 'Page-Ripper',
    learn: [
      ['Write It Down', 4],
      ['Reaping', 3],
      ['Whirl', 3],
      ['Call It In', 3],
      ['Page-Ripper', 1],
    ],
  },
  borrow: {
    branch: 'wall',
    two: [
      ['shieldwall', 'Shield Wall'],
      ['earthsplitter', 'Earthsplitter'],
    ],
    third: 'Keep the Door',
  },
  presets: [
    ['warden-wall', 'wall', 0],
    ['warden-ledger', 'debt_ledger', 1],
    ['warden-cinder', 'cinder_oath', 2],
  ],
});
