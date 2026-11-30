// The pictures of the "add to Home Screen" guide (client.md §9.5): a generic phone drawn in pen on paper, the button
// to press ringed in red ink, and a round callout that shows that button large. Drawn here by hand, no screenshot or
// logo of any maker: the share square, the ⋮ and ••• menus and an open-in-browser box are generic glyphs. The game's
// guide (features/mmo/install-guide.tsx) and the site's "Play on your phone" section (site/render/phone.ts) show the
// same strings. No `id` inside (the same picture can be on a page twice), the pen is `currentColor`.

const INK = '#b3341f';
const BLUE = '#48608f';
const PAPER = '#fbf6ea';
const CALLOUT = { x: 148, y: 72, r: 44 };

/** A loose double ring in red ink around (x, y), as if circled by hand. */
function ring(x: number, y: number, rx: number, ry = rx * 0.85): string {
  return (
    `<ellipse cx="${x}" cy="${y}" rx="${rx}" ry="${ry}" transform="rotate(-8 ${x} ${y})" stroke="${INK}" stroke-width="2.2"/>` +
    `<ellipse cx="${x + 0.6}" cy="${y - 0.5}" rx="${rx + 1.6}" ry="${ry + 0.6}" transform="rotate(6 ${x} ${y})" stroke="${INK}" stroke-width="1" opacity=".55"/>`
  );
}

/** A dashed pencil line from the ring at (x, y) to the callout's rim. */
function lead(x: number, y: number, rx: number): string {
  const dx = x - CALLOUT.x;
  const dy = y - CALLOUT.y;
  const d = Math.hypot(dx, dy);
  const ex = CALLOUT.x + (dx / d) * CALLOUT.r;
  const ey = CALLOUT.y + (dy / d) * CALLOUT.r;
  const sx = x + (rx + 1) * (-dx / d);
  const sy = y + (rx + 1) * 0.85 * (-dy / d);
  return `<path d="M${sx.toFixed(1)} ${sy.toFixed(1)}L${ex.toFixed(1)} ${ey.toFixed(1)}" stroke="${INK}" stroke-width="1.3" stroke-dasharray="3 3"/>`;
}

/** The phone (its screen 19..81 × 16..134), the callout beside it and what goes in both. */
function picture(screen: string, callout: string, at: [number, number, number, number?]): string {
  const [x, y, rx, ry] = at;
  return (
    '<svg viewBox="0 0 200 150" aria-hidden="true" focusable="false">' +
    '<g fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">' +
    `<path d="M26 5h48c8 0 12 4 12 12v116c0 8-4 12-12 12H26c-8 0-12-4-12-12V17c0-8 4-12 12-12z" fill="${PAPER}" stroke-width="2.4"/>` +
    '<path d="M27 7.6h46c6.4 0 10.4 3.6 10.9 10M15.6 30v96" stroke-width="1" opacity=".35"/>' +
    '<path d="M89 26l-2 3M89 34l-2 3M89 42l-2 3M89 50l-2 3" stroke-width=".9" opacity=".35"/>' +
    '<path d="M43 10.5h14" stroke-width="2"/>' +
    '<rect x="19" y="16" width="62" height="118" rx="3" stroke-width="1.2"/>' +
    '<path d="M42 140h16" stroke-width="1.6" opacity=".6"/>' +
    screen +
    ring(x, y, rx, ry) +
    lead(x, y, rx) +
    `<circle cx="${CALLOUT.x}" cy="${CALLOUT.y}" r="${CALLOUT.r}" fill="#fffdf6" stroke-width="2"/>` +
    `<circle cx="${CALLOUT.x + 0.7}" cy="${CALLOUT.y - 0.6}" r="${CALLOUT.r + 1.3}" stroke-width=".9" opacity=".35"/>` +
    callout +
    '</g></svg>'
  );
}

/** A web page in the screen from `top` down: lines of text, a hill and a sun. */
function page(top: number): string {
  const y = (n: number) => top + n;
  return (
    '<g stroke-width="1.2" opacity=".5">' +
    `<path d="M25 ${y(0)}h34M25 ${y(6)}h48M25 ${y(12)}h28"/>` +
    `<path d="M25 ${y(34)}q8-9 16 0t16 0t16 0"/><circle cx="66" cy="${y(24)}" r="4"/>` +
    `<path d="M25 ${y(46)}h44M25 ${y(52)}h38M25 ${y(58)}h46"/>` +
    '</g>'
  );
}

