// What the zone entry needs from a ticket: the server tick rate per zone mode and the ticket bytes.

/**
 * Server tick rate per zone mode id name (`rb_game_app::modes`). Every zone room, the arena queues (`arena1`..`arena3`,
 * mmo.md §15.8) included, runs at 20 Hz.
 */
export const ZONE_MODE_HZ: Record<string, 20> = {
  zone: 20,
  dungeon: 20,
  raid: 20,
  rift: 20,
  arena1: 20,
  arena2: 20,
  arena3: 20,
};

/** Base64url (no padding) → bytes. */
export function ticketBytes(b64url: string): Uint8Array {
  const b64 = b64url.replace(/-/g, '+').replace(/_/g, '/');
  const bin = atob(b64 + '='.repeat((4 - (b64.length % 4)) % 4));
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}
