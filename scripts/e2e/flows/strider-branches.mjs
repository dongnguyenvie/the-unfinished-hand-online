// The Strider's three branches, played: lib/class-branches.mjs with the Strider's rows. Arrow Fan, of the starter bar,
// fills the sixth slot.
import { classBranches } from '../lib/class-branches.mjs';

export default classBranches({
  cls: 'strider',
  title: "The Strider's branches: chosen, played, changed, borrowed from and kept over a reload.",
  branches: [
    {
      key: 'needle',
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
    {
      key: 'wind_bow',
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
    {
      key: 'bramble',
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
  ],
  showcase: 'Thread Through',
  ultimate: {
    learn: [
      ['Rain of Arrows', 3],
      ['Trip Cord', 3],
      ['Dead End', 1],
    ],
    name: 'Dead End',
    key: 'dead_end',
  },
  repick: {
    // Quick Shot is of the trunk: its ranks stayed.
    learn: [
      ['Piercing Shot', 3],
      ['Folded Arrow', 3],
      ['Run the Wind', 5],
      ['Longdraw', 3],
      ['Hundred Arrows', 1],
    ],
    name: 'Hundred Arrows',
    key: 'hundredarrows',
    slot: 5,
  },
  borrow: {
    take: [
      ['Shadow Fang', 'shadowfang', 1],
      ['Smoke Pouch', 'smokepouch', 3],
    ],
    third: 'Hook and Line',
    thirdSlot: 4,
  },
  presets: [
    ['strider-needle', 0],
    ['strider-wind', 1],
    ['strider-bramble', 2],
  ],
});
