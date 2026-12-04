// The Warden's class video: what is played in each part. A part's `setup` is not filmed; `play` runs between the clip's
// start and end. The first three seconds of a branch lie under its title card. `k.beat(...)` brings up the caption that
// names those skills (.local/class-videos/words/warden.json), `k.still(...)` holds a small sign on screen.

/** The Wall: a pack round a slow, heavy blow to read, and two that shoot. */
const wall = {
  color: '#2d4673',
  field: [-100, -64],
  async setup(k) {
    // The weakest gear, as in the other branches: the pack has to live long enough to be held.
    await k.build('warden-wall', { ilvl: 1, rarity: 0 });
    // The kit's Wall hero has Rallying Cry where the captions speak of Iron Hide.
    await k.swap('rally', 'ironhide');
    await k.bar(['bash', 'ironhide', 'keep_door', 'shieldwall', 'earthsplitter', 'laststand']);
  },
  async play(k) {
    const [ogre] = await k.foes([
      ['blot_ogre', 7.5, -0.5],
      ['bristlehog', 6, -3],
      ['bristlehog', 7, 2],
      ['bristlehog', 5, 3],
      ['frame_hanger', 7, -3.5],
    ]);
    await k.camera(0.78, 9.5, 0.12);
    await k.roll('wall');
    k.keep();
    await k.sleep(1200);
    await k.walk(2, 0);
    await k.sleep(1800);

    k.beat('bash', 'ironhide');
    await k.aim(null, true);
    await k.cast('bash');
    await k.sleep(750);
    await k.cast('ironhide');
    await k.sleep(800);
    await k.aim(null, true);
    await k.cast('bash');
    await k.sleep(900);
    await k.aim(null, true);
    await k.cast('bash');
    await k.sleep(900);

    // A second pack waits off the picture, and comes in for the last beat.
    await k.far([
      ['bristlehog', 12, -2],
      ['bristlehog', 12, 1],
      ['bristlehog', 13, 3],
      ['charcoal_hound', 12, 4],
    ]);
    // The bashing goes on until the ogre winds up its heavy blow: that is when the gate is kept.
    await k.aim(ogre);
    for (let i = 0; i < 4 && !(await k.windup(ogre, 700)); i++) {
      await k.aim(ogre, true);
      await k.cast('bash');
    }
    k.beat('keep_door', 'shieldwall');
    await k.sleep(450);
    await k.aim(ogre);
    await k.cast('keep_door');
    await k.sleep(420);
    await k.still({ hold: 1.1, zoom: 1.6, dx: 60 });
    await k.sleep(1300);
    await k.cast('shieldwall');
    await k.sleep(1400);

    k.beat('earthsplitter', 'laststand');
    await k.walk(7, 0);
    await k.sleep(900);
    await k.cast('laststand');
    await k.sleep(1100);
    await k.aim(null, true);
    await k.cast('bash');
    await k.sleep(900);
    await k.aim(null);
    await k.cast('earthsplitter');
    await k.sleep(1100);
    await k.aim(null, true);
    await k.cast('bash');
    await k.sleep(700);
    await k.aim(null);
    await k.cast('earthsplitter');
    await k.sleep(1000);
    return k.wrap();
  },
};

/** The Debt Ledger: one tough debtor to write on, then a pack to collect from. */
const ledger = {
  color: '#9a2616',
  field: [-36, -130],
  async setup(k) {
    // The weakest gear: the debtor has to live while its strokes are written.
    await k.build('warden-ledger', { ilvl: 1, rarity: 0 });
  },
  async play(k) {
    const [fiend] = await k.foes([['crosshatch_fiend', 7, 0]]);
    await k.camera(0.78, 9.5, 0.12);
    await k.roll('debt_ledger');
    k.keep();
    await k.sleep(1000);
    await k.close(fiend, 2.2);
    await k.sleep(2000);

    k.beat('debt_cut', 'whirl');
    for (let i = 0; i < 4; i++) {
      await k.aim(fiend, true);
      await k.cast('debt_cut');
      await k.sleep(640);
    }
    await k.aim(fiend);
    await k.sleep(500);
    await k.still({ who: fiend, hold: 1.3, zoom: 2.2, up: 2.4, dx: 130 });
    // The pack comes in from off the picture.
    await k.far([
      ['bristlehog', 9, -2],
      ['bristlehog', 9, 2],
      ['bristlehog', 10, 0],
      ['charcoal_hound', 10, 3],
      ['charcoal_hound', 10, -3],
    ]);
    await k.aim(fiend, true);
    await k.cast('debt_cut');
    await k.sleep(600);

    k.beat('call_in', 'whirl');
    await k.walk(2, 2.5);
    await k.sleep(800);
    await k.aim(fiend);
    await k.cast('call_in');
    await k.sleep(1000);
    await k.cast('whirl');
    await k.walk(7, 0.5);
    await k.sleep(1100);
    await k.walk(6, -1.5);
    await k.sleep(900);
    // A stroke or two more on those round the hero.
    for (let i = 0; i < 3; i++) {
      const near = await k.near(5);
      if (near.length) await k.p.target(near[i % near.length].slot, true);
      await k.cast('debt_cut');
      await k.sleep(560);
    }

    k.beat('page_ripper', 'reaping');
    await k.aim(null);
    await k.cast('page_ripper');
    await k.sleep(1500);
    let mark = null;
    for (let i = 0; i < 3; i++) {
      mark = await k.aim(mark, true);
      await k.cast('debt_cut');
      await k.sleep(600);
    }
    await k.aim(mark);
    await k.cast('reaping');
    await k.sleep(560);
    await k.still({ who: mark ?? undefined, hold: 1, zoom: 1.7, up: 1.6 });
    await k.sleep(500);
    return k.wrap();
  },
};

