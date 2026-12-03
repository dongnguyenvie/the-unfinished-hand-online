// Sign-up and sign-in through the real pencil card (docs/specs/mmo.md §3.1), no seeded session: a username account
// (no email, the no-recovery warning), an email + password account confirmed by its code, a wrong password, the
// account panel adding an email and a password, "sign in with a code instead" and "forgot password". The codes come
// from `/debug/otp`. One code per address and minute (the resend cooldown): the kit lifts it where a flow asks an address twice.
// Last, the create card's hero preview for three classes on the desktop and the phone.
import { sleep } from '../lib/stack.mjs';

const PASSWORD = 'pencil-and-ink-42';
const NEW_PASSWORD = 'graphite-sketch-77';

const card = (p) => p.page.getByTestId('auth-card');
const realm = (p) => p.page.locator('.mmo-realm-card').first();

/** Fills a labelled field of the visible form. */
async function fill(p, form, label, value) {
  await p.page.getByTestId(form).getByLabel(label, { exact: true }).fill(value);
}

async function submit(p, form) {
  await p.page.getByTestId(form).locator('button[type=submit]').click();
}

async function signedIn(p) {
  await realm(p).waitFor({ timeout: 30_000 });
}

async function signOut(p) {
  await p.page.getByRole('button', { name: 'Sign out' }).first().click();
  await card(p).waitFor({ timeout: 15_000 });
}

async function signInWithPassword(p, identifier, password) {
  await p.page.getByTestId('auth-tab-signin').click();
  await fill(p, 'auth-signin', 'Username or email', identifier);
  await fill(p, 'auth-signin', 'Password', password);
  await submit(p, 'auth-signin');
}

async function openAccount(p) {
  await p.page.getByRole('button', { name: 'Settings' }).first().click();
  await p.page.getByTestId('open-account').click();
  await p.page.getByTestId('account-username').waitFor({ timeout: 15_000 });
}

const closeAccount = (p) => p.page.getByTestId('account-panel').getByRole('button', { name: 'Close' }).click();

/** Classes the hero preview is pictured with: a sword and shield, a staff, and a Tamer with its companion. */
const PREVIEW_CLASSES = [
  ['Warden', 'Ash'],
  ['Emberwright', 'Cinder'],
  ['Tamer', 'Wren'],
];

/**
 * The create card's hero preview: the realm's create card opens with the hero beside it (above it on a phone), each
 * class redraws it with the typed name on its plate, and a drag turns it.
 */
async function previewShots(c, p, shot) {
  await realm(p).click();
  const stage = p.page.locator('.hero-stage');
  await stage.waitFor({ timeout: 15_000 });
  const plate = stage.locator('.np');
  const names = [];
  for (const [cls, name] of PREVIEW_CLASSES) {
    await p.page.locator('.class-card').filter({ hasText: cls }).click();
    await p.page.locator('.name-field input').fill(name);
    await plate.filter({ hasText: name }).waitFor({ state: 'visible', timeout: 15_000 });
    // The camera settles on the hero in about a second.
    await sleep(1500);
    const [s, card, np] = await Promise.all([
      stage.boundingBox(),
      p.page.locator('.title-card.create').boundingBox(),
      plate.boundingBox(),
    ]);
    c.assert(s && card && np, 'the stage, the card and the plate are laid out');
    const beside = s.x >= card.x + card.width - 1 || s.y + s.height <= card.y + 1;
    c.assert(beside, `the stage is beside or above the card: stage ${JSON.stringify(s)}, card ${JSON.stringify(card)}`);
    const inside = np.x >= s.x - 40 && np.x + np.width <= s.x + s.width + 40 && np.y >= s.y - 20;
    c.assert(inside, `the name plate is over the stage: ${JSON.stringify(np)} in ${JSON.stringify(s)}`);
    await shot(p, `preview-${cls.toLowerCase()}`);
    names.push(cls);
  }
  const box = await stage.boundingBox();
  const cx = box.x + box.width / 2;
  const cy = box.y + box.height / 2;
  await p.page.mouse.move(cx, cy);
  await p.page.mouse.down();
  await p.page.mouse.move(cx + 140, cy, { steps: 8 });
  await p.page.mouse.up();
  await sleep(600);
  await shot(p, 'preview-dragged');
  return `${names.join(', ')} with their names on the plate, then turned by a drag`;
}

async function code(c, email) {
  const { code } = await c.debug.otp(email);
  return code;
}

