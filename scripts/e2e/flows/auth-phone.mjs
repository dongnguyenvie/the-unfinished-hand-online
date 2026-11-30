// The sign-in card and the hero screens on a phone (touch, the production stylesheet order): a short landscape
// phone (844x390, 667x375), the phone held upright (390x844) and a desktop window (1280x720) to show it unchanged.
// At each size: Sign in, Create account (username and email), "Sign in with a code instead", the code step after an
// email sign-up, Forgot password, then a username account made through the card, its realm card, the create card and
// the hero list. Each card is measured: does it fit the window or scroll (and by how much), the inputs' height and
// print size (16px or more: iOS does not zoom on focus), the smallest tap target (40px or more on a touch screen).
import { sleep } from '../lib/stack.mjs';

const PASSWORD = 'pencil-and-ink-42';
const SIZES = [
  { label: '844x390', width: 844, height: 390, dpr: 2, touch: true },
  { label: '667x375', width: 667, height: 375, dpr: 2, touch: true },
  // Held upright the rotate hint covers the title (touch-ui.tsx): the card is not shown, which this size checks.
  { label: '390x844', width: 390, height: 844, dpr: 2, touch: true, upright: true },
  { label: 'desktop', width: 1280, height: 720 },
];

/** The visible title card's layout: in the window, its scroll, the inputs, the smallest tap target. */
function measure(p, selector) {
  return p.page.evaluate((selector) => {
    const d = globalThis.document;
    const card = [...d.querySelectorAll(selector)].find((el) => el.getClientRects().length);
    if (!card) return null;
    const r = card.getBoundingClientRect();
    const W = globalThis.innerWidth;
    const H = globalThis.innerHeight;
    const visible = (el) => {
      const b = el.getBoundingClientRect();
      return b.width > 0 && b.height > 0 && globalThis.getComputedStyle(el).visibility !== 'hidden';
    };
    const inputs = [...card.querySelectorAll('input')].filter(visible).map((el) => ({
      h: Math.round(el.getBoundingClientRect().height),
      font: parseFloat(globalThis.getComputedStyle(el).fontSize),
    }));
    const taps = [...card.querySelectorAll('button, input, select')].filter(visible).map((el) => {
      const b = el.getBoundingClientRect();
      return { h: Math.round(b.height), what: (el.textContent || el.getAttribute('aria-label') || el.tagName).trim() };
    });
    taps.sort((a, b) => a.h - b.h);
    return {
      inside: r.left >= -0.5 && r.top >= -0.5 && r.right <= W + 0.5 && r.bottom <= H + 0.5,
      card: { w: Math.round(r.width), h: Math.round(r.height) },
      scroll: card.scrollHeight - card.clientHeight,
      pageScroll: d.documentElement.scrollHeight - H,
      wide: d.documentElement.scrollWidth > W,
      inputs,
      smallest: taps[0] ?? null,
    };
  }, selector);
}

const line = (m) =>
  `card ${m.card.w}x${m.card.h}, ${m.scroll > 0 ? `scrolls ${m.scroll}px` : 'fits'}` +
  (m.inputs.length ? `, inputs ${m.inputs.map((i) => `${i.h}px/${i.font}px`).join(' ')}` : '') +
  (m.smallest ? `, smallest tap ${m.smallest.h}px ("${m.smallest.what.slice(0, 24)}")` : '');

/** What is wrong with a card's layout at this size: [] when it fits the rules. Collected, so every screen is pictured. */
function problems(size, m, { fit = true } = {}) {
  if (!m) return ['the card is not drawn'];
  const out = [];
  if (!m.inside) out.push(`the card leaves the window (${m.card.w}x${m.card.h})`);
  if (m.wide) out.push('the page scrolls sideways');
  if (m.inputs.some((i) => i.font < 16)) out.push(`an input prints under 16px (${JSON.stringify(m.inputs)})`);
  if (size.touch && m.smallest && m.smallest.h < 40)
    out.push(`a tap target is ${m.smallest.h}px ("${m.smallest.what}")`);
  if (fit && size.touch && m.scroll > 0) out.push(`the card scrolls ${m.scroll}px`);
  return out;
}

const fill = (p, form, label, value) => p.page.getByTestId(form).getByLabel(label, { exact: true }).fill(value);

