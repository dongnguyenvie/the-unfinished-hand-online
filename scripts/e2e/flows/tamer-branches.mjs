// The Tamer's three branches, played: lib/class-branches.mjs has the steps. Its own: the Sketch button's roster
// chosen on the skill screen, and the three level 60 Tamers on a phone, where the companions and the lines are drawn.
import { classBranches } from '../lib/class-branches.mjs';
import { untilTrue } from '../lib/page.mjs';
import { sleep } from '../lib/stack.mjs';

const ROSTER = '[data-testid=sketch-roster]';

/** Picks `names` for the Sketch button on the skill screen; the Sketch cast of the fight then draws them. */
const roster =
  (names) =>
  async ({ c, a, openTree, tab, closePanels, shot }) => {
    await openTree();
    await tab('tree');
    await a.page.locator(ROSTER).waitFor({ timeout: 8000 });
    for (const [slot, name] of names.entries()) {
      await a.page.locator(`${ROSTER} select[data-slot="${slot}"]`).selectOption({ label: name });
      await sleep(600);
    }
    await shot(a, 'sketch-roster');
    await closePanels();
    const slot = (await a.snap()).hud.slots.findIndex((s) => s.title === 'Sketch');
    c.assert(slot >= 0, 'no Sketch button on the bar');
    await c.debug.op(a.id, 'clearCooldowns');
    await a.cast(slot);
    const pets = await untilTrue(`${names.length} companions out`, async () => {
      const shown = await a.page.locator('.mmo-pet[data-pet]:not(.away)').allInnerTexts();
      return names.every((n) => shown.some((s) => s.includes(n))) ? shown : null;
    });
    await shot(a, 'sketched');
    return `the Sketch button drew ${pets.length}: ${names.join(', ')}`;
  };

export default classBranches({
  title: "The Tamer's branches: chosen, played, changed, borrowed from and kept over a reload.",
  hero: 'Tam',
  cls: 'tamer',
  branches: [
    {
      key: 'pack',
      name: 'The Pack',
      basic: 'Lash',
      look: 'Fan Out',
      learn: [
        ['Lash', 3],
        ['Sketch: Quill Finch', 1],
        ['Pounce', 1],
        ['Fan Out', 1],
        ['Sic', 1],
        ['Bound', 1],
      ],
      before: roster(['Blot Mastiff', 'Quill Finch']),
      cast: {
        lash: 'Lash',
        sketch_mastiff: 'Sketch',
        fan_out: 'Fan Out',
        pounce: 'Pounce',
        sic: 'Sic',
        bound: 'Bound',
      },
    },
    {
      key: 'great_beast',
      name: 'Great Beast',
      basic: 'Lash',
      look: 'Ram',
      // The Lash and Sic keep their points: they are of the trunk.
      learn: [
        ['Ram', 1],
        ['Back to Back', 1],
        ['Redraw', 1],
      ],
      cast: { sketch_mastiff: 'Sketch', ram: 'Ram', back_to_back: 'Back to Back', redraw: 'Redraw', sic: 'Sic' },
    },
    {
      key: 'lead_lash',
      name: 'Lead-Lash',
      basic: 'Lash',
      look: 'The Lead',
      learn: [
        ['The Lead', 1],
        ['Whipcrack', 1],
        ['Set Them On', 1],
        ['Reel In', 1],
      ],
      place: [['Reel In', 4]],
      cast: {
        sketch_mastiff: 'Sketch',
        the_lead: 'The Lead',
        whipcrack: 'Whipcrack',
        set_them_on: 'Set Them On',
        reel_in: 'Reel In',
      },
    },
  ],
  needs: {
    Ram: ['Sketch'],
    'Back to Back': ['Sketch'],
    Pounce: ['Sketch'],
    'Set Them On': ['The Lead'],
    'Reel In': ['The Lead'],
    'The Great Sketch': ['Sketch'],
  },
  late: {
    title: 'Level 30: The Whole String, the ultimate of the Lead-Lash',
    learn: [
      ['The Lead', 4],
      ['Whipcrack', 3],
      ['The Whole String', 1],
    ],
    place: [['The Whole String', 4]],
    cast: { the_string: 'The Whole String' },
  },
  back: {
    title: 'Back to Great Beast at the sage, now at a price; The Great Sketch',
    branch: 1,
    learn: [
      ['Ram', 5],
      ['Back to Back', 5],
      ['Redraw', 1],
      ['The Great Sketch', 1],
    ],
    place: [['The Great Sketch', 4]],
    cast: { great_sketch: 'The Great Sketch', ram: 'Ram' },
  },
  borrow: {
    from: 0,
    learn: [
      ['Fan Out', 1],
      ['Pounce', 1],
      ['Bound', 1],
    ],
    take: ['Fan Out', 'Pounce'],
    third: 'Bound',
    keep: ['Sketch', 'The Great Sketch'],
    cast: { fan_out: 'Fan Out', pounce: 'Pounce' },
  },
  presets: [
    ['tamer-pack', 0],
    ['tamer-beast', 1],
    ['tamer-lash', 2],
  ],
  // Bar slots of the presets: Fan Out; Ram and Back to Back; The Lead and The Whole String.
  phone: [
    ['tamer-pack', 'pack', [1, 2]],
    ['tamer-beast', 'beast', [1, 2, 3]],
    ['tamer-lash', 'lash', [1, 2, 5]],
  ],
});