/** The game's icon (public/icons/icon.svg, simplified): paper, a brush ring and the pencil; `s` px wide at (x, y). */
function gameIcon(x: number, y: number, s: number): string {
  const k = s / 100;
  return (
    `<g transform="translate(${x} ${y}) scale(${k})">` +
    `<rect x="3" y="3" width="94" height="94" rx="20" fill="#f1ebdc" stroke="#623c1e" stroke-width="${2.2 / Math.max(k, 0.3)}"/>` +
    '<g transform="translate(10 10) scale(0.8)">' +
    '<path d="M71 26C61 17 43 15 31 24C17 34 15 55 25 68C35 81 56 85 70 76C79 70 84 60 83 50" stroke="#623c1e" stroke-width="7"/>' +
    '<path d="M32 60L60 32M38 66L66 38M44 70L68 46" stroke="#d64634" stroke-width="4" opacity=".8"/>' +
    '<g transform="rotate(-42 76 40)">' +
    '<rect x="70" y="4" width="12" height="34" rx="1.5" fill="#f4be3e" stroke="#623c1e" stroke-width="3.4"/>' +
    '<rect x="70" y="0" width="12" height="7" rx="2" fill="#d8584a" stroke="#623c1e" stroke-width="3.4"/>' +
    '<path d="M70 38L76 50L82 38Z" fill="#f1ebdc" stroke="#623c1e" stroke-width="3.4"/>' +
    '</g></g></g>'
  );
}

/** Rows of a menu or sheet in the callout: dim ones above and below, the one to choose in the middle. */
function menuRow(glyph: string): string {
  return (
    '<g stroke-width="1.6" opacity=".4"><rect x="120" y="38" width="56" height="13" rx="3"/><path d="M126 44.5h26"/>' +
    '<rect x="120" y="93" width="56" height="13" rx="3"/><path d="M126 99.5h30"/></g>' +
    `<rect x="108" y="59" width="80" height="26" rx="6" fill="${PAPER}" stroke-width="2.2"/>` +
    '<path d="M116 69h38M116 76.5h26" stroke-width="2.6"/>' +
    glyph
  );
}

/** The share square with its arrow up, centred on (x, y), `s` times 14 units wide, its line `w` wide. */
const SHARE_GLYPH = (x: number, y: number, s: number, w: number): string =>
  `<g transform="translate(${x} ${y}) scale(${s})" stroke="${BLUE}" stroke-width="${(w / s).toFixed(2)}">` +
  '<path d="M-3 -2h-4v12h14v-12h-4M0 4v-13M-4 -5l4-4 4 4"/></g>';

/** The ⋮ (vertical) or ••• (horizontal) menu button, dots `gap` apart around (x, y). */
const dots = (x: number, y: number, gap: number, r: number, vertical: boolean): string =>
  [-1, 0, 1]
    .map(
      (i) =>
        `<circle cx="${vertical ? x : x + i * gap}" cy="${vertical ? y + i * gap : y}" r="${r}" fill="currentColor" stroke="none"/>`,
    )
    .join('');

/** Box with an arrow out of it, "open in the browser", its box's top left at (x, y). */
const openOut = (x: number, y: number): string =>
  `<g stroke="${BLUE}" stroke-width="2.4" transform="translate(${x} ${y})">` +
  '<path d="M10 0H2a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8M8 8L20-4M13-4h7v7"/></g>';

/** iOS step 1: Safari's bar with the share square ringed. */
const iosShare = picture(
  page(26) +
    '<path d="M19 104h62" stroke-width="1"/>' +
    '<rect x="24" y="108" width="52" height="9" rx="4.5" stroke-width="1.2"/><path d="M34 112.5h18" stroke-width="1" opacity=".5"/>' +
    '<path d="M28 122l-3 3 3 3M35 122l3 3-3 3" stroke-width="1.4"/>' +
    SHARE_GLYPH(50, 125, 0.55, 1.2) +
    '<path d="M60 122q2-1 4 0q2-1 4 0v6q-2-1-4 0q-2-1-4 0zM64 122v6" stroke-width="1.2"/>' +
    '<rect x="71" y="122" width="5" height="5" rx="1" stroke-width="1.2"/><path d="M73 120h5v5" stroke-width="1.2"/>',
  SHARE_GLYPH(148, 76, 2.6, 2.8),
  [50, 124, 7.5],
);

