// Shared locations in chat (issue 305, client.md §9.5): a line whose text starts with the token the node writes,
// `\u0002loc:<zx>:<zz>:<x>:<z>:<instance>\u0003` (rb_game_host `share.rs`), then the player's words. The token is
// data: each reader words it in their own language (the zone's name from the content text, the point, or "in a
// dungeon" for an instance, whose point is its door in the overworld). Parsed once per line as it arrives, never
// per frame.
// No imports: the words are put together in `social-ui.tsx` (`shareLabel`), and `test/chat-share.test.ts` runs this.

export interface SharedLoc {
  zx: number;
  zz: number;
  /** World position in whole metres, clamped by the node into zone (zx, zz). */
  x: number;
  z: number;
  /** Shared from a dungeon, rift or lair: (x, z) is where its door is (as the sender's client last knew it). */
  instance: boolean;
  /** The overworld zone key, `ow:<zx>:<zz>`. */
  key: string;
}

// The token's ends are control characters on purpose: no player can type them.
// eslint-disable-next-line no-control-regex
const TOKEN = /^\u0002loc:(-?\d+):(-?\d+):(-?\d+):(-?\d+):([01])\u0003/;

/** The location a line carries and the player's words after it; `loc` null for a plain line. */
export function splitShare(text: string): { loc: SharedLoc | null; words: string } {
  const m = TOKEN.exec(text);
  if (!m) return { loc: null, words: text };
  const zx = Number(m[1]);
  const zz = Number(m[2]);
  return {
    loc: { zx, zz, x: Number(m[3]), z: Number(m[4]), instance: m[5] === '1', key: `ow:${zx}:${zz}` },
    words: text.slice(m[0].length).trim(),
  };
}

/** One share per this many ms (the node's `SHARE_EVERY_MS`). */
export const SHARE_EVERY_MS = 10_000;

/** The `/pos` and `/loc` commands: the rest of the line goes with the location. */
const COMMAND = /^\/(?:pos|loc)(?:\s+|$)/i;

/** The words after a `/pos` or `/loc` command, or null when the line is not one. */
export function shareCommand(text: string): string | null {
  const m = COMMAND.exec(text);
  return m ? text.slice(m[0].length).trim() : null;
}

/** True where a location can be shared (the node shares nothing from the jail or the arena). */
export function canShareIn(zoneKey: string): boolean {
  return zoneKey !== '' && zoneKey !== 'jail' && !zoneKey.startsWith('ar:');
}

/** The overworld cell of a zone key (`ow:`, and the instances that name their town's cell), or null. */
export function cellOf(zoneKey: string): { zx: number; zz: number } | null {
  const m = /^(?:ow|dg|rd|rf|wr|lr|ev):(-?\d+):(-?\d+)/.exec(zoneKey);
  return m ? { zx: Number(m[1]), zz: Number(m[2]) } : null;
}
