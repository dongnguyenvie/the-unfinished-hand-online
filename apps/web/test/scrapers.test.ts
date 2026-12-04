// `pnpm --filter web test:scrapers`: what the client keeps of the Scrapers (`scrapers.ts`, no DOM, renderer or i18n
// import): the hunts of the own hero, which one the zone may pick by itself, whose talk is hidden.
import assert from 'node:assert/strict';
import { test } from 'node:test';

import {
  ENGAGED_MAX,
  HUNT,
  NAME_WAIT_S,
  Scrapers,
  scraperLook,
  SCRAPER_LOOK,
  type ScraperSeen,
  TOLD,
  ZFLAG_HOSTILE,
  ZFLAG_SCRAPER,
} from '../src/features/mmo/scrapers.ts';

const OWN = 0;
/** A Scraper's calm zone flags, with the PK bits a plain player may carry too. */
const CALM = ZFLAG_SCRAPER;
const FIGHT = ZFLAG_SCRAPER | ZFLAG_HOSTILE;
/** A plain player in Free-kill (an aggressor): no Scraper bit. */
const PLAYER = (1 << 6) | ZFLAG_HOSTILE;

/** What the zone asks of the Scrapers for the lines and the blips; the same object each time, as the zone loop does. */
const view: ScraperSeen = { x: 0, z: 0, name: '', level: 0, cls: -1 };
const seen = (s: Scrapers, slot: number, flags = CALM, name = `scraper-${slot}`): void =>
  s.see(slot, 10 + slot, -4, flags, name, 12, 2);

test('the look of a plate: a player, a calm Scraper, one fighting the receiver', () => {
  assert.equal(scraperLook(0), SCRAPER_LOOK.player);
  assert.equal(scraperLook(PLAYER), SCRAPER_LOOK.player, 'HOSTILE alone is any player in Free-kill');
  assert.equal(scraperLook(ZFLAG_SCRAPER), SCRAPER_LOOK.calm);
  assert.equal(scraperLook(ZFLAG_SCRAPER | ZFLAG_HOSTILE), SCRAPER_LOOK.fight);
  // Bit 3 is ELITE on a monster: the caller passes an avatar's flags, the kind told them apart.
  assert.equal(scraperLook(CALM | (1 << 5) | (1 << 8)), SCRAPER_LOOK.calm);
});

test('an avatar is a Scraper by its flag, and what was seen of it is kept', () => {
  const s = new Scrapers(16);
  assert.equal(s.is(3), false);
  seen(s, 3, PLAYER, 'nolan');
  assert.equal(s.is(3), false, 'a player is never one');
  s.at(3, view);
  assert.equal(view.name, '', 'a player is never one');
  seen(s, 3);
  assert.equal(s.is(3), true);
  s.at(3, view);
  assert.equal(view.name, 'scraper-3');
  assert.equal(view.level, 12);
  assert.equal(view.cls, 2);
  assert.equal(view.x, 13);
  assert.equal(view.z, -4);
});

test('the own hero is warned once, and a calm Scraper is never picked by itself', () => {
  const s = new Scrapers(16);
  seen(s, 5);
  assert.equal(s.event(OWN, 5, HUNT.warned, OWN, 1), TOLD.warned);
  assert.equal(s.isEngaged(5), true);
  assert.equal(s.engagedCount, 1);
  assert.equal(s.engagedAt(0), 5);
  assert.equal(s.mayPick(5, CALM), false, 'hunting, but not fighting yet');
  assert.equal(s.mayPick(5, FIGHT), true);
  // The same warning again is the same hunt.
  assert.equal(s.event(OWN, 5, HUNT.warned, OWN, 2), TOLD.warned);
  assert.equal(s.engagedCount, 1);
});

test('fight and provoked keep the hunt and tell nothing', () => {
  const s = new Scrapers(16);
  seen(s, 5);
  seen(s, 6);
  assert.equal(s.event(OWN, 5, HUNT.provoked, OWN, 1), TOLD.none);
  assert.equal(s.event(OWN, 6, HUNT.fight, OWN, 1), TOLD.none);
  assert.equal(s.isEngaged(5), true);
  assert.equal(s.isEngaged(6), true);
  assert.equal(s.engagedCount, 2);
});

test('an event of another player is nothing', () => {
  const s = new Scrapers(16);
  seen(s, 5);
  assert.equal(s.event(9, 5, HUNT.warned, OWN, 1), TOLD.none);
  assert.equal(s.event(OWN, 5, HUNT.warned, 9, 1), TOLD.none, 'we are not the hero of this client');
  assert.equal(s.event(OWN, 99, HUNT.warned, OWN, 1), TOLD.none, 'no such slot');
  assert.equal(s.event(OWN, 5, 77, OWN, 1), TOLD.none, 'a code this client does not know');
  assert.equal(s.engagedCount, 0);
});

test('the end of a hunt tells one line and takes the Scraper out of the picks', () => {
  const ends: [number, number][] = [
    [HUNT.escaped, TOLD.escaped],
    [HUNT.slain, TOLD.slain],
    [HUNT.fell, TOLD.fell],
  ];
  for (const [code, told] of ends) {
    const s = new Scrapers(16);
    seen(s, 5, FIGHT);
    s.event(OWN, 5, HUNT.warned, OWN, 1);
    assert.equal(s.mayPick(5, FIGHT), true);
    assert.equal(s.event(OWN, 5, code, OWN, 9), told);
    assert.equal(s.isEngaged(5), false);
    assert.equal(s.engagedCount, 0);
    assert.equal(s.mayPick(5, FIGHT), false, 'HOSTILE for one more frame, but no more a hunt');
    assert.equal(s.event(OWN, 5, code, OWN, 10), told, 'the end again is told again: harmless');
  }
});

