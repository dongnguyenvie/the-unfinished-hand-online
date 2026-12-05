// Warden skill VFX recipes: chalk, Cinder Oath, and the Debt Ledger.
import { FX_COLORS } from '../pencil-fx';
import type { Vec3 } from '../pencil-types';
import {
  aimRing,
  BANG,
  dustUp,
  flakes,
  flat,
  held,
  line,
  more,
  out,
  pillar,
  radii,
  scatter,
  spread,
  under,
  UNTIL_RELEASE,
  upright,
  worn,
  type Phase,
  type Pulse,
  type SkillFxRecipe,
  type Stamp,
} from './core';

const { GOLD, WHITE, LEAFY, RED, FLAME, MUSTARD, CHAR, ASH } = FX_COLORS;

// Warden: chalk.
const strikeWind: Phase = { stamps: [flat('slash', 'self', 0.6, UNTIL_RELEASE, ASH)] };
const chalkArc = (size: number): Stamp => flat('slash', 'self', size, 0.25, WHITE);
const chalkDust = (count: number): Phase => ({
  stamps: [],
  scatter: scatter('puff', 'self', count, WHITE, 0.4, 1.4, 1.4, 3, 0.12, 0.35),
});
const bashWind: Phase = { stamps: [worn('hex', 0.45, UNTIL_RELEASE, 1, WHITE)] };
const bashRelease: Phase = {
  stamps: [line('lane', 2.4, 0.9, 0.22, WHITE), flat('ripple', 'self', 1.6, 0.4, ASH)],
};
const cleaveWind: Phase = { stamps: [flat('dashring', 'self', 3, UNTIL_RELEASE, ASH)] };
const cleaveArc: Phase = {
  stamps: [flat('slash', 'self', 3, 0.32, WHITE), more(flat('slash', 'self', 2.7, 0.3, ASH), { t: 50 })],
};
const cracked = (size: number, life: number, color: Vec3): Phase => ({
  stamps: [flat('crack', 'self', size, life, color)],
});
const whirl = (spin: number, ms: number, pulse: Omit<Pulse, 'to'>): SkillFxRecipe => ({
  wind: { stamps: [under('vortex', 0.8, UNTIL_RELEASE, WHITE)] },
  release: {
    stamps: [
      held(more(under('vortex', radii(1), ms / 1000, WHITE), { spin, alpha: 0.7 })),
      // A held ring is drawn at three quarters of its size.
      held(under('ring', radii(1.3), ms / 1000, ASH)),
    ],
  },
  pulse: { ...pulse, to: ms },
});
const whirlDust: Omit<Pulse, 'to'> = {
  stamps: [],
  scatter: scatter('puff', 'self', 2, WHITE, 0.4, 1, 1, 0, 0.1, 0.3),
};
const pyreWind: Phase = { stamps: [line('dots', 7, 0.3, UNTIL_RELEASE, FLAME)] };
const ironWind: Phase = { stamps: [worn('hex', 1, UNTIL_RELEASE, 0.9, ASH)] };
const ironHex = worn('hex', 1.25, 0.9, 0.9, WHITE);
const leapWind: Phase = { stamps: [line('dots', 0, 0.2, 0.5, WHITE), aimRing(0.5, WHITE)] };
/** A leap fires as it is cast; what it lands with comes `air` ms later. */
const leapLand = (air: number, extra: Stamp[]): Phase => ({
  stamps: [
    more(flat('crack', 'aim', radii(0.8), 0.9, WHITE), { t: air }),
    more(flat('shock', 'aim', 0, 0.4, ASH), { t: air, light: true }),
    ...extra,
  ],
  scatter: { ...dustUp('aim', 6), t: air },
});
const comet = more(flat('streak', 'self', 0.4, 0, WHITE), { fly: true });
const skid: Phase = { stamps: [line('underline', 2, 0.6, 0.4, ASH), out('underline', 2.4, 0.6, 0.4, ASH)] };
const charge = (width: number, life: number): Phase => ({
  stamps: [line('lane', 9, width, life, WHITE)],
  scatter: dustUp('self', 5),
});
/** Earthsplitter's blast falls 450 ms after the release. */
const split = (crack: Stamp, extra: Stamp[]): SkillFxRecipe => ({
  wind: { stamps: [worn('ring', 1, UNTIL_RELEASE, 1.8, WHITE)] },
  release: { stamps: [flat('slash', 'self', 1.8, 0.25, WHITE)] },
  impact: {
    stamps: [more(crack, { t: 450 }), more(flat('shock', 'aim', 0, 0.4, ASH), { t: 450, light: true }), ...extra],
    scatter: { ...flakes('aim', 8, ASH), t: 450 },
  },
});
const faultLine = line('crack', 0, 0.8, 1.1, WHITE);
const lastStand = (ms: number): SkillFxRecipe => ({
  wind: { stamps: [more(pillar('self', 0.6, UNTIL_RELEASE, 3, WHITE), { follow: true })] },
  release: {
    stamps: [
      held(under('ring', 1.4, ms / 1000, WHITE)),
      more(held(worn('sigil', 0.8, ms / 1000, 2.6, WHITE)), { light: true }),
    ],
    // The end: the life the stand held back.
    scatter: { ...scatter('heal', 'self', 6, LEAFY, 0.6, 1.1, 0, 0, 0.16, 0.9), t: ms, follow: true },
  },
});