export default {
  title:
    'Sign up and sign in both ways through the pencil card: username + password, email + password, codes; the hero preview.',
  async run(c) {
    const name = `e2e_${c.suffix}`;
    const emailA = `e2e-${c.suffix}-a@example.test`;
    const emailB = `e2e-${c.suffix}-b@example.test`;
    const emailC = `e2e-${c.suffix}-c@example.test`;
    let a;
    let b;

    await c.step('A phone opens the title signed out: the card has Sign in and Create account', async ({ shot }) => {
      a = await c.newVisitor({ name: 'phone', screen: { width: 390, height: 844, dpr: 2, touch: true } });
      await card(a).waitFor({ timeout: 60_000 });
      await a.page.getByTestId('auth-signin').waitFor();
      const overflow = await a.page.evaluate(
        () => globalThis.document.documentElement.scrollWidth > globalThis.innerWidth,
      );
      c.assert(!overflow, 'the card fits the phone width');
      await shot(a, 'signin');
      return 'identifier + password, "Forgot password?" and "Sign in with a code instead"';
    });

    await c.step('Create account with a username: field errors, reserved name, then signed in', async ({ shot }) => {
      await a.page.getByTestId('auth-tab-create').click();
      await a.page.getByTestId('auth-kind-username').click();
      await a.page.getByTestId('auth-no-recovery').waitFor();
      // Two wrong fields at once: short username + short password + mismatched repeat.
      await fill(a, 'auth-create', 'Username', 'ab');
      await fill(a, 'auth-create', 'Password', 'short');
      await fill(a, 'auth-create', 'Repeat password', 'other');
      await submit(a, 'auth-create');
      const shape = await a.page.getByTestId('auth-error-username').textContent();
      const pwErr = await a.page.getByTestId('auth-error-password').textContent();
      const repeatErr = await a.page.getByTestId('auth-error-repeat').textContent();
      c.assert(/3 to 20/.test(shape ?? ''), `short username refused inline: ${shape}`);
      c.assert(/8/.test(pwErr ?? ''), `short password refused inline: ${pwErr}`);
      c.assert(/match/.test(repeatErr ?? ''), `mismatch refused inline: ${repeatErr}`);
      const focusedName = await a.page.evaluate(() => globalThis.document.activeElement?.getAttribute('name'));
      c.assert(focusedName === 'username', `first wrong field focused: ${focusedName}`);
      // Fixing username and password, leaving a mismatched repeat focused, then tapping Submit ONCE (touch):
      // the blur error replaces the rule line in-place so the button does not jump and the submit runs.
      await fill(a, 'auth-create', 'Username', name);
      await fill(a, 'auth-create', 'Password', PASSWORD);
      await fill(a, 'auth-create', 'Repeat password', 'other');
      await a.page.getByTestId('auth-create').locator('button[type=submit]').tap();
      await a.page.getByTestId('auth-error-repeat').waitFor();
      const focusedRepeatTouch = await a.page.evaluate(() => globalThis.document.activeElement?.getAttribute('name'));
      c.assert(focusedRepeatTouch === 'repeat-password', `touch submit ran on first tap: ${focusedRepeatTouch}`);
      await fill(a, 'auth-create', 'Repeat password', PASSWORD);
      c.assert((await a.page.getByTestId('auth-error-repeat').count()) === 0, 'repeat error clears on input');
      // Reserved username from server maps to the username field.
      await fill(a, 'auth-create', 'Username', 'Admin');
      await submit(a, 'auth-create');
      await a.page.getByTestId('auth-error-username').filter({ hasText: 'reserved' }).waitFor({ timeout: 10_000 });
      await fill(a, 'auth-create', 'Username', name);
      await shot(a, 'create-username');
      await submit(a, 'auth-create');
      await signedIn(a);
      await shot(a, 'realm');
      return `${name}: two wrong fields at once, repeat mismatch, "Admin" reserved, then realm card`;
    });

    await c.step('The account panel shows the username, no email and the password', async ({ shot }) => {
      await openAccount(a);
      const user = await a.page.getByTestId('account-username').textContent();
      const mail = await a.page.getByTestId('account-email').textContent();
      const pw = await a.page.getByTestId('account-password').textContent();
      c.assert(user === name, `username ${user}`);
      c.assert(mail === 'Not added', `email ${mail}`);
      c.assert(pw === 'Set', `password ${pw}`);
      await shot(a, 'account');
      await closeAccount(a);
      return `${user} · ${mail} · password ${pw}`;
    });

    await c.step('Sign out; a wrong password is refused; the username signs back in', async ({ shot }) => {
      await signOut(a);
      await signInWithPassword(a, name.toUpperCase(), 'not-the-password');
      const err = await a.page.getByTestId('auth-error').filter({ hasText: 'Wrong' }).textContent({ timeout: 15_000 });
      await shot(a, 'wrong-password');
      await fill(a, 'auth-signin', 'Password', PASSWORD);
      await submit(a, 'auth-signin');
      await signedIn(a);
      return `"${err}", then ${name.toUpperCase()} (any case) signs in`;
    });

    await c.step('Create account with an email: the code confirms it, then signed in', async ({ shot }) => {
      b = await c.newVisitor({ name: 'desktop' });
      await card(b).waitFor({ timeout: 60_000 });
      await b.page.getByTestId('auth-tab-create').click();
      await b.page.getByTestId('auth-kind-email').click();
      await fill(b, 'auth-create', 'Email', emailB);
      await fill(b, 'auth-create', 'Password', PASSWORD);
      await fill(b, 'auth-create', 'Repeat password', 'other');
      // Real mouse click once while mismatched repeat is still focused: button must not jump away.
      await submit(b, 'auth-create');
      await b.page.getByTestId('auth-error-repeat').waitFor();
      const focusedRepeatMouse = await b.page.evaluate(() => globalThis.document.activeElement?.getAttribute('name'));
      c.assert(focusedRepeatMouse === 'repeat-password', `mouse submit ran on first click: ${focusedRepeatMouse}`);
      await fill(b, 'auth-create', 'Repeat password', PASSWORD);
      await submit(b, 'auth-create');
      await b.page.getByTestId('auth-verify').waitFor({ timeout: 15_000 });
      await b.page.getByTestId('auth-resend').waitFor();
      await fill(b, 'auth-verify', 'Verification code', '000000');
      await submit(b, 'auth-verify');
      await b.page.getByTestId('auth-error-code').filter({ hasText: 'wrong' }).waitFor({ timeout: 10_000 });
      await shot(b, 'verify');
      await fill(b, 'auth-verify', 'Verification code', await code(c, emailB));
      await submit(b, 'auth-verify');
      await signedIn(b);
      return `${emailB} (wrong code refused inline, then verified)`;
    });

    await c.step('Sign out; the email and password sign in', async () => {
      await signOut(b);
      await signInWithPassword(b, emailB.toUpperCase(), PASSWORD);
      await signedIn(b);
      return 'no code needed after the first';
    });

    await c.step('The username account adds an email in the account panel', async ({ shot }) => {
      await openAccount(a);
      await a.page.getByTestId('account-email-edit').click();
      await a.page.getByTestId('account-panel').getByLabel('Email', { exact: true }).fill(emailA);
      await a.page.getByTestId('account-panel').locator('button[type=submit]').click();
      const codeField = a.page.getByTestId('account-panel').getByLabel('Verification code', { exact: true });
      await codeField.waitFor({ timeout: 15_000 });
      await codeField.fill(await code(c, emailA));
      await a.page.getByTestId('account-panel').locator('button[type=submit]').click();
      await a.page.getByTestId('account-email').filter({ hasText: emailA }).waitFor({ timeout: 15_000 });
      await shot(a, 'account-email');
      await closeAccount(a);
      return `${name} can now recover through ${emailA}`;
    });

    await c.step('Sign in with a code instead (a new account), then add a password and use it', async ({ shot }) => {
      await signOut(a);
      await a.page.getByTestId('auth-use-code').click();
      await fill(a, 'auth-code', 'Email', emailC);
      await submit(a, 'auth-code');
      await a.page.getByTestId('auth-verify').waitFor({ timeout: 15_000 });
      await fill(a, 'auth-verify', 'Verification code', await code(c, emailC));
      await submit(a, 'auth-verify');
      await signedIn(a);
      await openAccount(a);
      const before = await a.page.getByTestId('account-password').textContent();
      c.assert(before === 'Not added', `a code account has no password: ${before}`);
      await a.page.getByTestId('account-password-edit').click();
      const panel = a.page.getByTestId('account-panel');
      await panel.getByLabel('New password', { exact: true }).fill(PASSWORD);
      await panel.getByLabel('Repeat password', { exact: true }).fill(PASSWORD);
      await panel.locator('button[type=submit]').click();
      await a.page.getByTestId('account-password').filter({ hasText: 'Set' }).waitFor({ timeout: 15_000 });
      await shot(a, 'account-password');
      await closeAccount(a);
      await signOut(a);
      await signInWithPassword(a, emailC, PASSWORD);
      await signedIn(a);
      return `${emailC}: code sign-in, password added, password sign-in`;
    });

    await c.step('Forgot password: a code to the email, a new password, the old one refused', async ({ shot }) => {
      await signOut(b);
      // One code per address and minute: the sign-up code went out above, so the kit lifts the cooldown.
      await c.debug.otpCooldown(emailB);
      await b.page.getByRole('button', { name: 'Forgot password?' }).click();
      await fill(b, 'auth-forgot', 'Username or email', emailB);
      await submit(b, 'auth-forgot');
      await b.page.getByTestId('auth-reset').waitFor({ timeout: 15_000 });
      await fill(b, 'auth-reset', 'Verification code', await code(c, emailB));
      await fill(b, 'auth-reset', 'New password', NEW_PASSWORD);
      await fill(b, 'auth-reset', 'Repeat password', NEW_PASSWORD);
      await shot(b, 'reset');
      await submit(b, 'auth-reset');
      await signedIn(b);
      await signOut(b);
      await signInWithPassword(b, emailB, PASSWORD);
      await b.page.getByTestId('auth-error').filter({ hasText: 'Wrong' }).waitFor({ timeout: 15_000 });
      await fill(b, 'auth-signin', 'Password', NEW_PASSWORD);
      await submit(b, 'auth-signin');
      await signedIn(b);
      return 'the reset signs in; the old password no longer works';
    });

    await c.step('Desktop: the create card has the hero preview beside it, one per class', ({ shot }) =>
      previewShots(c, b, shot),
    );

    await c.step('Phone: the hero preview sits above the create card', ({ shot }) => previewShots(c, a, shot));
  },
};