/** The Cinder Oath: packs that must come through fire. */
const cinder = {
  color: '#a8480a',
  field: [-100, -130],
  async setup(k) {
    await k.build('warden-cinder', { ilvl: 1, rarity: 0 });
  },
  async play(k) {
    const [, hound] = await k.foes([
      ['bristlehog', 7, -2],
      ['charcoal_hound', 7, 0],
      ['bristlehog', 7, 2],
      ['charcoal_hound', 7, 3.5],
    ]);
    await k.camera(0.82, 10.5, 0.12);
    await k.roll('cinder_oath');
    k.keep();
    await k.sleep(1000);
    await k.walk(1.5, 0);
    await k.sleep(1500);
    // The first line costs Resolve the hero does not have yet: a tonic, as a player drinks it.
    await k.p.cast(7);
    await k.sleep(500);

    k.beat('pyreline', 'cinderstroke');
    await k.aim(hound);
    await k.cast('pyreline');
    await k.sleep(1000);
    await k.walk(-2, 0);
    await k.sleep(1000);
    await k.aim(null, true);
    await k.cast('cinderstroke');
    await k.sleep(750);
    await k.walk(-3.5, 1.5);
    await k.sleep(700);
    await k.aim(null);
    await k.cast('pyreline');
    await k.sleep(900);
    await k.aim(null, true);
    await k.cast('cinderstroke');
    await k.sleep(700);

    // A second pack comes in from off the picture.
    await k.far(
      [
        ['charcoal_hound', 10, -2],
        ['bristlehog', 10, 1],
        ['bristlehog', 10, 3],
        ['charcoal_hound', 9, -4],
      ],
      await k.p.probe(),
    );
    k.beat('hauling', 'take_fire');
    await k.walk(-4, 0);
    await k.sleep(1700);
    await k.aim(null);
    await k.cast('hauling');
    await k.sleep(1200);
    await k.aim(null);
    await k.cast('take_fire');
    await k.sleep(750);
    await k.still({ hold: 1.1, zoom: 1.8, up: 1.4 });
    for (let i = 0; i < 2; i++) {
      await k.aim(null, true);
      await k.cast('cinderstroke');
      await k.sleep(750);
    }

    k.beat('avalanche', 'brand');
    await k.ready();
    await k.p.cast(7);
    await k.sleep(250);
    await k.aim(null);
    await k.cast('pyreline');
    await k.sleep(800);
    await k.cast('brand');
    await k.sleep(400);
    await k.aim(null);
    await k.cast('avalanche');
    await k.sleep(1500);
    await k.aim(null, true);
    await k.cast('cinderstroke');
    await k.sleep(800);
    await k.aim(null, true);
    await k.cast('cinderstroke');
    await k.sleep(900);
    return k.wrap();
  },
};

/** The hero for the pictures without a fight (the opening and the end card), dressed as in the fights. */
const dressed = async (k) => {
  await k.build('warden-wall', { ilvl: 1, rarity: 0 });
  await k.bar(['shieldwall', 'bash']);
};

/** The opening: the hero walks up to the camera and raises the shield, between the class's name and the hook. */
const opening = {
  field: [-100, -68],
  setup: dressed,
  async play(k) {
    await k.bare(true);
    await k.camera(0.62, 8.5, 0.8);
    // The tonic's Resolve, for the shield.
    await k.p.cast(7);
    await k.sleep(900);
    await k.roll('opening', 0);
    k.glide([0.62, 8.5, 0.8], [0.52, 6.2, 0.45], 3400);
    await k.walk(0, 4.5);
    await k.sleep(1500);
    await k.cast('shieldwall');
    await k.sleep(2100);
    return k.wrap();
  },
};

/** Behind the end card: the hero walks on as the camera draws back. No setup: it follows the opening, gear and all. */
const end = {
  field: [-100, -130],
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
  cls: 'warden',
  hero: 'Bảo Khang',
  opening,
  branches: { wall, debt_ledger: ledger, cinder_oath: cinder },
  end,
};