/** iOS step 2: the share sheet, the "Add to Home Screen" row (a plus in a square) ringed. */
const iosAdd = picture(
  page(26).replace('opacity=".5"', 'opacity=".25"') +
    `<path d="M19 60q0-6 6-6h50q6 0 6 6v74H19z" fill="${PAPER}" stroke-width="1.3"/>` +
    '<path d="M44 58h12" stroke-width="1.6" opacity=".6"/>' +
    '<g stroke-width="1.1" opacity=".6"><circle cx="29" cy="70" r="4"/><circle cx="42" cy="70" r="4"/><circle cx="55" cy="70" r="4"/><circle cx="68" cy="70" r="4"/></g>' +
    '<g stroke-width="1.1" opacity=".55"><rect x="23" y="80" width="54" height="9" rx="2"/><rect x="23" y="91" width="54" height="9" rx="2"/>' +
    '<rect x="23" y="113" width="54" height="9" rx="2"/></g>' +
    '<rect x="23" y="102" width="54" height="9" rx="2" stroke-width="1.4"/><path d="M27 106.5h24" stroke-width="1.2"/>' +
    `<rect x="67" y="103.5" width="6" height="6" rx="1.4" stroke="${BLUE}" stroke-width="1.1"/><path d="M70 105v3M68.5 106.5h3" stroke="${BLUE}" stroke-width="1"/>`,
  menuRow(
    `<rect x="161" y="63" width="19" height="19" rx="4.5" stroke="${BLUE}" stroke-width="2.4"/>` +
      `<path d="M170.5 67.5v10M165.5 72.5h10" stroke="${BLUE}" stroke-width="2.4"/>`,
  ),
  [50, 106.5, 30, 8],
);

/** iOS step 3: the Add page, its Add button in the top corner ringed. */
const iosConfirm = picture(
  '<path d="M24 26h11" stroke-width="1.4" opacity=".6"/><path d="M42 26h16" stroke-width="1.8"/>' +
    `<rect x="63" y="21" width="14" height="10" rx="3" stroke="${BLUE}" stroke-width="1.4"/><path d="M66.5 26h7" stroke="${BLUE}" stroke-width="1.6"/>` +
    '<path d="M19 35h62" stroke-width="1"/>' +
    gameIcon(24, 40, 16) +
    '<path d="M45 45h28M45 52h20" stroke-width="1.3" opacity=".7"/>' +
    '<path d="M19 62h62" stroke-width="1" opacity=".5"/>' +
    '<g stroke-width="1" opacity=".35"><rect x="22" y="96" width="56" height="34" rx="2"/>' +
    '<path d="M26 104h48M26 112h48M26 120h48"/></g>',
  `<path d="M112 50h22" stroke-width="2.4" opacity=".5"/>` +
    `<rect x="142" y="38" width="38" height="24" rx="7" stroke="${BLUE}" stroke-width="2.6"/>` +
    `<path d="M151 50h20" stroke="${BLUE}" stroke-width="3.2"/>` +
    '<path d="M106 70h84" stroke-width="1.4" opacity=".5"/>' +
    gameIcon(116, 78, 24) +
    '<path d="M148 86h28M148 95h18" stroke-width="2.2" opacity=".6"/>' +
    ring(161, 50, 22, 15),
  [70, 26, 9.5, 8],
);

/** The last step: the home screen, the game's new icon ringed. */
const open = picture(
  '<g stroke-width="1.1" opacity=".5">' +
    [24, 40, 56, 72]
      .flatMap((y) => [24, 38, 52, 66].map((x) => `<rect x="${x}" y="${y}" width="10" height="10" rx="2.6"/>`))
      .join('') +
    '<rect x="24" y="88" width="10" height="10" rx="2.6"/><rect x="38" y="88" width="10" height="10" rx="2.6"/>' +
    '<rect x="22" y="116" width="56" height="14" rx="5"/>' +
    '<rect x="26" y="118" width="10" height="10" rx="2.6"/><rect x="40" y="118" width="10" height="10" rx="2.6"/>' +
    '<rect x="54" y="118" width="10" height="10" rx="2.6"/><rect x="66" y="118" width="10" height="10" rx="2.6"/></g>' +
    gameIcon(51, 87, 12),
  gameIcon(124, 46, 48) +
    `<path d="M178 40l6-6M182 50l8-2M172 32l2-8" stroke="${INK}" stroke-width="2.2"/>` +
    '<path d="M126 102h44" stroke-width="2.4" opacity=".5"/>',
  [57, 93, 9],
);

/** Android step 1: Chrome's bar with the ⋮ menu ringed. */
const androidMenu = picture(
  '<rect x="23" y="20" width="44" height="10" rx="5" stroke-width="1.2"/><path d="M29 25h22" stroke-width="1" opacity=".5"/>' +
    dots(74, 25, 2.8, 1, true) +
    '<path d="M19 34h62" stroke-width="1"/>' +
    page(42),
  dots(148, 72, 17, 5.5, true),
  [74, 25, 6.5],
);

