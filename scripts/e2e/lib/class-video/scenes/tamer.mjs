// The Tamer's class video, on the snow of Lantern Hollow. The words are .local/class-videos/words/tamer.json; how a
// scene is read: scenes/warden.mjs.

const HOLLOW = [2, 1];

/** The weakest gear: a foe has to live long enough for a branch to show itself. */
const WEAK = { ilvl: 1, rarity: 0 };

/**
 * `foe` while it stands, else a fresh elite put down `dx`, `dz` from the hero: a part must not hang on how hard the
 * blows fall.
 */
const standing = async (k, foe, dx, dz) => {
  if (foe && (await k.seen(foe))) return foe;
  await k.far([['gilt_warden', dx, dz, { rank: 1 }]], await k.p.probe());
  await k.sleep(500);
  return (await k.near(9)).find((m) => m.key === 'gilt_warden') ?? null;
};

/** The Pack: a mastiff and two finches fanned out over foes that stand well apart, then closed on one of them. */
const pack = {
  color: '#2f6b3c',
  field: [1600, 1100],
  async setup(k) {
    await k.build('tamer-pack', WEAK);
    await k.bar(['lash', 'sketch_mastiff', 'fan_out', 'pounce', 'bound', 'crowded_margin']);
  },
  async play(k) {
    // Drawn in, so that the fanning out is seen when its caption comes.
    await k.sketch(1, 1);
    await k.stance(false);
    await k.camera(0.9, 12.5, 0.12);
    await k.roll('pack');
    k.keep();
    await k.walk(0, 1.5);
    await k.sleep(2100);
    await k.walk(0, 0);
    await k.sleep(800);

    // Three foes from three sides, so that each companion has one of its own to run out to.
    await k.far([
      ['gilt_warden', 6.5, -3.5],
      ['crosshatch_fiend', 7, 3.5],
      ['cragling', -7, 2.5],
    ]);
    k.beat('fan_out', 'sketch_finch');
    // The Sketch button draws the finches and the mastiff, afresh if they are out already.
    await k.shoot(null, 'sketch_mastiff');
    await k.sleep(700);
    await k.sketch(1, 3);
    await k.stance(true);
    await k.sleep(2900);

    k.beat('pounce', 'bound');
    // All of them onto one throat: the hero leaps in with them, then they pounce.
    const prey = (await k.near(12)).find((m) => m.key === 'gilt_warden') ?? null;
    await k.shoot(prey, 'bound');
    await k.sleep(800);
    await k.shoot(prey, 'pounce');
    await k.sleep(1400);
    // The hero steps back: its own lash, going on by itself, would call the pack in again.
    const back = await k.p.probe();
    await k.p.moveTo(back.x - 2, back.z + 0.5);
    await k.stance(true);

    // Fresh ones from the sides: the companions fan out to them, and the Rapport fills.
    await k.far(
      [
        ['slaghorn', 6.5, -3],
        ['crosshatch_fiend', 6.5, 3.5],
        ['cragling', -6.5, -1],
      ],
      await k.p.probe(),
    );
    await k.sleep(600);
    for (let i = 0; i < 14 && (await k.resource()) < 100; i++) {
      await k.stance(true);
      await k.sleep(250);
    }

    k.beat('crowded_margin', 'sic');
    // The full Rapport, held to be seen.
    await k.still({ on: '#status', hold: 1, zoom: 2.8 });
    await k.put(1, 'sic');
    // And something for the whole pack to fall on, however the fight has gone.
    await k.far(
      [
        ['gilt_warden', 6, 0.5],
        ['cragling', 6, -3.5],
      ],
      await k.p.probe(),
    );
    await k.sleep(300);
    k.tries = await k.must(null, 'crowded_margin');
    await k.sleep(1000);
    await k.shoot(null, 'sic');
    await k.sleep(1600);
    await k.shoot(null, 'sic');
    await k.sleep(1000);
    return k.wrap();
  },
};

