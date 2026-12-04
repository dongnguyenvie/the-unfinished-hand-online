// The Glossator's class video, on the pale shores of the Hush: the Sketch-Guard's soldiers against a pack, the Red-Pen
// marking one big foe (and those that come to its side), and the Blank Page writing on the floor under a party of three.
// The words are .local/class-videos/words/glossator.json; how a scene is read: scenes/warden.mjs.

const HUSH = [0, -2];

/** The weakest gear: a foe has to live long enough for a branch to show itself. */
const WEAK = { ilvl: 1, rarity: 0 };

/** The other two of the Blank Page's party, in their own colours so that the hero is told apart. */
const PARTY = [
  { cls: 'strider', name: 'Quốc Việt', build: 'strider-needle', tunic: 'tunic_slate', hair: 'hair_umber' },
  { cls: 'emberwright', name: 'Hà My', build: 'emberwright-frost', tunic: 'tunic_ochre', hair: 'hair_auburn' },
];

/** The Sketch-Guard: an army drawn against a pack, set in a line, swapped with, and rubbed out for the great one. */
const guard = {
  color: '#2f5d4a',
  field: [200, -2160],
  async setup(k) {
    await k.build('glossator-guard', WEAK);
    // The captions speak of Transpose, where the kit's hero has Blot.
    await k.swap('blot', 'transpose');
    // The First Draft takes the Flick's slot for the last beat: seven skills, six slots.
    await k.bar(['inkflick', 'draft_sword', 'draft_archer', 'form_up', 'transpose', 'rub_out']);
  },
  async play(k) {
    // Ink to draw with: it dries when the hero is idle, so the foes come straight after.
    await k.fill('inkflick', 70);
    const [lead] = await k.foes([
      ['crosshatch_fiend', 8, 0],
      ['plumb_knight', 8, -2.5],
      ['bristlehog', 8, 2.5],
    ]);
    await k.camera(0.82, 11, 0.12);
    await k.roll('sketch_guard');
    k.keep();
    for (let i = 0; i < 4; i++) {
      await k.shoot(lead, 'inkflick');
      await k.sleep(700);
    }

    k.beat('draft_sword', 'draft_archer');
    await k.shoot(lead, 'draft_sword');
    await k.sleep(900);
    await k.shoot(lead, 'draft_sword');
    await k.sleep(900);
    await k.shoot(lead, 'draft_archer');
    await k.sleep(900);
    await k.shoot(lead, 'inkflick');
    await k.sleep(800);

    // A second pack comes in from off the picture.
    await k.far(
      [
        ['crosshatch_fiend', 9, -2],
        ['sketch_wyvern', 9, 2],
        ['plumb_knight', 10, 0],
      ],
      await k.p.probe(),
    );
    k.beat('form_up', 'transpose');
    await k.shoot(null, 'form_up');
    await k.sleep(1500);
    await k.shoot(null, 'transpose');
    await k.sleep(1100);
    await k.shoot(null, 'form_up');
    await k.sleep(1200);
    await k.shoot(null, 'inkflick');
    await k.sleep(900);

    await k.far(
      [
        ['blot_ogre', 8, 0],
        ['bristlehog', 8, 3],
      ],
      await k.p.probe(),
    );
    k.beat('rub_out', 'first_draft');
    await k.sleep(300);
    await k.shoot(null, 'rub_out');
    await k.sleep(1400);
    await k.put(0, 'first_draft');
    await k.sleep(300);
    k.tries = await k.must(null, 'first_draft');
    await k.sleep(2000);
    await k.shoot(null, 'rub_out');
    await k.sleep(2500);
    return k.wrap();
  },
};

/**
 * The Red-Pen: the three corrections written on one big foe and held to be read, spread to those that come to help it,
 * then struck out.
 */
const red = {
  color: '#a3202a',
  field: [0, -2120],
  async setup(k) {
    // The Sketch-Guard's soldiers stand through a change of build; a change of zone sends them away.
    await k.travel();
    await k.build('glossator-red', WEAK);
    await k.bar(['nibstroke', 'rubric', 'circle', 'hand_back', 'strikethrough', 'redpen']);
  },
  async play(k) {
    const [ogre] = await k.foes([['blot_ogre', 6, 0]]);
    await k.camera(0.8, 10, 0.12);
    await k.roll('red_pen');
    k.keep();
    await k.sleep(1000);
    await k.close(ogre, 1.8);
    await k.sleep(2000);

    k.beat('nibstroke', 'rubric');
    await k.shoot(ogre, 'nibstroke');
    await k.sleep(850);
    await k.shoot(ogre, 'rubric');
    await k.sleep(850);
    await k.shoot(ogre, 'circle');
    await k.sleep(700);
    // The three corrections over the foe, held to be read. Redline takes Circle It's slot meanwhile.
    const held = k.still({ who: ogre, hold: 1.4, zoom: 2.4, up: 2 });
    await k.sleep(200);
    await k.put(2, 'redline');
    await held;
    await k.shoot(ogre, 'nibstroke');
    await k.sleep(400);

    // Two come to its side: its marks are drawn across to them.
    await k.far(
      [
        ['charcoal_hound', 6, -2.5],
        ['charcoal_hound', 6, 2.5],
      ],
      await k.p.probe(),
    );
    k.beat('redline', 'hand_back');
    await k.sleep(900);
    await k.shoot(ogre, 'redline');
    await k.sleep(1200);
    await k.far([['bristlehog', 6, 0]], await k.p.probe());
    await k.sleep(700);
    const fresh = (await k.near(9)).find((m) => m.key === 'bristlehog') ?? null;
    await k.shoot(fresh, 'hand_back');
    await k.sleep(1100);
    await k.shoot(ogre, 'rubric');
    await k.sleep(700);

    k.beat('strikethrough', 'redpen');
    await k.shoot(ogre, 'nibstroke');
    await k.sleep(600);
    // Every foe that carries a mark is struck by the Pen.
    k.tries = await k.must(ogre, 'redpen');
    await k.sleep(2100);
    // Fresh marks on whoever is left, and more to write on if the page is nearly clean; then the line through them.
    await k.far(
      [
        ['charcoal_hound', 4, -1],
        ['bristlehog', 4, 1],
      ],
      await k.p.probe(),
    );
    await k.sleep(300);
    await k.shoot(null, 'nibstroke');
    await k.sleep(650);
    await k.shoot(null, 'rubric');
    await k.sleep(650);
    await k.shoot(null, 'strikethrough');
    await k.sleep(1600);
    return k.wrap();
  },
};

