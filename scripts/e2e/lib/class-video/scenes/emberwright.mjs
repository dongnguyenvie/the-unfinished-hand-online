// The Emberwright's class video, in Amberwood's autumn: the Kiln against one tough foe, Frost-Ink against a pack that
// runs in, the Storm-Nib against slow heavy ones that cross its nibs. The words are
// .local/class-videos/words/emberwright.json; how a scene is read: scenes/warden.mjs.

const AMBER = [0, 2];

/** The weakest gear: a foe has to live long enough for a branch to show itself. */
const WEAK = { ilvl: 1, rarity: 0 };

/**
 * The Kiln: step in, climb to a full Heat, burn on, then open the door. One tough foe at arm's length; another walks up
 * for the door's opening, so that the end has something to burn however hard the first blows fell.
 */
const kiln = {
  color: '#b3401a',
  field: [-60, 1918],
  async setup(k) {
    await k.build('emberwright-kiln', WEAK);
    // The captions speak of Ember Step, where the kit's hero has Flame Wreath.
    await k.swap('flamewreath', 'emberstep');
    await k.bar(['cinderling', 'emberstep', 'crackle_glaze', 'inkfall', 'vent', 'firestorm']);
  },
  async play(k) {
    const [foe] = await k.foes([['gilt_warden', 7, 0]]);
    await k.camera(0.8, 9.5, 0.12);
    await k.roll('kiln');
    k.keep(0.5);
    await k.sleep(600);
    await k.shoot(foe, 'emberstep');
    await k.sleep(850);
    await k.shoot(foe, 'cinderling');
    await k.sleep(720);
    await k.shoot(foe, 'cinderling');
    await k.sleep(720);

    k.beat('cinderling', 'emberstep');
    // Embers until the door shuts (a full Heat), a step in on the way.
    for (let i = 0; i < 10; i++) {
      if (i >= 4 && (await k.resource()) >= 100) break;
      await k.shoot(foe, i === 2 ? 'emberstep' : 'cinderling');
      await k.sleep(i === 2 ? 850 : 720);
    }

    k.beat('crackle_glaze', 'inkfall');
    await k.shoot(foe, 'crackle_glaze');
    await k.sleep(800);
    await k.shoot(foe, 'inkfall');
    await k.sleep(1100);
    await k.shoot(foe, 'cinderling');
    await k.sleep(720);
    await k.shoot(foe, 'cinderling');
    await k.sleep(720);
    await k.shoot(foe, 'inkfall');
    await k.sleep(900);

    k.beat('vent', 'firestorm');
    // A second one sets out from off the picture: the vent may well fell the first.
    await k.far([['gilt_warden', 8, 2]], await k.p.probe());
    // What the door has stored, held to be read, and then it is opened.
    await k.still({ on: '[data-testid=ember-kiln]', hold: 1.2, zoom: 3 });
    // A cast can be lost under the hero's own attack; the Heat tells whether the door is open.
    for (let i = 0; i < 3; i++) {
      await k.shoot(foe, 'vent');
      await k.sleep(300);
      if ((await k.resource()) < 100) break;
    }
    await k.sleep(1200);
    await k.shoot(foe, 'firestorm');
    await k.sleep(800);
    await k.shoot(foe, 'cinderling');
    await k.sleep(750);
    await k.shoot(foe, 'inkfall');
    await k.sleep(1100);
    await k.shoot(foe, 'cinderling');
    await k.sleep(750);
    await k.shoot(foe, 'cinderling');
    await k.sleep(700);
    return k.wrap();
  },
};

/** Frost-Ink: fire and frost in turn on a pack, cold lines across its way, then the whole of it frozen and shattered. */
const frost = {
  color: '#1f6385',
  field: [-150, 2116],
  async setup(k) {
    await k.build('emberwright-frost', WEAK);
    // The captions speak of Frost Rule, where the kit's hero has Gale Step.
    await k.swap('galestep', 'frost_rule');
    await k.bar(['emberbolt', 'icelance', 'frost_rule', 'hammer_tap', 'deepfreeze', 'frostshard']);
  },
  async play(k) {
    const pack = await k.foes([
      ['crosshatch_fiend', 7.5, -1],
      ['sketch_wyvern', 7.5, 2],
      ['plumb_knight', 7, -3],
    ]);
    await k.camera(0.82, 10.5, 0.12);
    await k.roll('frost_ink');
    k.keep();
    await k.sleep(1500);
    await k.walk(1, 0);
    await k.sleep(1400);

    k.beat('emberbolt', 'icelance');
    // Fire, frost, fire: each change counts a beat of the Temper.
    await k.shoot(pack[0], 'emberbolt');
    await k.sleep(850);
    await k.shoot(pack[0], 'icelance');
    await k.sleep(850);
    await k.shoot(pack[0], 'emberbolt');
    await k.sleep(600);
    // Two beats counted, held so it can be read: the third change freezes.
    await k.still({ on: '[data-testid=ember-temper]', hold: 1.2, zoom: 3 });
    await k.shoot(pack[0], 'icelance');
    await k.sleep(1000);

    // A second pack comes in from off the picture, across the cold lines.
    await k.far(
      [
        ['crosshatch_fiend', 8, -2],
        ['plumb_knight', 8, 1],
        ['sketch_wyvern', 8, 3],
      ],
      await k.p.probe(),
    );
    k.beat('frost_rule', 'icelance');
    await k.sleep(300);
    await k.shoot(null, 'frost_rule');
    await k.sleep(800);
    await k.shoot(null, 'icelance');
    await k.sleep(900);
    await k.shoot(null, 'emberbolt');
    await k.sleep(700);
    await k.shoot(null, 'icelance');
    await k.sleep(900);

    // More of them for the freeze to take, however the fight has gone so far.
    await k.far(
      [
        ['plumb_knight', 6, -3],
        ['crosshatch_fiend', 7, 1],
      ],
      await k.p.probe(),
    );
    k.beat('deepfreeze', 'hammer_tap');
    await k.sleep(1000);
    k.tries = await k.must(null, 'deepfreeze');
    await k.sleep(650);
    await k.still({ hold: 1, zoom: 1.6, up: 1 });
    await k.shoot(null, 'hammer_tap');
    await k.sleep(1100);
    await k.shoot(null, 'icelance');
    await k.sleep(850);
    await k.shoot(null, 'hammer_tap');
    await k.sleep(1100);
    return k.wrap();
  },
};

