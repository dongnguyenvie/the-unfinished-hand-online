// The Strider's three branches, played: lib/class-branches.mjs has the steps.
import { classBranches } from '../lib/class-branches.mjs';

/**
 * `learn`: the points a level 15 hero puts in, in an order the tree’s gates allow. `cast`: content keys, by name on the
 * bar; Arrow Fan, of the starter bar, fills the sixth slot. `runs`: the branch's Breath comes from its legs.
 */
const BRANCHES = {
  bramble: {
    name: 'The Bramble',
    basic: 'Thorn Shot',
    learn: [
      ['Thorn Shot', 4],
      ['Venom Burst', 1],
      ['Snare Trap', 3],
      ['Caltrops', 1],
      ['Trip Cord', 1],
    ],
    cast: {
      thornshot: 'Thorn Shot',
      venomburst: 'Venom Burst',
      snaretrap: 'Snare Trap',
      caltrops: 'Caltrops',
      trip_cord: 'Trip Cord',
    },
  },
  needle: {
    name: 'The Needle',
    basic: 'Twin Cut',
    learn: [
      ['Twin Cut', 4],
      ['Shadow Fang', 1],
      ['Smoke Pouch', 3],
      ['Hook and Line', 1],
      ['Thread Through', 1],
    ],
    cast: {
      twincut: 'Twin Cut',
      shadowfang: 'Shadow Fang',
      thread_through: 'Thread Through',
      grapple: 'Hook and Line',
      smokepouch: 'Smoke Pouch',
    },
  },
  wind_bow: {
    name: 'Wind-Bow',
    basic: 'Quick Shot',
    runs: true,
    learn: [
      ['Quick Shot', 4],
      ['Piercing Shot', 1],
      ['Folded Arrow', 1],
      ['Run the Wind', 5],
      ['Longdraw', 1],
    ],
    cast: {
      quickshot: 'Quick Shot',
      run_wind: 'Run the Wind',
      folded_arrow: 'Folded Arrow',
      piercingshot: 'Piercing Shot',
      longdraw: 'Longdraw',
    },
  },
};

export default classBranches({
  cls: 'strider',
  title: "The Strider's branches: chosen, played, changed, borrowed from and kept over a reload.",
  branches: BRANCHES,
  peek: 'Trip Cord',
  ultimate: {
    key: 'hundredarrows',
    name: 'Hundred Arrows',
    learn: [
      ['Longdraw', 3],
      ['Hundred Arrows', 1],
    ],
  },
  back: {
    branch: 'needle',
    key: 'nightfall',
    name: 'Nightfall',
    learn: [
      ['Twin Cut', 4],
      ['Shadow Fang', 3],
      ['Smoke Pouch', 3],
      ['Hook and Line', 3],
      ['Thread Through', 3],
      ['Nightfall', 1],
    ],
  },
  borrow: {
    two: [
      { name: 'Venom Burst', slot: 1 },
      { name: 'Snare Trap', slot: 3 },
    ],
    third: { name: 'Caltrops', slot: 4 },
    cast: { venomburst: 'Venom Burst', snaretrap: 'Snare Trap' },
  },
  presets: [
    ['strider-needle', 'needle', 3],
    ['strider-wind', 'wind_bow', 4],
    ['strider-bramble', 'bramble', 5],
  ],
});
