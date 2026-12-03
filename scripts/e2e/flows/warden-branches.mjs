// The Warden's three branches, played: lib/class-branches.mjs has the steps.
import { classBranches } from '../lib/class-branches.mjs';

/** `learn`: the points a level 15 hero puts in, in an order the tree’s gates allow. `cast`: content keys, by name on the bar. */
const BRANCHES = {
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
};

export default classBranches({
  cls: 'warden',
  title: "The Warden's branches: chosen, played, changed, borrowed from and kept over a reload.",
  branches: BRANCHES,
  peek: 'Keep the Door',
  ultimate: {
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
    two: [
      { name: 'Shield Wall', slot: 1 },
      { name: 'Earthsplitter', slot: 3 },
    ],
    third: { name: 'Keep the Door', slot: 4 },
    cast: { shieldwall: 'Shield Wall', earthsplitter: 'Earthsplitter' },
  },
  presets: [
    ['warden-wall', 'wall', 0],
    ['warden-ledger', 'debt_ledger', 1],
    ['warden-cinder', 'cinder_oath', 2],
  ],
});
