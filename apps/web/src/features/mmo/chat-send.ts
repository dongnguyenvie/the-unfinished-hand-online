// What the chat field does with the Enter key (client.md §9.5, "Chat and the keyboard"). Pure, so a test needs no
// browser. Enter sends on the first press, on a phone's keyboard, on a desktop one and on the Send button. Why it did
// not before (decisions.md, 2026-12-02): the Send button was `disabled` while the draft signal was empty, and a
// disabled default button stops the browser's implicit submit, so Enter did nothing whenever the signal was a beat
// behind the field (iOS fills the field from a suggestion, an autocorrect or a Telex syllable at the Return itself,
// and Android's keyboard sends Enter as keyCode 229 while it composes). Now the field's own value is read at the
// press, nothing depends on the button being enabled, and one guard keeps a press that arrives by two paths (keydown,
// `beforeinput`, `submit`) from sending twice.

/** A second send inside this window is the same press arriving by another path (or a held key), never a new line. */
export const SEND_GUARD_MS = 250;
/** A composition event or an `input` this soon after a send, repeating the line just sent, is the keyboard committing
 *  what the field no longer holds: it is dropped, so the sent line does not come back in the field. */
export const ECHO_MS = 400;

/** The parts of a `KeyboardEvent` the decision reads. */
export interface EnterKey {
  key: string;
  keyCode: number;
  isComposing: boolean;
  repeat: boolean;
}

export interface EnterContext {
  /** A touch device's own keyboard: its Return key is a Send key (`enterkeyhint="send"`). */
  touch: boolean;
  /** Between `compositionstart` and `compositionend` of the field. */
  composing: boolean;
  /** The field's own value, read at the press (never the draft signal). */
  value: string;
  /** The pin button is armed: a line with only a location may go. */
  shareArmed: boolean;
  /** A send is still on its way (a whisper looks its target up first). */
  busy: boolean;
  /** Milliseconds since the last send was started. */
  sinceSendMs: number;
}

/**
 * `pass`: not ours (any other key, or a desktop IME's Enter that only confirms its composition: the browser and the
 * IME keep it). `swallow`: an Enter that must do nothing (held, or a repeat of the one just handled). `close`: the
 * field is empty, so the keyboard closes. `send`: send what the field holds.
 */
export type EnterAction = 'pass' | 'swallow' | 'close' | 'send';

export function enterAction(k: EnterKey, c: EnterContext): EnterAction {
  if (k.key !== 'Enter') return 'pass';
  // A desktop IME (Telex, Pinyin, Kana) confirms its composition with Enter. Safari reports that Enter with
  // `isComposing` false and keyCode 229, after `compositionend`. It must not send. A phone's keyboard is different:
  // its Return key is the Send key, the field's value already holds the syllable still marked, and Android keyboards
  // send keyCode 229 for any key while composing, so a touch device never waits for the composition.
  if (!c.touch && (k.isComposing || k.keyCode === 229 || c.composing)) return 'pass';
  if (k.repeat || c.busy || c.sinceSendMs < SEND_GUARD_MS) return 'swallow';
  if (c.value.trim() === '' && !c.shareArmed) return 'close';
  return 'send';
}

/** A press that does not come as a keydown (`beforeinput` `insertLineBreak`, the form's `submit`): send if the same
 *  rules say so, never close the keyboard (a Send button on an empty field does nothing). */
export function submitAction(c: Pick<EnterContext, 'value' | 'shareArmed' | 'busy' | 'sinceSendMs'>): 'send' | 'none' {
  if (c.busy || c.sinceSendMs < SEND_GUARD_MS) return 'none';
  if (c.value.trim() === '' && !c.shareArmed) return 'none';
  return 'send';
}

/** The keyboard handing the line just sent back (a late `compositionend` or `input` after the field was cleared). */
export function isSentEcho(value: string, sent: string, sinceSendMs: number): boolean {
  return sent !== '' && sinceSendMs < ECHO_MS && value.trim() === sent.trim();
}