/** Android step 2: the menu, its "Add to Home screen" / "Install app" row ringed. */
const androidAdd = picture(
  '<rect x="23" y="20" width="44" height="10" rx="5" stroke-width="1.2"/>' +
    dots(74, 25, 2.8, 1, true) +
    '<path d="M19 34h62" stroke-width="1"/>' +
    page(42).replace('opacity=".5"', 'opacity=".25"') +
    `<rect x="38" y="23" width="40" height="76" rx="2" fill="${PAPER}" stroke-width="1.3"/>` +
    '<g stroke-width="1.1" opacity=".55"><path d="M43 32h26M43 42h22M43 52h28M43 82h24M43 92h20"/></g>' +
    `<rect x="42" y="66" width="5" height="8" rx="1" stroke="${BLUE}" stroke-width="1"/>` +
    '<path d="M50 70h22" stroke-width="1.4"/>',
  menuRow(
    `<rect x="164" y="61" width="14" height="22" rx="3" stroke="${BLUE}" stroke-width="2.4"/>` +
      `<path d="M171 66v10M167.5 72.5l3.5 3.5 3.5-3.5" stroke="${BLUE}" stroke-width="2.2"/>`,
  ),
  [58, 70, 22, 7],
);

/** Android step 3: Chrome's install dialog, its Install button ringed. */
const androidInstall = picture(
  page(26) +
    '<rect x="19" y="16" width="62" height="118" rx="3" fill="currentColor" stroke="none" opacity=".12"/>' +
    `<rect x="24" y="50" width="52" height="48" rx="4" fill="${PAPER}" stroke-width="1.4"/>` +
    gameIcon(29, 55, 13) +
    '<path d="M46 60h24M46 66h16" stroke-width="1.2" opacity=".7"/>' +
    '<path d="M32 89h10" stroke-width="1.2" opacity=".6"/>' +
    `<rect x="52" y="84" width="20" height="10" rx="5" fill="${BLUE}" stroke="${BLUE}" stroke-width="1"/>` +
    `<path d="M57 89h10" stroke="${PAPER}" stroke-width="1.4"/>`,
  gameIcon(112, 42, 26) +
    '<path d="M146 50h32M146 60h22" stroke-width="2.4" opacity=".7"/>' +
    '<path d="M118 88h18" stroke-width="2.4" opacity=".5"/>' +
    `<rect x="146" y="78" width="38" height="20" rx="10" fill="${BLUE}" stroke="${BLUE}" stroke-width="2"/>` +
    `<path d="M155 88h20" stroke="${PAPER}" stroke-width="3"/>` +
    ring(165, 88, 24, 15),
  [62, 89, 12, 8],
);

/** In another app's browser (Zalo, Facebook...): its ••• (iOS) or ⋮ (Android) menu, then "open in the browser". */
function inApp(vertical: boolean): string {
  return picture(
    '<path d="M24 22l6 6M30 22l-6 6" stroke-width="1.4"/><path d="M38 23h20M38 28h14" stroke-width="1.1" opacity=".6"/>' +
      dots(72, 25, vertical ? 2.8 : 3, 1, vertical) +
      '<path d="M19 34h62" stroke-width="1"/>' +
      page(42),
    dots(148, 46, vertical ? 6 : 8, 3, vertical) +
      ring(148, 46, 15, 10) +
      `<rect x="108" y="68" width="80" height="26" rx="6" fill="${PAPER}" stroke-width="2.2"/>` +
      '<path d="M116 78h34M116 85.5h24" stroke-width="2.6"/>' +
      openOut(160, 73),
    [72, 25, 6.5],
  );
}

/** Every picture of the guide by name. */
export const INSTALL_ART = {
  iosShare,
  iosAdd,
  iosConfirm,
  open,
  androidMenu,
  androidAdd,
  androidInstall,
  inAppIos: inApp(false),
  inAppAndroid: inApp(true),
} as const;

export type InstallArt = keyof typeof INSTALL_ART;

/**
 * The steps of each guide in order: a picture and the key of its line in the web UI's text (`install.*` in
 * shared/i18n/locales), which the game reads with `t()` and the site with `c.ui()`.
 */
export const INSTALL_STEPS = {
  ios: [
    { art: 'iosShare', text: 'install.ios.step1' },
    { art: 'iosAdd', text: 'install.ios.step2' },
    { art: 'iosConfirm', text: 'install.ios.step3' },
    { art: 'open', text: 'install.step.open' },
  ],
  android: [
    { art: 'androidMenu', text: 'install.android.step1' },
    { art: 'androidAdd', text: 'install.android.step2' },
    { art: 'androidInstall', text: 'install.android.step3' },
    { art: 'open', text: 'install.step.open' },
  ],
} as const satisfies Record<'ios' | 'android', readonly { art: InstallArt; text: string }[]>;