/** The Blank Page: Words written under a hurt party, a shield for the one who needs it, and the whole page read aloud. */
const blank = {
  color: '#8a6a1f',
  field: [100, -2100],
  async setup(k) {
    await k.build('glossator-blank', WEAK);
    // The captions speak of Footnote, where the kit's hero has Stet.
    await k.swap('stet', 'footnote');
    await k.bar(['write_word', 'word_mending', 'stet_other', 'footnote', 'read_aloud', 'palimpsest']);
    await k.company(PARTY);
  },
  async play(k) {
    await k.gather(
      [
        [3.5, 0.5],
        [0.5, -3],
      ],
      HUSH,
    );
    const [first, second] = await k.foes([
      ['crosshatch_fiend', 6, 0.5],
      ['plumb_knight', 3, -4],
      ['blot_ogre', 7, 2],
    ]);
    await k.camera(0.82, 11, 0.12);
    // The foes have a head start, so that the party is hurt when the picture begins; the hero heals nobody yet.
    await k.fight();
    await k.sleep(4000);
    await k.roll('blank_page');
    k.keep(0.55, 0.25);
    await k.sleep(3000);

    k.beat('write_word', 'word_mending');
    await k.shoot(first, 'write_word');
    await k.sleep(900);
    await k.shoot(second, 'word_mending');
    await k.sleep(900);
    await k.shoot(first, 'word_mending');
    await k.sleep(900);
    await k.fight();
    await k.shoot(second, 'write_word');
    await k.sleep(1500);

    k.beat('stet_other', 'footnote');
    await k.sleep(300);
    await k.shoot(null, 'stet_other');
    await k.sleep(500);
    // The shield on the one with the least life, held to be seen.
    await k.still({ who: (await k.weakest()) ?? undefined, hold: 1.2, zoom: 2.2, up: 1.4 });
    await k.sleep(300);
    await k.shoot(null, 'footnote');
    await k.sleep(900);
    await k.fight();
    await k.shoot(null, 'word_mending');
    await k.sleep(1500);

    await k.far(
      [
        ['plumb_knight', 8, -3],
        ['crosshatch_fiend', 8, 2],
      ],
      await k.p.probe(),
    );
    k.beat('read_aloud', 'palimpsest');
    await k.sleep(300);
    await k.shoot(null, 'read_aloud');
    await k.sleep(1600);
    await k.fight();
    k.tries = await k.must(null, 'palimpsest');
    await k.sleep(2000);
    await k.shoot(null, 'read_aloud');
    await k.sleep(2100);
    return k.wrap();
  },
};

/** The hero for the pictures without a fight. */
const dressed = async (k) => {
  await k.build('glossator-blank', WEAK);
  await k.bar(['palimpsest']);
};

/** The opening: the hero walks up to the camera and writes the page full, between the name and the hook. */
const opening = {
  field: [150, -2108],
  setup: dressed,
  async play(k) {
    await k.bare(true);
    await k.camera(0.62, 8.5, 0.8);
    await k.sleep(600);
    await k.roll('opening', 0);
    k.glide([0.62, 8.5, 0.8], [0.55, 7, 0.45], 3400);
    await k.walk(0, 4.5);
    await k.sleep(1200);
    await k.cast('palimpsest');
    await k.sleep(2400);
    return k.wrap();
  },
};

/** Behind the end card: the hero walks on along the shore as the camera draws back. */
const end = {
  field: [150, -2090],
  async play(k) {
    await k.bare(true);
    await k.camera(0.55, 7, -0.4);
    await k.roll('end', 0);
    k.glide([0.55, 7, -0.4], [0.75, 12, 0.2], 4400);
    await k.walk(5, 2);
    await k.sleep(4200);
    return k.wrap();
  },
};

export default {
  cls: 'glossator',
  hero: 'Minh Thư',
  zone: HUSH,
  opening,
  branches: { sketch_guard: guard, red_pen: red, blank_page: blank },
  end,
};