test('two hunts end apart', () => {
  const s = new Scrapers(16);
  seen(s, 4, FIGHT);
  seen(s, 7, FIGHT);
  s.event(OWN, 4, HUNT.warned, OWN, 1);
  s.event(OWN, 7, HUNT.warned, OWN, 1);
  assert.equal(s.event(OWN, 4, HUNT.escaped, OWN, 3), TOLD.escaped);
  assert.equal(s.isEngaged(4), false);
  assert.equal(s.isEngaged(7), true);
  assert.equal(s.engagedCount, 1);
  assert.equal(s.engagedAt(0), 7);
});

test('a plain player is never picked by the Scrapers, whatever their flags', () => {
  const s = new Scrapers(16);
  seen(s, 2, PLAYER, 'nolan');
  // No event of ours names a plain player, but a slot could be reused by one.
  assert.equal(s.mayPick(2, PLAYER), false);
});

test('a warning whose Scraper has no name yet waits for it', () => {
  const s = new Scrapers(16);
  assert.equal(s.event(OWN, 5, HUNT.warned, OWN, 10), TOLD.none);
  assert.equal(s.isEngaged(5), true, 'the blip and the pick do not wait for the name');
  assert.equal(s.due(10.5), -1);
  // The figure comes without its info: still no name.
  s.see(5, 3, 4, FIGHT, '', 12, 1);
  assert.equal(s.due(10.6), -1);
  // The name comes.
  s.see(5, 3, 4, FIGHT, 'Khai Muc', 12, 1);
  assert.equal(s.due(10.7), 5);
  assert.equal(s.due(10.8), -1, 'told once');
});

test('a warning that waited too long makes do without the name', () => {
  const s = new Scrapers(16);
  s.event(OWN, 5, HUNT.warned, OWN, 10);
  assert.equal(s.due(10 + NAME_WAIT_S - 0.01), -1);
  assert.equal(s.due(10 + NAME_WAIT_S), 5);
  assert.equal(s.due(30), -1);
});

test('a hunt that ended before its warning was shown tells nothing', () => {
  const s = new Scrapers(16);
  s.event(OWN, 5, HUNT.warned, OWN, 10);
  assert.equal(s.event(OWN, 5, HUNT.escaped, OWN, 11), TOLD.none);
  assert.equal(s.due(50), -1);
  assert.equal(s.isEngaged(5), false);
});

test('a slot that is another entity now is no Scraper and its hunt is over', () => {
  const s = new Scrapers(16);
  seen(s, 5, FIGHT);
  s.event(OWN, 5, HUNT.warned, OWN, 1);
  s.event(OWN, 5, HUNT.fight, OWN, 2);
  s.forget(5);
  s.at(5, view);
  assert.equal(view.name, '');
  assert.equal(view.cls, -1);
  assert.equal(s.isEngaged(5), false);
  assert.equal(s.mayPick(5, FIGHT), false);
});

test('a warning that came before the figure outlives the new generation of its slot', () => {
  const s = new Scrapers(16);
  assert.equal(s.event(OWN, 5, HUNT.warned, OWN, 1), TOLD.none);
  s.forget(5);
  assert.equal(s.isEngaged(5), true);
  seen(s, 5, FIGHT);
  assert.equal(s.due(1.1), 5);
});

test('after a rejoin nothing is guessed', () => {
  const s = new Scrapers(16);
  seen(s, 5, FIGHT);
  s.event(OWN, 5, HUNT.warned, OWN, 1);
  s.hideTalk = true;
  s.reset();
  assert.equal(s.is(5), false);
  assert.equal(s.engagedCount, 0);
  assert.equal(s.hides('scraper-5'), false);
  assert.equal(s.hideTalk, true, 'a setting, not a fact of the zone');
});

test('past the most hunts one hero keeps, a hunt is known as a Scraper only', () => {
  const s = new Scrapers(64);
  for (let i = 1; i <= ENGAGED_MAX + 1; i++) {
    seen(s, i, FIGHT);
    assert.equal(s.event(OWN, i, HUNT.provoked, OWN, 1), TOLD.none);
  }
  assert.equal(s.engagedCount, ENGAGED_MAX);
  assert.equal(s.isEngaged(ENGAGED_MAX + 1), false);
  assert.equal(s.is(ENGAGED_MAX + 1), true);
  // One ends: the last one is not brought in behind it.
  assert.equal(s.event(OWN, 1, HUNT.slain, OWN, 2), TOLD.slain);
  assert.equal(s.engagedCount, ENGAGED_MAX - 1);
  assert.equal(s.isEngaged(ENGAGED_MAX + 1), false);
});

test('the say lines of a Scraper are hidden with the setting, and only theirs', () => {
  const s = new Scrapers(16);
  seen(s, 5);
  seen(s, 6, PLAYER, 'nolan');
  s.hideTalk = false;
  assert.equal(s.hides('scraper-5'), false, 'off by default');
  s.hideTalk = true;
  assert.equal(s.hides('scraper-5'), true);
  assert.equal(s.hides('nolan'), false);
  assert.equal(s.hides(''), false, 'a system line has no speaker');
  // A Scraper out of sight is still one.
  assert.equal(s.hides('scraper-6'), false, 'slot 6 is a player');
  s.forget(5);
  assert.equal(s.hides('scraper-5'), false);
});
