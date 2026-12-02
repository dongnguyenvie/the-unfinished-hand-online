// `pnpm --filter web test:chat`: what the chat field's Enter key does (chat-send.ts) and the keyboard's box
// (shared/keyboard-viewport.ts).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  ECHO_MS,
  enterAction,
  isSentEcho,
  SEND_GUARD_MS,
  submitAction,
  type EnterContext,
  type EnterKey,
} from '../src/features/mmo/chat-send.ts';
import { KEYBOARD_MIN_PX, keyboardBox } from '../src/shared/keyboard-viewport.ts';

const enter = (o: Partial<EnterKey> = {}): EnterKey => ({
  key: 'Enter',
  keyCode: 13,
  isComposing: false,
  repeat: false,
  ...o,
});
const ctx = (o: Partial<EnterContext> = {}): EnterContext => ({
  touch: false,
  composing: false,
  value: 'xin chào',
  shareArmed: false,
  busy: false,
  sinceSendMs: 10_000,
  ...o,
});

test('Enter sends the first time, on a desktop and on a phone', () => {
  assert.equal(enterAction(enter(), ctx()), 'send');
  assert.equal(enterAction(enter(), ctx({ touch: true })), 'send');
});

test('other keys are not ours', () => {
  assert.equal(enterAction(enter({ key: 'a', keyCode: 65 }), ctx()), 'pass');
  assert.equal(enterAction(enter({ key: 'Unidentified', keyCode: 229 }), ctx({ touch: true })), 'pass');
});

test('a desktop IME confirming its composition does not send', () => {
  assert.equal(enterAction(enter({ isComposing: true }), ctx()), 'pass');
  // Safari: compositionend came first, the Enter has isComposing false and keyCode 229.
  assert.equal(enterAction(enter({ keyCode: 229 }), ctx()), 'pass');
  assert.equal(enterAction(enter(), ctx({ composing: true })), 'pass');
});

test('on a phone, Return sends with the last syllable still marked, and Android keyCode 229', () => {
  assert.equal(enterAction(enter({ isComposing: true }), ctx({ touch: true, composing: true })), 'send');
  assert.equal(enterAction(enter({ keyCode: 229 }), ctx({ touch: true })), 'send');
});

test('an empty field closes the keyboard; the armed pin lets a line with no words go', () => {
  assert.equal(enterAction(enter(), ctx({ value: '' })), 'close');
  assert.equal(enterAction(enter(), ctx({ value: '   ' })), 'close');
  assert.equal(enterAction(enter(), ctx({ value: '', shareArmed: true })), 'send');
});

test('never twice: a held key, a send on its way, the same press by another path', () => {
  assert.equal(enterAction(enter({ repeat: true }), ctx()), 'swallow');
  assert.equal(enterAction(enter(), ctx({ busy: true })), 'swallow');
  assert.equal(enterAction(enter(), ctx({ sinceSendMs: SEND_GUARD_MS - 1 })), 'swallow');
  assert.equal(enterAction(enter(), ctx({ sinceSendMs: SEND_GUARD_MS })), 'send');
  // A second Enter right after a send does not close the keyboard it just kept up.
  assert.equal(enterAction(enter(), ctx({ value: '', sinceSendMs: 50 })), 'swallow');
});

test('the Send button and beforeinput send once, and never on an empty field', () => {
  const c = { value: 'hi', shareArmed: false, busy: false, sinceSendMs: 5_000 };
  assert.equal(submitAction(c), 'send');
  assert.equal(submitAction({ ...c, value: '' }), 'none');
  assert.equal(submitAction({ ...c, value: '', shareArmed: true }), 'send');
  assert.equal(submitAction({ ...c, sinceSendMs: 20 }), 'none');
  assert.equal(submitAction({ ...c, busy: true }), 'none');
});

test('a late composition echo of the sent line is dropped, a new line is not', () => {
  assert.equal(isSentEcho('xin chào', 'xin chào', 30), true);
  assert.equal(isSentEcho('xin chào ', 'xin chào', 30), true);
  assert.equal(isSentEcho('xin chào', 'xin chào', ECHO_MS), false);
  assert.equal(isSentEcho('xin', 'xin chào', 30), false);
  assert.equal(isSentEcho('', '', 0), false);
});

test('the keyboard box: shrunken visual viewport, a pan, no keyboard, no visualViewport', () => {
  assert.deepEqual(keyboardBox({ height: 180, offsetTop: 0 }, 390), { up: true, top: 0, height: 180, bottom: 210 });
  // iOS panned the page down by 40 px: the visible area starts there, the keyboard is the same size.
  assert.deepEqual(keyboardBox({ height: 180, offsetTop: 40 }, 390), { up: true, top: 40, height: 180, bottom: 170 });
  // Panned by the keyboard's whole height: nothing is covered at the layout viewport's bottom, the keyboard is still up.
  assert.deepEqual(keyboardBox({ height: 180, offsetTop: 210 }, 390), { up: true, top: 210, height: 180, bottom: 0 });
  assert.equal(keyboardBox({ height: 390, offsetTop: 0 }, 390).up, false);
  assert.equal(keyboardBox({ height: 390 - KEYBOARD_MIN_PX + 1, offsetTop: 0 }, 390).up, false);
  assert.equal(keyboardBox(null, 390).up, false);
  assert.equal(keyboardBox(undefined, 0).height, 0);
});