/** The Storm-Nib: two nibs in the page, lightning along them, then a long still shot and the storm on the nibs. */
const storm = {
  color: '#5a3d8c',
  field: [-160, 1976],
  async setup(k) {
    await k.build('emberwright-storm', WEAK);
    // The captions speak of Ruled Bolt, where the kit's hero has Back to the Nib.
    await k.swap('back_to_nib', 'ruled_bolt');
    await k.bar(['spark', 'set_nib', 'chainlightning', 'stormring', 'ruled_bolt', 'stormcall']);
  },
  async play(k) {
    const [left, right] = await k.foes([
      ['cragling', 6.5, -3],
      ['cragling', 6.5, 2.5],
      ['wisp', 7.5, 0],
    ]);
    await k.camera(0.85, 13, 0.12);
    await k.roll('storm_nib');
    k.keep();
    await k.sleep(1500);
    await k.shoot(left, 'spark');
    await k.sleep(900);
    await k.shoot(right, 'spark');
    await k.sleep(900);

    k.beat('set_nib', 'spark');
    await k.shoot(left, 'set_nib');
    await k.sleep(750);
    await k.shoot(right, 'set_nib');
    await k.sleep(750);
    for (let i = 0; i < 4; i++) {
      await k.shoot(i % 2 ? right : left, 'spark');
      await k.sleep(720);
    }

    await k.far(
      [
        ['cragling', 9, -2],
        ['cragling', 9, 2],
        ['wisp', 10, 0],
      ],
      await k.p.probe(),
    );
    k.beat('chainlightning', 'stormring');
    await k.shoot(null, 'chainlightning');
    await k.sleep(950);
    await k.shoot(null, 'stormring');
    await k.sleep(900);
    await k.shoot(null, 'chainlightning');
    await k.sleep(950);
    await k.shoot(null, 'set_nib');
    await k.sleep(700);
    // Heavier ones for the storm, however the lightning has done so far.
    await k.far(
      [
        ['slaghorn', 8, -1],
        ['gilt_warden', 9, 2],
        ['cragling', 8, -4],
      ],
      await k.p.probe(),
    );
    await k.shoot(null, 'chainlightning');
    await k.sleep(950);

    k.beat('ruled_bolt', 'stormcall');
    // Standing still first: the line is drawn the harder for it, as the nibs' plate says.
    await k.sleep(900);
    await k.still({ on: '[data-testid=ember-nibs]', hold: 1.1, zoom: 3 });
    await k.shoot(null, 'ruled_bolt');
    await k.sleep(1700);
    k.tries = await k.must(null, 'stormcall');
    await k.sleep(1400);
    await k.shoot(null, 'ruled_bolt');
    await k.sleep(1500);
    return k.wrap();
  },
};

/** The hero for the pictures without a fight, dressed as in the fights. */
const dressed = async (k) => {
  await k.build('emberwright-kiln', WEAK);
  await k.bar(['firestorm']);
};

/** The opening: the hero walks up to the camera and calls up a storm of fire, between the name and the hook. */
const opening = {
  field: [-70, 1908],
  setup: dressed,
  async play(k) {
    await k.bare(true);
    await k.camera(0.62, 8.5, 0.8);
    await k.sleep(600);
    await k.roll('opening', 0);
    k.glide([0.62, 8.5, 0.8], [0.52, 6.2, 0.45], 3400);
    await k.walk(0, 4.5);
    await k.sleep(1300);
    await k.cast('firestorm');
    await k.sleep(2300);
    return k.wrap();
  },
};

/** Behind the end card: the hero walks on as the camera draws back. No setup: it follows the opening, gear and all. */
const end = {
  field: [-54, 1902],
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
  cls: 'emberwright',
  hero: 'Thanh Nhã',
  zone: AMBER,
  opening,
  branches: { kiln, frost_ink: frost, storm_nib: storm },
  end,
};
