// The Strider's class video, among the great mushrooms of Hoarwood: the Needle against one tough foe whose swings it
// reads, the Wind-Bow running over open meadow, the Bramble laying a road for a pack. The words are
// .local/class-videos/words/strider.json; how a scene is read: scenes/warden.mjs.

const HOARWOOD = [2, -1];

/** The weakest gear: a foe has to live long enough for a branch to show itself. */
const WEAK = { ilvl: 1, rarity: 0 };
/** A foe that lasts through the Needle's stitches. */
const ELITE = { rank: 1 };
/** The Bramble's foes. */
const PACK = ['crosshatch_fiend', 'plumb_knight', 'cragling'];

/** The Needle: through a swing as it falls, hooked to the far side, blinded in smoke, and every Opening stitched. */
const needle = {
  color: '#7a6416',
  field: [2015, -1060],
  async setup(k) {
    await k.build('strider-needle', WEAK);
    // The captions speak of Hook and Line, where the kit's hero has Hunter's Mark.
    await k.swap('huntersmark', 'grapple');
    await k.bar(['twincut', 'shadowfang', 'thread_through', 'smokepouch', 'grapple', 'nightfall']);
  },
  async play(k) {
    let [foe] = await k.foes([['blot_ogre', 5.5, 0, ELITE]]);
    const again = async () => (foe = await k.standing(foe, 'blot_ogre', 3, 0.5, ELITE));
    await k.camera(0.85, 10.5, 0.12);
    await k.roll('needle');
    k.keep();
    await k.sleep(1300);
    await k.close(foe, 2);
    await k.sleep(1700);

    k.beat('thread_through', 'grapple');
    // A swing wound up is the moment to thread through.
    await k.windup(foe, 2500);
    await k.sleep(150);
    await k.shoot(foe, 'thread_through');
    await k.opened(foe, 1500);
    // The Opening, held to be seen.
    await k.still({ who: foe, hold: 1.1, zoom: 2, up: 2 });
    await k.shoot(foe, 'twincut');
    await k.sleep(800);
    await k.shoot(foe, 'twincut');
    await k.sleep(800);
    await again();
    // Out again, and through once more on the next swing.
    await k.windup(foe, 1800);
    await k.shoot(foe, 'thread_through');
    await k.sleep(900);

    k.beat('grapple', 'smokepouch');
    await again();
    await k.shoot(foe, 'grapple');
    await k.sleep(1100);
    await k.shoot(foe, 'twincut');
    await k.sleep(700);
    await k.shoot(foe, 'smokepouch');
    await k.opened(foe, 900);
    await k.sleep(300);
    await k.shoot(foe, 'twincut');
    await k.sleep(800);
    await k.shoot(foe, 'twincut');
    await k.sleep(800);

    k.beat('shadowfang', 'nightfall');
    await again();
    await k.shoot(foe, 'thread_through');
    await k.opened(foe, 900);
    await k.shoot(foe, 'shadowfang');
    await k.sleep(900);
    await again();
    k.tries = await k.must(foe, 'nightfall');
    await k.sleep(900);
    await k.opened(foe, 700);
    await k.shoot(foe, 'shadowfang');
    await k.sleep(800);
    await again();
    await k.shoot(foe, 'shadowfang');
    await k.sleep(900);
    await k.windup(foe, 900);
    await k.shoot(foe, 'thread_through');
    await k.opened(foe, 900);
    await k.shoot(foe, 'shadowfang');
    await k.sleep(1000);
    return k.wrap();
  },
};

