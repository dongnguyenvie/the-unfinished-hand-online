// The tree's static picture of what a skill does: a small drawing per behaviour (content `skills.json`), seen from
// above, the hero a dot at the left. Built when the node's card is, never per frame.
const PEN = '#623c1e';

const hero = (x = 9, y = 24): string => `<circle cx="${x}" cy="${y}" r="3.6" fill="${PEN}"/>`;
const foe = (x: number, y: number): string => `<path d="M${x - 3} ${y - 3}l6 6M${x + 3} ${y - 3}l-6 6"/>`;
const arrow = (d: string, tip: string): string => `<path d="${d}"/><path d="${tip}"/>`;

/** One per behaviour with a picture (and a `skills.shape.<behaviour>` line). */
const SHAPES: Record<string, (c: string) => string> = {
  melee: (c) => `<path d="M12 24L30 9a24 24 0 0 1 0 30z" fill="${c}" opacity="0.55"/>${hero()}${foe(36, 24)}`,
  projectile: (c) =>
    `<path d="M15 24h22" stroke="${c}" stroke-width="5"/>${arrow('M15 24h24', 'M34 19l6 5-6 5')}${hero()}${foe(52, 24)}`,
  nova: (c) =>
    `<circle cx="32" cy="24" r="19" fill="${c}" opacity="0.45"/><circle cx="32" cy="24" r="19"/>${hero(32)}${foe(21, 15)}${foe(44, 31)}`,
  blast: (c) =>
    `<path d="M13 21C22 6 34 8 42 17" stroke-dasharray="3 3"/><path d="M44 8l3 10 11-4-6 10 9 6-12 2 1 11-8-9-9 6 3-11-9-5 12-2z" fill="${c}"/>${hero()}`,
  zone: (c) =>
    `<ellipse cx="40" cy="26" rx="20" ry="14" fill="${c}" opacity="0.45"/><ellipse cx="40" cy="26" rx="20" ry="14" stroke-dasharray="4 3"/>${foe(33, 24)}${foe(47, 30)}${hero()}`,
  dash: (c) =>
    `<path d="M14 19h26M10 24h34M14 29h26" stroke="${c}" stroke-width="2.6"/>${arrow('M44 24h12', 'M51 19l6 5-6 5')}${hero()}`,
  swap: (c) =>
    `<circle cx="45" cy="26" r="7" fill="${c}" opacity="0.55"/>${arrow('M13 17C22 5 36 7 43 16', 'M36 15l7 3 1-8')}${arrow('M42 36C33 45 21 43 13 33', 'M20 34l-8-2-1 8')}${hero()}${foe(45, 26)}`,
  leap: (c) =>
    `<ellipse cx="47" cy="33" rx="13" ry="6" fill="${c}" opacity="0.55"/>${arrow('M11 32C18 4 40 4 47 30', 'M40 25l7 6 3-9')}${hero(9, 34)}`,
  buff: (c) =>
    `<circle cx="32" cy="29" r="12" fill="${c}" opacity="0.45"/>${hero(32, 29)}${arrow('M17 30V12', 'M12 17l5-6 5 6')}${arrow('M47 30V12', 'M42 17l5-6 5 6')}`,
  heal: (c) => `<path d="M28 9h8v11h11v8H36v11h-8V28H17v-8h11z" fill="${c}"/>${hero(9, 38)}`,
  barrier: (c) =>
    `<path d="M32 5a19 19 0 0 1 0 38 19 19 0 0 1 0-38z" stroke="${c}" stroke-width="5"/><circle cx="32" cy="24" r="19"/>${hero(32)}${foe(59, 24)}`,
  brace: (c) =>
    `<path d="M22 8c8 9 8 23 0 32" stroke="${c}" stroke-width="5"/><path d="M22 8c8 9 8 23 0 32"/>${hero()}${arrow('M56 14L36 20', 'M42 14l-6 6 8 3')}${arrow('M36 31h16', 'M47 26l6 5-6 5')}`,
  chain: (c) =>
    `<path d="M10 24l14-11 12 20 12-22 9 13" stroke="${c}" stroke-width="4"/>${hero()}${foe(24, 13)}${foe(36, 33)}${foe(48, 11)}${foe(57, 24)}`,
  inscribe: (c) =>
    `<ellipse cx="42" cy="28" rx="16" ry="11" fill="${c}" opacity="0.45"/><ellipse cx="42" cy="28" rx="16" ry="11" stroke-dasharray="4 3"/><path d="M35 25h14M42 21v15M37 36c6-2 9-6 11-11"/>${hero()}${arrow('M13 20C20 8 33 9 39 18', 'M32 17l7 2 1-7')}`,
  trap: (c) =>
    `<circle cx="40" cy="26" r="13" stroke-dasharray="3 3"/><path d="M31 31l4-12 5 9 5-9 4 12z" fill="${c}"/>${hero()}${foe(59, 11)}`,
  mark: (c) =>
    `<circle cx="44" cy="24" r="14" stroke="${c}" stroke-width="3"/><path d="M44 5v10M44 33v10M25 24h10M53 24h8"/>${foe(44, 24)}${hero()}`,
  beam: (c) =>
    `<path d="M13 19h47v10H13z" fill="${c}" opacity="0.55"/><path d="M13 19h47M13 29h47"/>${foe(30, 24)}${foe(48, 24)}${hero()}`,
  summon: (c) =>
    `<path d="M34 35c-2-9 3-15 10-15s11 6 9 15z" fill="${c}"/><circle cx="40" cy="27" r="1.4" fill="${PEN}"/><circle cx="47" cy="27" r="1.4" fill="${PEN}"/><ellipse cx="43" cy="37" rx="15" ry="4" stroke-dasharray="3 3"/>${hero()}`,
  command: (c) =>
    `<path d="M24 32c-1-6 2-10 6-10s7 4 6 10z" fill="${c}"/>${arrow('M38 24h12', 'M45 19l6 5-6 5')}${foe(58, 24)}${hero()}`,
  place: (c) =>
    `<path d="M46 12L12 26" stroke="${c}" stroke-width="2.4"/><circle cx="46" cy="12" r="6" fill="${c}" opacity="0.55"/>${hero(9, 26)}${foe(46, 12)}`,
  rally: (c) =>
    `<path d="M20 38c-1-5 2-9 5-9s6 4 5 9zM42 38c-1-5 2-9 5-9s6 4 5 9z" fill="${c}"/>${arrow('M36 22V7', 'M31 12l5-6 5 6')}${hero(36, 33)}`,
  tether: (c) => `<path d="M14 24C22 12 40 36 52 24" stroke="${c}" stroke-width="3"/>${hero()}${foe(52, 24)}`,
};

/** The picture of `behavior` in the pencil `color`; empty for a behaviour with none. */
export function skillPreview(behavior: string, color: string): string {
  const shape = SHAPES[behavior];
  return shape
    ? `<svg viewBox="0 0 64 48" fill="none" stroke="${PEN}" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${shape(color)}</svg>`
    : '';
}