/**
 * The Great Beast against one tough foe: Tandem blows from both of them, the blows they take shared, the beast driven
 * through what stands in a row, the two trading places and the beast drawn at full.
 */
const beast = {
  color: '#7a4a1c',
  field: [1560, 1180],
  async setup(k) {
    await k.build('tamer-beast', WEAK);
    // The captions speak of Scamper, where the kit's hero has Bold Strokes.
    await k.bar(['lash', 'sketch_mastiff', 'ram', 'back_to_back', 'scamper', 'great_sketch']);
  },
  async play(k) {
    await k.sketch(1, 1);
    // Rapport to build up again in the picture: rammed away into the open.
    for (let i = 0; i < 5; i++) {
      await k.cast('ram');
      await k.sleep(450);
    }
    await k.sleep(600);
    // An elite: the beast fells a common foe in two bites.
    let [foe] = await k.foes([['gilt_warden', 6, 0, { rank: 1 }]]);
    await k.camera(0.82, 10.5, 0.12);
    await k.roll('great_beast');
    k.keep();
    await k.sleep(1400);
    await k.close(foe, 3);
    await k.sleep(1600);

    k.beat('lash', 'sketch_mastiff');
    await k.shoot(null, 'sketch_mastiff');
    await k.sleep(900);
    for (let i = 0; i < 6; i++) {
      foe = await standing(k, foe, 3, 0);
      await k.shoot(foe, 'lash');
      // Once, the word a Tandem blow writes is held to be read.
      if (i === 2) {
        await k.sleep(250);
        await k.still({ who: foe, hold: 0.9, zoom: 1.7, up: 2.6 });
      } else await k.sleep(650);
    }

    k.beat('back_to_back', 'ram');
    await k.shoot(foe, 'back_to_back');
    await k.sleep(1600);
    // Two more in a row, for the ram's lane.
    await k.far(
      [
        ['crosshatch_fiend', 4, 3],
        ['plumb_knight', 6, 4.5],
        ['slaghorn', 5, 2],
      ],
      await k.p.probe(),
    );
    await k.sleep(500);
    await k.shoot(null, 'ram');
    await k.sleep(1600);
    await k.shoot(null, 'lash');
    await k.sleep(700);

    k.beat('scamper', 'great_sketch');
    // From the open side, away from the pines.
    await k.far([['blot_ogre', -6, 1, { rank: 1 }]], await k.p.probe());
    await k.sleep(500);
    await k.shoot(null, 'scamper');
    await k.sleep(1300);
    k.tries = await k.must(null, 'great_sketch');
    await k.sleep(900);
    for (let i = 0; i < 3; i++) {
      await k.shoot(null, 'lash');
      await k.sleep(650);
    }
    return k.wrap();
  },
};

/**
 * The Lead-Lash: a line on one foe, the foe dragged among others and turned on them, the whip cracked round it, the leap
 * back along the line, and the whole pack on strings.
 */