/** The Wind-Bow: round the meadow ahead of a pack, the folded arrow coming home across it, one breath for the end. */
const wind = {
  color: '#2c6670',
  field: [1990, -992],
  async setup(k) {
    await k.build('strider-wind', WEAK);
    // The captions speak of Longdraw, where the kit's hero has Arrow Fan.
    await k.swap('arrowfan', 'longdraw');
    await k.bar(['quickshot', 'folded_arrow', 'run_wind', 'piercingshot', 'longdraw', 'hundredarrows']);
  },
  async play(k) {
    // Breath to be filled again on the run: loosed away standing still.
    for (let i = 0; i < 4; i++) {
      await k.cast('piercingshot');
      await k.sleep(900);
    }
    await k.foes([
      ['crosshatch_fiend', 7, -2],
      ['plumb_knight', 7, 2],
      ['cragling', 5, 4],
    ]);
    await k.camera(0.9, 12.5, 0.12);
    await k.roll('wind_bow');
    k.keep();
    await k.sleep(600);
    await k.legs([
      ['KeyA', 900],
      ['KeyW', 800],
      ['KeyD', 700],
    ]);

    k.beat('quickshot', 'run_wind');
    await k.shoot(null, 'run_wind');
    let lap = k.legs([
      ['KeyD', 900],
      ['KeyS', 1100],
      ['KeyA', 1200],
      ['KeyW', 900],
    ]);
    for (let i = 0; i < 5; i++) {
      await k.sleep(750);
      await k.shoot(null, 'quickshot');
    }
    await lap;
    // The Breath the legs have filled, held to be read.
    await k.still({ on: '#status', hold: 0.9, zoom: 2.8 });

    await k.far(
      [
        ['crosshatch_fiend', 7, -1],
        ['plumb_knight', 8, 1.5],
        ['cragling', 6, 0],
      ],
      await k.p.probe(),
    );
    k.beat('folded_arrow', 'piercingshot');
    await k.sleep(300);
    // Out through them, and away to one side, so that the way home lies across them.
    await k.shoot(null, 'folded_arrow');
    await k.sleep(200);
    await k.legs([['KeyS', 1000]]);
    await k.legs([['KeyA', 500]]);
    await k.shoot(null, 'piercingshot');
    await k.sleep(500);
    await k.shoot(null, 'folded_arrow');
    await k.sleep(200);
    await k.legs([['KeyW', 1300]]);
    await k.sleep(300);

    await k.far(
      [
        ['plumb_knight', 7, -2],
        ['crosshatch_fiend', 7, 2],
        ['cragling', -6, 1],
        ['sketch_wyvern', 8, 0],
      ],
      await k.p.probe(),
    );
    await k.legs([['KeyA', 500]]);
    k.beat('longdraw', 'hundredarrows');
    // One breath standing, and the whole of the quiver in one shot.
    await k.sleep(400);
    await k.shoot(null, 'longdraw');
    await k.sleep(1500);
    k.tries = await k.must(null, 'hundredarrows');
    await k.sleep(500);
    lap = k.legs([
      ['KeyD', 900],
      ['KeyW', 900],
    ]);
    await k.sleep(2000);
    await lap;
    return k.wrap();
  },
};

