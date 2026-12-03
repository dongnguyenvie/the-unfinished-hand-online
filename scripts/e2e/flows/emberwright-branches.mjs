// The Emberwright's three branches, played: lib/class-branches.mjs with the Emberwright's rows.
import { classBranches } from '../lib/class-branches.mjs';

export default classBranches({
  cls: 'emberwright',
  title: "The Emberwright's branches: chosen, played, changed, borrowed from and kept over a reload.",
  branches: [
    {
      key: 'kiln',
      name: 'The Kiln',
      basic: 'Cinderling',
      learn: [
        ['Cinderling', 3],
        ['Flame Wreath', 3],
        ['Ember Step', 3],
        ['Inkfall', 1],
        ['Vent', 1],
        ['Crackle Glaze', 1],
      ],
      bar: ['Cinderling', 'Crackle Glaze', 'Flame Wreath', 'Ember Step', 'Inkfall', 'Vent'],
      cast: {
        cinderling: 'Cinderling',
        crackle_glaze: 'Crackle Glaze',
        flamewreath: 'Flame Wreath',
        emberstep: 'Ember Step',
        inkfall: 'Inkfall',
        vent: 'Vent',
      },
    },
    {
      key: 'frost_ink',
      name: 'Frost-Ink',
      basic: 'Frost Shard',
      learn: [
        ['Frost Shard', 3],
        ['Ice Lance', 2],
        ['Frost Ward', 3],
        ['Ember Bolt', 3],
        ['Frost Rule', 1],
        ['Hammer-Tap', 1],
      ],
      bar: ['Frost Shard', 'Hammer-Tap', 'Ice Lance', 'Frost Ward', 'Ember Bolt', 'Frost Rule'],
      cast: {
        frostshard: 'Frost Shard',
        frost_rule: 'Frost Rule',
        icelance: 'Ice Lance',
        hammer_tap: 'Hammer-Tap',
        frostward: 'Frost Ward',
        emberbolt: 'Ember Bolt',
      },
    },
    {
      key: 'storm_nib',
      name: 'Storm-Nib',
      basic: 'Spark',
      learn: [
        ['Spark', 3],
        ['Chain Lightning', 2],
        ['Set the Nib', 2],
        ['Ruled Bolt', 1],
        ['Back to the Nib', 2],
        ['Static Margin', 1],
      ],
      bar: ['Spark', 'Set the Nib', 'Back to the Nib', 'Chain Lightning', 'Ruled Bolt', 'Static Margin'],
      cast: {
        spark: 'Spark',
        set_nib: 'Set the Nib',
        back_to_nib: 'Back to the Nib',
        chainlightning: 'Chain Lightning',
        ruled_bolt: 'Ruled Bolt',
        stormring: 'Static Margin',
      },
    },
  ],
  // Ice Lance asks for Heat, which Frost Shard only vents; Back to the Nib asks for a nib.
  prep: { icelance: 'Ember Bolt', back_to_nib: 'Set the Nib' },
  showcase: 'Crackle Glaze',
  ultimate: {
    learn: [
      ['Chain Lightning', 3],
      ['Set the Nib', 2],
      ['Call the Storm', 1],
    ],
    name: 'Call the Storm',
    key: 'stormcall',
  },
  repick: {
    learn: [
      ['Frost Shard', 3],
      ['Ice Lance', 3],
      ['Frost Ward', 3],
      ['Gale Step', 3],
      ['Frost Rule', 2],
      ['Hammer-Tap', 2],
      ['Deep Freeze', 1],
    ],
    name: 'Deep Freeze',
    key: 'deepfreeze',
    slot: 5,
  },
  borrow: {
    take: [
      ['Flame Wreath', 'flamewreath', 1],
      ['Inkfall', 'inkfall', 3],
    ],
    third: 'Vent',
    thirdSlot: 4,
  },
  presets: [
    ['emberwright-kiln', 0],
    ['emberwright-frost', 1],
    ['emberwright-storm', 2],
  ],
});