const lash = {
  color: '#8a3f5c',
  field: [1606, 1096],
  async setup(k) {
    await k.build('tamer-lash', WEAK);
    await k.bar(['lash', 'sketch_mastiff', 'the_lead', 'whipcrack', 'reel_in', 'the_string']);
  },
  async play(k) {
    await k.sketch(1, 1);
    // The captions speak of Set Them On, where the Sketch button stood: the hound is out.
    await k.put(1, 'set_them_on');
    // An elite: it has to live on the line through the whole part, with the hound biting it.
    let [held] = await k.foes([['gilt_warden', 6.5, -1, { rank: 1 }]]);
    // The foe on the line, or a fresh one hooked in its place.
    const leash = async () => {
      if (held && (await k.seen(held))) return;
      held = await standing(k, null, 3, -0.5);
      await k.shoot(held, 'lash');
      await k.sleep(500);
      await k.shoot(held, 'the_lead');
      await k.sleep(400);
    };
    await k.camera(0.85, 11.5, 0.12);
    await k.roll('lead_lash');
    k.keep();
    await k.sleep(1500);
    await k.close(held, 4);
    await k.sleep(1500);

    k.beat('the_lead', 'lash');
    await k.shoot(held, 'the_lead');
    await k.sleep(900);
    await k.close(held, 2.6);
    await k.sleep(700);
    for (let i = 0; i < 3; i++) {
      await leash();
      await k.shoot(held, 'lash');
      await k.sleep(650);
    }

    k.beat('set_them_on', 'whipcrack');
    // Others on the way: the line drags the held one in among them.
    await k.far(
      [
        ['crosshatch_fiend', -5, 3],
        ['cragling', -6, 0],
        ['wisp', -6, -3],
      ],
      await k.p.probe(),
    );
    const here = await k.p.probe();
    await k.p.moveTo(here.x - 4.5, here.z + 0.5);
    await k.sleep(1500);
    await leash();
    await k.shoot(held, 'set_them_on');
    await k.sleep(700);
    // The turned foe, held to be read.
    await k.still({ who: held, hold: 0.9, zoom: 1.6, up: 1.8 });
    await k.sleep(300);
    await k.shoot(held, 'whipcrack');
    await k.sleep(1300);

    k.beat('reel_in', 'the_string');
    await leash();
    // Away to the end of the line, and back along it in one leap.
    const from = await k.p.probe();
    await k.p.moveTo(from.x - 6.5, from.z + 0.5);
    await k.sleep(1100);
    await k.shoot(held, 'reel_in');
    await k.sleep(900);
    await k.far(
      [
        ['cragling', 4.5, -3.5],
        ['crosshatch_fiend', 5.5, -1],
        ['plumb_knight', 5, 2],
        ['cragling', -4.5, 3],
        ['wisp', -5, -2.5],
      ],
      await k.p.probe(),
    );
    await k.sleep(900);
    // A line goes only to a foe already fought: a crack of the whip first finds those in reach.
    await k.shoot(null, 'whipcrack');
    await k.sleep(600);
    k.tries = await k.must(null, 'the_string');
    await k.sleep(900);
    const now = await k.p.probe();
    await k.p.moveTo(now.x - 4, now.z + 1);
    await k.sleep(2200);
    return k.wrap();
  },
};

/** The hero for the pictures without a fight. */
const dressed = async (k) => {
  await k.build('tamer-pack', WEAK);
  await k.bar(['lash', 'sketch_mastiff', 'crowded_margin']);
};

/** The opening: the hero and the pack walk up to the camera, and the margin fills, between the name and the hook. */
const opening = {
  field: [1600, 1224],
  setup: dressed,
  async play(k) {
    await k.bare(true);
    await k.camera(0.62, 9, 0.8);
    await k.sketch(1, 3);
    await k.sleep(1200);
    await k.roll('opening', 0);
    k.glide([0.62, 9, 0.8], [0.55, 7.5, 0.45], 3400);
    await k.walk(0, 4.5);
    await k.sleep(1300);
    await k.cast('crowded_margin');
    await k.sleep(2300);
    return k.wrap();
  },
};

/** Behind the end card: they walk on over the snow as the camera draws back. */
const end = {
  field: [1596, 1102],
  async play(k) {
    await k.bare(true);
    await k.camera(0.55, 7.5, -0.4);
    await k.sleep(1200);
    await k.roll('end', 0);
    k.glide([0.55, 7.5, -0.4], [0.75, 12, 0.2], 4400);
    await k.walk(5, 2);
    await k.sleep(4200);
    return k.wrap();
  },
};

export default {
  cls: 'tamer',
  hero: 'Ngọc Lan',
  zone: HOLLOW,
  opening,
  branches: { pack, great_beast: beast, lead_lash: lash },
  end,
};