/** The Bramble: a road of cords, snare and spikes, doses written into the pack that walks it, all popped at once. */
const bramble = {
  color: '#47601c',
  field: [2012, -1046],
  async setup(k) {
    await k.build('strider-bramble', WEAK);
    // The captions speak of Caltrops too, which the kit's hero has not learned.
    await k.spare('thornshot', 'caltrops');
    await k.bar(['thornshot', 'caltrops', 'snaretrap', 'trip_cord', 'rainofarrows', 'dead_end']);
  },
  async play(k) {
    await k.camera(0.9, 12, 0.12);
    await k.roll('bramble');
    k.keep();
    await k.walk(-1.5, 0);
    await k.sleep(1500);
    await k.walk(0, 0);
    await k.sleep(700);
    // They set out from the edge of the picture, over the open side: the great cap to the other would hide them.
    await k.far(
      [
        ['crosshatch_fiend', -8, -1.5],
        ['plumb_knight', -8, 1],
        ['cragling', -7, 2.5],
      ],
      await k.p.probe(),
    );
    await k.sleep(800);

    // Laid at the pack, and not at some little thing of the meadow's that stands nearer.
    const pack = async () => (await k.near(14)).find((m) => PACK.includes(m.key)) ?? null;

    k.beat('snaretrap', 'trip_cord');
    await k.shoot(await pack(), 'trip_cord');
    await k.sleep(700);
    await k.shoot(null, 'snaretrap');
    await k.sleep(700);
    await k.shoot(null, 'caltrops');
    await k.sleep(500);
    // Back along the road, so that they must walk it.
    await k.walk(3, 0);
    await k.sleep(1000);
    await k.shoot(await pack(), 'trip_cord');
    await k.sleep(1300);

    k.beat('thornshot', 'rainofarrows');
    const mark = await pack();
    for (let i = 0; i < 3; i++) {
      await k.shoot(mark, 'thornshot');
      await k.sleep(600);
    }
    // The doses on it, held to be counted.
    if (mark) await k.still({ who: mark, hold: 1, zoom: 2.2, up: 1.8 });
    await k.shoot(null, 'rainofarrows');
    await k.sleep(900);
    for (let i = 0; i < 2; i++) {
      await k.shoot(null, 'thornshot');
      await k.sleep(600);
    }

    // Venom Burst takes the Caltrops' place on the bar.
    await k.put(1, 'venomburst');
    await k.far(
      [
        ['crosshatch_fiend', -9, -1],
        ['plumb_knight', -10, 2],
      ],
      await k.p.probe(),
    );
    await k.sleep(500);
    k.beat('venomburst', 'dead_end');
    await k.shoot(null, 'venomburst');
    await k.sleep(1200);
    k.tries = await k.must(null, 'dead_end');
    // Two more, to walk the road as it is laid again.
    await k.far(
      [
        ['cragling', -8, -1],
        ['plumb_knight', -9, 2],
      ],
      await k.p.probe(),
    );
    await k.sleep(500);
    await k.shoot(null, 'snaretrap');
    await k.sleep(700);
    await k.shoot(null, 'trip_cord');
    const back = await k.p.probe();
    await k.p.moveTo(back.x + 3.5, back.z + 0.5);
    await k.sleep(600);
    // Doses into whatever the new road holds, and those popped too.
    for (let i = 0; i < 2; i++) {
      await k.shoot(null, 'thornshot');
      await k.sleep(500);
    }
    await k.shoot(null, 'venomburst');
    await k.sleep(1300);
    return k.wrap();
  },
};

/** The hero for the pictures without a fight. */
const dressed = async (k) => {
  await k.build('strider-wind', WEAK);
  await k.bar(['quickshot', 'hundredarrows']);
};

/** The opening: the hero walks up to the camera and looses a hundred arrows, between the name and the hook. */
const opening = {
  field: [2014, -1046],
  setup: dressed,
  async play(k) {
    await k.bare(true);
    await k.camera(0.62, 8.5, 0.8);
    await k.sleep(600);
    await k.roll('opening', 0);
    k.glide([0.62, 8.5, 0.8], [0.55, 7, 0.45], 3400);
    await k.walk(0, 4);
    // Early, so that the arrows are thick in the air by the end of it.
    await k.sleep(600);
    await k.cast('hundredarrows');
    await k.sleep(3000);
    return k.wrap();
  },
};

/** Behind the end card: the hero runs on over the meadow as the camera draws back. */
const end = {
  field: [1984, -996],
  async play(k) {
    await k.bare(true);
    await k.camera(0.55, 7, -0.4);
    await k.roll('end', 0);
    k.glide([0.55, 7, -0.4], [0.75, 12, 0.2], 4400);
    await k.walk(6, 2);
    await k.sleep(4200);
    return k.wrap();
  },
};

export default {
  cls: 'strider',
  hero: 'Gia Huy',
  zone: HOARWOOD,
  opening,
  branches: { needle, wind_bow: wind, bramble },
  end,
};