// The Debt Ledger: ruled lines and red pencil.
/** The entry struck through over a foe another hero collects from; the player's own collecting is branch-fx.ts's. */
const redRule = more(upright('strike', 'self', 0.75, 0.4, 1.2, RED), { tall: 0.15, rot: Math.PI / 2, others: true });
const ledgerCuts = (size: number): Stamp[] => [
  more(line('strike', size, 0.11, 0.3, RED), { turn: -0.35 }),
  more(line('strike', size, 0.11, 0.3, RED), { turn: 0.35, t: 90 }),
];
/** Page-Ripper's cone: its reach, and half its angle. */
const PAGE_REACH = 9;
const PAGE_HALF = 0.6;

export const WARDEN_FX: Record<string, SkillFxRecipe> = {
  strike: {
    wind: strikeWind,
    release: { stamps: [chalkArc(2)] },
    impact: { stamps: [flat('mark', 'aim', 0.6, 0.5, ASH)] },
    onHit: chalkDust(4),
  },
  // Pommel Check: the blunt end.
  'strike:a': {
    wind: strikeWind,
    release: { stamps: [chalkArc(1.6), line('strike', 2, 0.16, 0.3, ASH)] },
    onHit: {
      stamps: [flat('ripple', 'self', 0.9, 0.35, ASH)],
      scatter: scatter('puff', 'self', 3, WHITE, 0.4, 1.2, 1.2, 3, 0.12, 0.35),
    },
  },
  'strike:b': { wind: strikeWind, release: { stamps: [chalkArc(2.8)] }, onHit: chalkDust(3) },
  bash: { wind: bashWind, release: bashRelease, onHit: { stamps: [BANG] } },
  'bash:a': {
    wind: bashWind,
    release: { stamps: [flat('shock', 'self', 2, 0.4, WHITE)] },
    onHit: { stamps: [BANG] },
  },
  'bash:b': {
    wind: bashWind,
    release: bashRelease,
    onHit: { stamps: [BANG], scatter: scatter('spark', 'self', 2, GOLD, 0.3, 3, 1.4, 3, 0.14, 0.35) },
  },
  cinderstroke: {
    wind: { stamps: [flat('slash', 'self', 0.6, UNTIL_RELEASE, FLAME)] },
    release: {
      stamps: [flat('slash', 'self', 2, 0.28, WHITE), more(flat('slash', 'self', 1.9, 0.26, FLAME), { t: 40 })],
    },
    onHit: { stamps: [upright('flames', 'self', 0.4, 0.6, 0.8, FLAME)], scatter: flakes('self', 2, ASH, 2) },
  },
  'cinderstroke:a': {
    wind: { stamps: [flat('slash', 'self', 0.6, UNTIL_RELEASE, FLAME)] },
    release: { stamps: [flat('slash', 'self', 2.8, 0.3, FLAME)] },
    onHit: { stamps: [upright('flames', 'self', 0.4, 0.6, 0.8, FLAME)], scatter: flakes('self', 3, ASH, 2) },
  },
  cleave: { wind: cleaveWind, release: cleaveArc, onHit: cracked(0.5, 0.7, ASH) },
  // Full Circle.
  'cleave:a': {
    wind: cleaveWind,
    release: { stamps: [flat('shock', 'self', 3, 0.38, WHITE), flat('ring', 'self', 3, 0.45, ASH)] },
    onHit: cracked(0.5, 0.7, ASH),
  },
  // Sundering.
  'cleave:b': { wind: cleaveWind, release: cleaveArc, onHit: cracked(0.6, 0.9, RED) },
  // A spin that walks: its marks stay on the hero while it lasts.
  whirl: whirl(9, 2000, whirlDust),
  // Undertow draws in: it spins the other way, and its pulse points back at the hero.
  'whirl:a': whirl(-9, 2000, { stamps: [line('streak', 1, 0.12, 0.25, WHITE)] }),
  // Long Spin runs until the Rage is gone, about six seconds of drain from a full bar.
  'whirl:b': whirl(9, 6000, whirlDust),
  reaping: {
    wind: { stamps: [flat('arc', 'self', 1.6, UNTIL_RELEASE, RED)] },
    release: {
      stamps: [flat('slash', 'self', 2.8, 0.32, RED), more(flat('slash', 'self', 2.5, 0.28, WHITE), { t: 40 })],
    },
    onHit: { stamps: [redRule], scatter: scatter('mote', 'self', 4, RED, 0.4, 1.4, 1.2, 6, 0.1, 0.6) },
  },
  // Broad Scythe: all the way round.
  'reaping:b': {
    wind: { stamps: [flat('arc', 'self', 1.6, UNTIL_RELEASE, RED)] },
    release: { stamps: [flat('shock', 'self', 2.8, 0.36, RED), flat('slash', 'self', 2.8, 0.3, WHITE)] },
    onHit: { stamps: [redRule], scatter: scatter('mote', 'self', 3, RED, 0.4, 1.4, 1.2, 6, 0.1, 0.6) },
  },
  // The Debt Ledger. The tally, what is collected and what it is worth are branch-fx.ts's.
  debt_cut: {
    wind: { stamps: [line('dots', 1.8, 0.07, UNTIL_RELEASE, RED)] },
    release: { stamps: ledgerCuts(1.9) },
    onHit: { stamps: [more(upright('strike', 'self', 0.08, 0.3, 1.2, RED), { tall: 4 })] },
  },
  call_in: {
    wind: { stamps: [line('underline', 3, 0.5, 0.3, RED)] },
    release: {
      stamps: [line('lane', 8, 0.75, 0.4, RED), more(line('strike', 8, 0.13, 0.55, RED), { t: 60 })],
      scatter: scatter('bit', 'line', 6, WHITE, 0.4, 1.8, 0.8, 4, 0.12, 0.6),
    },
    onHit: { stamps: [redRule] },
  },
  page_ripper: {
    wind: { stamps: [more(flat('tornpage', 'self', 3, 0.5, RED), { fan: PAGE_HALF, alpha: 0.5 })] },
    release: {
      stamps: [
        more(flat('tornpage', 'self', PAGE_REACH, 1, RED), { fan: PAGE_HALF, light: true }),
        ...[2.4, 4.4, 6.4].map((ahead, i) =>
          more(out('sheet', ahead, 0.55, 0.9, WHITE), { up: 1.1, side: i % 2 ? 1.3 : -1.1, t: 120 * i }),
        ),
      ],
      scatter: { ...scatter('bit', 'line', 8, WHITE, 1.2, 2.6, 1, 4, 0.14, 0.9), t: 100 },
    },
    onHit: { stamps: [redRule] },
    shake: 0.18,
  },
  // Cinder Oath. The lines, the waves and what is taken up are branch-fx.ts's, from the sim's own events.
  pyreline: { wind: pyreWind, release: { stamps: [line('lane', 7, 0.5, 0.4, FLAME)] } },
  // Three Pyres: a fan of short ones.
  'pyreline:a': {
    wind: { stamps: spread(line('dots', 5, 0.25, UNTIL_RELEASE, FLAME), [-15, 0, 15]) },
    release: { stamps: spread(line('lane', 5, 0.4, 0.4, FLAME), [-15, 0, 15]) },
  },
  take_fire: {
    release: {
      stamps: [line('lane', 8, 0.6, 0.45, FLAME), more(under('ring', 1.6, 0.45, FLAME), { grow: -1.6 })],
      scatter: flakes('self', 5, ASH),
    },
  },
  // Its boards and its shove are branch-fx.ts's.
  keep_door: { release: { stamps: [], scatter: dustUp('self', 5) } },
  rally: {
    wind: { stamps: [worn('caret', 0.5, UNTIL_RELEASE, 1.4, WHITE)] },
    release: {
      stamps: [
        more(flat('ring', 'self', 2.5, 0.6, WHITE), { grow: 1 }),
        more(flat('ring', 'self', 2.5, 0.6, MUSTARD), { t: 120 }),
      ],
      scatter: scatter('spark', 'self', 5, GOLD, 0.4, 2, 1.4, 3, 0.14, 0.5),
    },
  },
  // The Barrier it raises is the resource effect (resource-fx.ts): one ring, from the Barrier held.
  ironhide: { wind: ironWind, release: { stamps: [ironHex] } },
  // Spiked.
  'ironhide:a': { wind: ironWind, release: { stamps: [ironHex, worn('spikes', 1.3, 0.6, 0.9, WHITE)] } },
  shieldwall: {
    wind: { stamps: [line('underline', 2, 0.4, UNTIL_RELEASE, WHITE)] },
    release: {
      stamps: [flat('shock', 'self', 0, 0.45, WHITE), worn('hex', 1.3, 0.9, 0.9, WHITE)],
      scatter: dustUp('self', 6),
    },
    onHit: { stamps: [BANG] },
  },
  leap: { wind: leapWind, release: { stamps: [comet] }, impact: leapLand(500, []) },
  // Quake.
  'leap:a': {
    wind: leapWind,
    release: { stamps: [comet] },
    impact: leapLand(500, [more(flat('shock', 'aim', radii(1.2), 0.45, WHITE), { t: 750 })]),
  },
  charge: { wind: skid, release: charge(0.8, 0.45), onHit: { stamps: [BANG] } },
  // Battering Ram.
  'charge:b': {
    wind: skid,
    release: charge(1.3, 0.5),
    onHit: { stamps: [BANG, line('streak', 0.8, 0.15, 0.3, ASH)] },
  },
  earthsplitter: split(faultLine, []),
  // Fault Line: a lane ahead, from the feet.
  'earthsplitter:a': split(line('crack', 6, 0.8, 1.3, WHITE), []),
  // Chalk Counter: the Barrier it breaks goes with the blow.
  'earthsplitter:b': split(faultLine, [more(flat('doorfoot', 'aim', radii(0.9), 0.5, WHITE), { t: 450 })]),
  brand: {
    wind: { stamps: [worn('sigil', 0.3, UNTIL_RELEASE, 1, FLAME)] },
    release: { stamps: [held(worn('flames', 0.6, 8, 1, FLAME))] },
    pulse: { stamps: [], scatter: scatter('spark', 'self', 2, FLAME, 0.3, 2, 1.4, 3, 0.12, 0.3), to: 8000 },
  },
  laststand: lastStand(10000),
  // Lasting.
  'laststand:a': lastStand(15000),
  // The boulders fall along the lines, where the sim says: each Blast is one.
  avalanche: {
    wind: { stamps: [worn('spikes', 1.1, UNTIL_RELEASE, 1.6, FLAME)] },
    release: { stamps: [flat('slash', 'self', 1.8, 0.25, WHITE)] },
    falls: {
      stamps: [
        flat('shock', 'aim', radii(0.9), 0.38, ASH),
        flat('crack', 'aim', 1.2, 0.9, CHAR),
        more(upright('flames', 'aim', 1.1, 0.6, 0.9, FLAME), { light: true }),
      ],
      scatter: flakes('aim', 4, ASH),
      from: 200,
      to: 3200,
    },
    shake: 0.15,
  },
  // One hard drag: a chain out and back.
  hauling: {
    wind: { stamps: [aimRing(UNTIL_RELEASE, WHITE)] },
    release: { stamps: [line('links', 0, 0.16, 0.35, WHITE)] },
    impact: {
      stamps: [flat('ring', 'aim', radii(1), 0.35, WHITE), more(line('streak', 0, 0.3, 0.3, WHITE), { t: 60 })],
    },
    onHit: { stamps: [line('links', 2.2, 0.12, 0.4, WHITE)] },
  },
};
