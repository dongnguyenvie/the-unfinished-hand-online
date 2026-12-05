// Touch mode on a phone and a tablet (issue 122, client.md §9.5), in Vietnamese, with real touch input, against the
// production web build (`web: 'build'`: the stylesheet order of the live site, which the dev server does not have):
// the HUD at landscape sizes from 290 px tall (no plate over a control or another plate, none off the screen, the
// share of the screen it covers), a phone opened upright with no tap and turned in the game both ways (no reload, view,
// sheet, chat, stick), a saved old rotated-mode key cleared, the upright HUD (390x844, 375x667,
// 430x932: nothing over a control, the banners over the controls, bottom sheets), a tamer's pet strip (844x390, 390x844,
// 375x667, alone and in a party of three, its orders by taps), the touch settings (compact HUD,
// hidden frame; kept on the device), the app manifest and cross-origin isolation, the install guide (iOS and Android
// steps, Chrome's Install button, the in-app browser note of Zalo, once per device, opened again from Settings and the menu) and the site's
// "Play on your phone" section, the menu's Social, House, PK and
// Ladders rows, the stick, the Attack button picking the nearest monster, a skill, a tap on a person and on the notice
// board from afar, the chat fold, the tracker's quest sheet, every panel and dialog as a sheet that fits 667x290, the
// banners in their top-centre slot clear of the controls, the respawn card. Then the PC side: the desktop panels, and
// the same picker with key 1 with no target and Tab / Shift+Tab, never a player. Last the player menu as a full sheet at
// 844x390 and 667x290 and the target frame's ✕ dropping the target. The camera view (client.md §9.7):
// each preset with and without the lock on the phone, kept after a reload, and the desktop's own default and key.
import { chatPreviewStep, chatSheetStep } from './mobile/chat.mjs';
import { PHONE } from './mobile/common.mjs';
import { runPc } from './mobile/pc.mjs';
import { petStep } from './mobile/pets.mjs';
import { runPhone } from './mobile/phone.mjs';
import { titleStep } from './mobile/title.mjs';
import { runVisitors } from './mobile/visitors.mjs';

export { chatPreviewStep, chatSheetStep, petStep, titleStep };

export default {
  title:
    'Touch mode: the phone HUD, sheets and banners, the stick, Attack, skills, taps on people and objects; key 1 and Tab on a PC.',
  // The production bundle under `vite preview`, as deployed: its CSS order is the live site's (E2E_WEB=dev overrides).
  web: 'build',
  // `--part visitors,phone`: the flow in four parts that stand alone (see `c.part`).
  parts: ['visitors', 'phone', 'pc', 'pets'],
  async run(c) {
    // `visitors` makes pages of its own; `phone` is Aria's; `pc` is Bo's, with Aria beside; `pets` has players of its own.
    c.part('visitors');
    await runVisitors(c);

    c.part('phone');
    let a;
    // Aria, the phone hero: made by the first step of `phone`, or here when only `pc` runs.
    const phoneHero = async () =>
      (a ??= await c.newPlayer({ name: 'Aria', locale: 'vi', screen: PHONE, query: '&touch=1' }));
    await runPhone(c, phoneHero);

    if (c.part('pc')) await phoneHero();
    await runPc(c, a);

    c.part('pets');
    // Last, with players of its own: its two minutes leave the timing of the steps above as before (the PC target
    // step timed out twice when it ran earlier, with Bo out among the monsters at night).
    await c.step(
      'The tamer pet strip on a phone (client.md §9.5 "Pet strip"): at 844x390, 390x844 and 375x667, alone and under the pill of a party of three, at most 80 px tall, the frame width, clear of the stick, the skills, the chat button and the party frame; the orders still work; at 1280x720 the mouse frame is as before',
      async ({ shot }) => petStep(c, shot),
    );
  },
};