export default {
  title: 'The sign-in card, the realm, create and hero cards at phone sizes: fit, input size, tap targets.',
  web: 'build',
  async run(c) {
    const results = [];
    const issues = [];
    /** Records a card's measure under its size and screen; `fit`: it should fit the window without scrolling. */
    const record = (size, screen, m, opts) => {
      results.push([size.label, screen, m ? line(m) : 'not drawn']);
      for (const x of problems(size, m, opts)) issues.push(`${size.label} ${screen}: ${x}`);
    };
    for (const size of SIZES) {
      const tag = size.label;
      let p;
      // A finger on a touch screen: a mouse click would turn touch mode off (touch-mode.ts).
      const press = (loc) => (size.touch ? loc.tap() : loc.click());
      const byId = (id) => press(p.page.getByTestId(id));
      const submit = (form) => press(p.page.getByTestId(form).locator('button[type=submit]'));
      const auth = async (shot, name, screen, fits = true) => {
        await sleep(300);
        const m = await measure(p, '.title-card.mmo-auth');
        record(size, screen, m, { fit: fits });
        await shot(p, `${tag}-${name}`);
        return line(m);
      };

      await c.step(`${tag}: Sign in`, async ({ shot }) => {
        p = await c.newVisitor({ name: `v${tag}`, screen: size });
        await p.page.getByTestId('auth-card').waitFor({ timeout: 60_000 });
        await p.page.getByTestId('auth-signin').waitFor();
        if (size.upright) {
          await p.page.getByTestId('rotate-hint').waitFor({ timeout: 15_000 });
          await sleep(300);
          const covered = await p.page.evaluate(() => {
            const d = globalThis.document;
            const top = d.elementFromPoint(globalThis.innerWidth / 2, globalThis.innerHeight / 2);
            return !!top && !!d.querySelector('[data-testid=rotate-hint]')?.contains(top);
          });
          c.assert(covered, 'the rotate hint covers the sign-in card');
          results.push([tag, 'sign in', 'covered by the rotate hint (turn the phone sideways)']);
          await shot(p, `${tag}-rotate-hint`);
          return 'the rotate hint covers the card: sign-in is played sideways';
        }
        return auth(shot, 'signin', 'sign in');
      });
      if (size.upright) {
        await p.close();
        c.players.splice(c.players.indexOf(p), 1);
        continue;
      }

      await c.step(`${tag}: Create account, username and email`, async ({ shot }) => {
        await byId('auth-tab-create');
        await byId('auth-kind-username');
        const a = await auth(shot, 'create-username', 'create (username)');
        await byId('auth-kind-email');
        const b = await auth(shot, 'create-email', 'create (email)');
        return `username: ${a}; email: ${b}`;
      });

      await c.step(`${tag}: Sign in with a code instead, Forgot password`, async ({ shot }) => {
        await byId('auth-tab-signin');
        await byId('auth-use-code');
        await p.page.getByTestId('auth-code').waitFor();
        const a = await auth(shot, 'code', 'code');
        await byId('auth-back');
        await press(p.page.getByRole('button', { name: 'Forgot password?' }));
        await p.page.getByTestId('auth-forgot').waitFor();
        const b = await auth(shot, 'forgot', 'forgot');
        await byId('auth-back');
        return `code: ${a}; forgot: ${b}`;
      });

      await c.step(`${tag}: the code step after an email sign-up`, async ({ shot }) => {
        const email = `e2e-${c.suffix}-${tag.replace('x', '-')}@example.test`;
        await byId('auth-tab-create');
        await byId('auth-kind-email');
        await fill(p, 'auth-create', 'Email', email);
        await fill(p, 'auth-create', 'Password', PASSWORD);
        await fill(p, 'auth-create', 'Repeat password', PASSWORD);
        await submit('auth-create');
        await p.page.getByTestId('auth-verify').waitFor({ timeout: 15_000 });
        const { code } = await c.debug.otp(email);
        await fill(p, 'auth-verify', 'Verification code', code);
        return auth(shot, 'verify', 'verify');
      });

      await c.step(`${tag}: signed in, the realm card, the create card and the hero list`, async ({ shot }) => {
        await submit('auth-verify');
        await p.page.locator('.mmo-realm-card').first().waitFor({ timeout: 30_000 });
        await sleep(300);
        const realm = await measure(p, '.title-card.heroes');
        record(size, 'realm', realm);
        await shot(p, `${tag}-realm`);
        await press(p.page.locator('.mmo-realm-card').first());
        await p.page.locator('.title-card.create').waitFor({ timeout: 15_000 });
        await p.page.locator('.name-field input').fill(`Ash${c.suffix}${'abcd'[SIZES.indexOf(size)]}`.slice(0, 16));
        await sleep(1500);
        // The create card has six classes and five look rows: it scrolls on a short screen.
        const create = await measure(p, '.title-card.create');
        record(size, 'create', create, { fit: false });
        await shot(p, `${tag}-create`);
        // Creating a hero enters the game: a reload brings the title back, signed in, and the realm opens its list.
        await press(p.page.locator('.title-card.create button[type=submit]'));
        await p.page.waitForFunction(() => !globalThis.document.querySelector('.title-card.create'), null, {
          timeout: 30_000,
        });
        await p.page.reload({ waitUntil: 'domcontentloaded' });
        await p.page.locator('.mmo-realm-card').first().waitFor({ timeout: 60_000 });
        await press(p.page.locator('.mmo-realm-card').first());
        await p.page.locator('.hero-list .hero').first().waitFor({ timeout: 15_000 });
        await sleep(800);
        const heroes = await measure(p, '.title-card.heroes');
        record(size, 'heroes', heroes);
        await shot(p, `${tag}-heroes`);
        return `realm: ${line(realm)}; create: ${line(create)}; heroes: ${line(heroes)}`;
      });
      await p.close();
      c.players.splice(c.players.indexOf(p), 1);
    }
    c.report.note(
      `Sizes:\n\n| size | screen | layout |\n| --- | --- | --- |\n${results.map((r) => `| ${r.join(' | ')} |`).join('\n')}`,
    );
    await c.step('Every card: inside the window, no sideways scroll, 16px inputs, 40px taps, no scroll', async () => {
      c.assert(!issues.length, issues.join('; '));
      return `${results.length} cards measured`;
    });
  },
};
