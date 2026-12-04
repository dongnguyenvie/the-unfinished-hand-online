// Which parts of the modelled hero a look wears (the names of apps/web/tools/hero/hero.py), from the humanoid's `eExtra` and
// `eSpare` (vendor/gfx/archetypes/humanoid.js): null for a kit that is not a player's, which stays the old figure.

/** Hair by style: what shows ahead (or always), and what else shows bare-headed or under a hat, hood or helm. */
const HAIR: readonly { on: readonly string[]; bare: readonly string[]; under: readonly string[] }[] = [
  // Classic, crop, long, topknot, braids, curls, shaved, bob (content/looks.json).
  { on: ['hairShortFront'], bare: ['hairCap', 'hairShortTop'], under: ['hairClose', 'hairShortUnder'] },
  { on: ['hairCrop'], bare: ['hairCropTop'], under: [] },
  { on: ['hairLongFront'], bare: ['hairCap', 'hairLongTop'], under: ['hairClose', 'hairLongUnder'] },
  { on: ['hairLongFront'], bare: ['hairCap', 'hairKnotTop'], under: ['hairClose', 'hairShortUnder'] },
  { on: ['hairLongFront', 'hairPlaits'], bare: ['hairCap', 'hairBraidTop'], under: ['hairClose', 'hairShortUnder'] },
  { on: ['hairCurlFront'], bare: ['hairCurlTop'], under: ['hairClose', 'hairCurlUnder'] },
  { on: ['hairShave'], bare: ['hairShaveTop'], under: [] },
  { on: ['hairBobFront', 'hairBobSide'], bare: ['hairCap'], under: [] },
];
/** Cloaks by cut: 1 short, 2 long, 3 ragged, 4 a house's. */
const CLOAK: readonly string[] = ['', 'cloakShort', 'cloak', 'cloakRag', 'cloak'];

export function heroParts(kit: number, spare: number): string[] | null {
  const warden = kit === 0;
  const ember = kit === 2;
  const strider = kit === 3;
  const glossator = kit === 5;
  const tamer = kit === 6;
  if (!warden && !ember && !strider && !glossator && !tamer) return null;
  const gear = spare & 7;
  // Worn items take the kit's weapons and what lies over a chest piece; a worn helm the kit's hat or hood.
  const geared = (spare & 64) !== 0;
  const helm = (spare & 128) !== 0;
  const hair = HAIR[Math.floor(spare / 16384) % 8]!;
  const cloak = CLOAK[Math.floor(spare / 131072)] ?? 'cloak';
  const shield = warden && !geared && (gear & 1) !== 0;
  const knives = strider && !geared;
  const out = ['head', 'boots', 'handR', shield || knives ? 'fistL' : 'handL', ...hair.on];
  out.push(...(helm || !warden ? hair.under : hair.bare));
  if (cloak) out.push(cloak, 'cloakTop');
  if (ember || glossator) out.push('eBody');
  else out.push('legs', 'wBody');
  if (warden) {
    out.push('wScarf');
    if (!cloak) out.push('wTail');
    if (!geared) out.push('wStrap', 'wPad', gear & 2 ? 'wGreat' : 'wSword');
    if (shield) out.push('wShield');
  } else if (ember) {
    if (!geared) out.push('eMantle');
    if (!helm) out.push('eHood');
    if (!geared && !(gear & 1)) out.push('eStaff');
  } else if (strider) {
    if (!helm) out.push('eHood');
    if (!geared) out.push('sMantle', 'sWraps', 'sKnife', 'sKnifeL');
  } else if (glossator) {
    out.push('gRuff', 'gSatchel');
    if (!helm) out.push('gCap');
    if (!geared) out.push('gStole', 'wStrap', 'gPot', 'gQuill');
  } else {
    out.push('tKerchief', 'tSatchel');
    if (!helm) out.push('tHat');
    if (!geared) out.push('tStrap', 'tLash');
  }
  return out;
}
