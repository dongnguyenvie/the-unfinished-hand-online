// The pencil sign-in card (docs/specs/mmo.md §3.1): "Sign in" with a username or an email and a password, or a code
// mailed to the email instead; "Create account" with a username (no email, no recovery) or an email whose code
// confirms it; and "Forgot password", a code to the account's verified email. It keeps its own steps and calls
// `onSignedIn` with the member once a session is open.
import { useState } from 'preact/hooks';

import { FACEBOOK_GROUP_URL } from '../../shared/community';
import { lang, t } from '../../shared/i18n';
import { errorLine, normalizeEmail } from './api-error';
import { appleConfigured, googleConfigured, type MeAccount, type MmoAuth } from './mmo-auth';

/** The username rule of the API, checked before the call (3-20 letters, digits or `_`). */
const USERNAME_RE = /^[A-Za-z0-9_]{3,20}$/;
export const PASSWORD_MIN = 8;

type Screen = 'signin' | 'create' | 'code' | 'verify' | 'forgot' | 'reset';

export interface SignInFlowProps {
  auth: MmoAuth;
  /** The email last used on this device, to fill in. */
  email: string;
  /** A failure of the shell after sign-in (heroes did not load), shown when the card has none. */
  error: string;
  onSignedIn(me: MeAccount): Promise<void>;
  onOpenSettings(): void;
}

/** A labelled text field of the card. */
function Field(props: {
  label: string;
  type?: string;
  name: string;
  autocomplete: string;
  value: string;
  busy: boolean;
  inputMode?: 'numeric' | 'email' | 'text';
  maxLength?: number;
  onInput(v: string): void;
}) {
  return (
    <label class="mmo-field">
      <span>{props.label}</span>
      <input
        type={props.type ?? 'text'}
        name={props.name}
        autocomplete={props.autocomplete}
        inputMode={props.inputMode}
        maxLength={props.maxLength}
        autocapitalize="off"
        spellcheck={false}
        value={props.value}
        disabled={props.busy}
        onInput={(e) => props.onInput(e.currentTarget.value)}
      />
    </label>
  );
}

/** A new password and its repeat; the message of what is wrong, or '' when both are fine. */
export function newPasswordProblem(password: string, repeat: string): string {
  if (password.length < PASSWORD_MIN) return t('auth.error.passwordShort');
  if (password !== repeat) return t('auth.error.passwordMismatch');
  return '';
}

export function SignInFlow(props: SignInFlowProps) {
  const [screen, setScreen] = useState<Screen>('signin');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const [identifier, setIdentifier] = useState(props.email);
  const [password, setPassword] = useState('');
  const [repeat, setRepeat] = useState('');
  const [kind, setKind] = useState<'username' | 'email'>('username');
  const [username, setUsername] = useState('');
  const [email, setEmail] = useState(props.email);
  const [code, setCode] = useState('');
  const [challengeId, setChallengeId] = useState('');
  /** Where the code of the `verify` step went. */
  const [sentTo, setSentTo] = useState('');

  const go = (next: Screen): void => {
    setError('');
    setNotice('');
    setPassword('');
    setRepeat('');
    setCode('');
    setScreen(next);
  };

  const run = async (work: () => Promise<void>): Promise<void> => {
    setBusy(true);
    setError('');
    try {
      await work();
    } catch (e) {
      setError(errorLine(e));
    } finally {
      setBusy(false);
    }
  };

  const signIn = (): Promise<void> =>
    run(async () => {
      if (!identifier.trim() || !password) {
        setError(t('auth.error.fillBoth'));
        return;
      }
      await props.onSignedIn(await props.auth.signInWithPassword(identifier.trim(), password));
    });

  const sendCode = (): Promise<void> =>
    run(async () => {
      const addr = normalizeEmail(email);
      if (!addr) {
        setError(t('auth.error.emailInvalid'));
        return;
      }
      const ch = await props.auth.requestEmailOtp(addr, lang);
      setChallengeId(ch.challengeId);
      setSentTo(addr);
      go('verify');
    });

  const create = (): Promise<void> =>
    run(async () => {
      const problem = newPasswordProblem(password, repeat);
      if (kind === 'username') {
        if (!USERNAME_RE.test(username.trim())) {
          setError(t('auth.error.usernameShape'));
          return;
        }
        if (problem) {
          setError(problem);
          return;
        }
        await props.onSignedIn(await props.auth.signUpWithUsername(username.trim(), password));
        return;
      }
      const addr = normalizeEmail(email);
      if (!addr) {
        setError(t('auth.error.emailInvalid'));
        return;
      }
      if (problem) {
        setError(problem);
        return;
      }
      const ch = await props.auth.signUpWithEmail(addr, password, lang);
      setChallengeId(ch.challengeId);
      setSentTo(addr);
      go('verify');
    });

  const verify = (): Promise<void> =>
    run(async () => {
      if (!code.trim()) {
        setError(t('mmo.otp.invalid'));
        return;
      }
      await props.onSignedIn(await props.auth.verifyEmailOtp(challengeId, code.trim(), sentTo));
    });

  const forgot = (): Promise<void> =>
    run(async () => {
      if (!identifier.trim()) {
        setError(t('auth.error.fillIdentifier'));
        return;
      }
      const ch = await props.auth.requestPasswordReset(identifier.trim(), lang);
      setChallengeId(ch.challengeId);
      go('reset');
      setNotice(t('auth.forgot.sent'));
    });

  const reset = (): Promise<void> =>
    run(async () => {
      if (!code.trim()) {
        setError(t('mmo.otp.invalid'));
        return;
      }
      const problem = newPasswordProblem(password, repeat);
      if (problem) {
        setError(problem);
        return;
      }
      await props.onSignedIn(await props.auth.resetPassword(challengeId, code.trim(), password));
    });

  const submit = (work: () => Promise<void>) => (e: Event) => {
    e.preventDefault();
    if (!busy) void work();
  };

  const showGoogle = googleConfigured();
  const showApple = appleConfigured();
  const tabs = screen === 'signin' || screen === 'create';
  const pw = (label: string, value: string, set: (v: string) => void, name: string, fresh: boolean) => (
    <Field
      label={label}
      type="password"
      name={name}
      autocomplete={fresh ? 'new-password' : 'current-password'}
      maxLength={256}
      value={value}
      busy={busy}
      onInput={set}
    />
  );

  return (
    <div class="title-card mmo-auth" data-testid="auth-card">
      <h1>{t('app.title')}</h1>
      <p class="tag">{t('title.tagline')}</p>

      {tabs && (
        <div class="mmo-auth-tabs" role="tablist">
          <button
            type="button"
            role="tab"
            aria-selected={screen === 'signin'}
            class={`chip ${screen === 'signin' ? 'on' : ''}`}
            data-testid="auth-tab-signin"
            onClick={() => go('signin')}
          >
            {t('auth.tab.signIn')}
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={screen === 'create'}
            class={`chip ${screen === 'create' ? 'on' : ''}`}
            data-testid="auth-tab-create"
            onClick={() => go('create')}
          >
            {t('auth.tab.create')}
          </button>
        </div>
      )}

      {/* The forms and their messages: the right column of the card on a short landscape screen (mmo.css). */}
      <div class="mmo-auth-body">
        {screen === 'signin' && (
          <form class="mmo-signin-form" data-testid="auth-signin" onSubmit={submit(signIn)}>
            <Field
              label={t('auth.field.identifier')}
              name="username"
              autocomplete="username"
              maxLength={320}
              value={identifier}
              busy={busy}
              onInput={setIdentifier}
            />
            {pw(t('auth.field.password'), password, setPassword, 'password', false)}
            <div class="title-actions">
              <button type="submit" class="primary" disabled={busy}>
                {busy ? t('auth.signIn.busy') : t('auth.signIn.button')}
              </button>
            </div>
            <div class="mmo-auth-links">
              <button type="button" class="link" disabled={busy} onClick={() => go('forgot')}>
                {t('auth.forgot.link')}
              </button>
              <button
                type="button"
                class="link"
                disabled={busy}
                data-testid="auth-use-code"
                onClick={() => {
                  if (identifier.includes('@')) setEmail(identifier.trim());
                  go('code');
                }}
              >
                {t('auth.code.link')}
              </button>
            </div>
          </form>
        )}

        {screen === 'create' && (
          <form class="mmo-signin-form" data-testid="auth-create" onSubmit={submit(create)}>
            <div class="chips mmo-auth-kind" role="group" aria-label={t('auth.create.kind')}>
              <button
                type="button"
                class={`chip ${kind === 'username' ? 'on' : ''}`}
                aria-pressed={kind === 'username'}
                data-testid="auth-kind-username"
                onClick={() => setKind('username')}
              >
                {t('auth.create.withUsername')}
              </button>
              <button
                type="button"
                class={`chip ${kind === 'email' ? 'on' : ''}`}
                aria-pressed={kind === 'email'}
                data-testid="auth-kind-email"
                onClick={() => setKind('email')}
              >
                {t('auth.create.withEmail')}
              </button>
            </div>
            {kind === 'username' ? (
              <>
                <Field
                  label={t('auth.field.username')}
                  name="username"
                  autocomplete="username"
                  maxLength={20}
                  value={username}
                  busy={busy}
                  onInput={setUsername}
                />
                <small class="dim">{t('auth.create.usernameRule')}</small>
              </>
            ) : (
              <Field
                label={t('auth.field.email')}
                type="email"
                name="email"
                autocomplete="email"
                inputMode="email"
                maxLength={320}
                value={email}
                busy={busy}
                onInput={setEmail}
              />
            )}
            {pw(t('auth.field.password'), password, setPassword, 'new-password', true)}
            {pw(t('auth.field.repeat'), repeat, setRepeat, 'repeat-password', true)}
            <small class="dim">{t('auth.create.passwordRule', { min: PASSWORD_MIN })}</small>
            {kind === 'username' && (
              <p class="mmo-auth-warn" role="note" data-testid="auth-no-recovery">
                {t('auth.create.noRecovery')}
              </p>
            )}
            <div class="title-actions">
              <button type="submit" class="primary" disabled={busy}>
                {busy ? t('auth.create.busy') : t('auth.create.button')}
              </button>
            </div>
            <small class="dim">{t('auth.create.legal')}</small>
          </form>
        )}

        {screen === 'code' && (
          <form class="mmo-signin-form" data-testid="auth-code" onSubmit={submit(sendCode)}>
            <h2>{t('auth.code.title')}</h2>
            <Field
              label={t('auth.field.email')}
              type="email"
              name="email"
              autocomplete="email"
              inputMode="email"
              maxLength={320}
              value={email}
              busy={busy}
              onInput={setEmail}
            />
            <div class="title-actions">
              <button type="submit" class="primary" disabled={busy}>
                {busy ? t('mmo.signIn.signingIn') : t('mmo.signIn.button')}
              </button>
            </div>
          </form>
        )}

        {screen === 'verify' && (
          <form class="mmo-signin-form" data-testid="auth-verify" onSubmit={submit(verify)}>
            <h2>{t('mmo.otp.title')}</h2>
            <p class="dim">{t('mmo.otp.sent', { email: sentTo })}</p>
            <Field
              label={t('mmo.otp.codeLabel')}
              name="otp"
              autocomplete="one-time-code"
              inputMode="numeric"
              maxLength={16}
              value={code}
              busy={busy}
              onInput={setCode}
            />
            <div class="title-actions">
              <button type="submit" class="primary" disabled={busy}>
                {busy ? t('mmo.otp.verifying') : t('mmo.otp.verify')}
              </button>
            </div>
            <small class="dim" data-testid="auth-spam-hint">
              {t('mmo.otp.spamHint')}
            </small>
          </form>
        )}

        {screen === 'forgot' && (
          <form class="mmo-signin-form" data-testid="auth-forgot" onSubmit={submit(forgot)}>
            <h2>{t('auth.forgot.title')}</h2>
            <p class="dim">{t('auth.forgot.hint')}</p>
            <Field
              label={t('auth.field.identifier')}
              name="username"
              autocomplete="username"
              maxLength={320}
              value={identifier}
              busy={busy}
              onInput={setIdentifier}
            />
            <div class="title-actions">
              <button type="submit" class="primary" disabled={busy}>
                {busy ? t('mmo.signIn.signingIn') : t('mmo.signIn.button')}
              </button>
            </div>
          </form>
        )}

        {screen === 'reset' && (
          <form class="mmo-signin-form" data-testid="auth-reset" onSubmit={submit(reset)}>
            <h2>{t('auth.reset.title')}</h2>
            <Field
              label={t('mmo.otp.codeLabel')}
              name="otp"
              autocomplete="one-time-code"
              inputMode="numeric"
              maxLength={16}
              value={code}
              busy={busy}
              onInput={setCode}
            />
            {pw(t('auth.field.newPassword'), password, setPassword, 'new-password', true)}
            {pw(t('auth.field.repeat'), repeat, setRepeat, 'repeat-password', true)}
            <div class="title-actions">
              <button type="submit" class="primary" disabled={busy}>
                {busy ? t('auth.reset.busy') : t('auth.reset.button')}
              </button>
            </div>
            <small class="dim" data-testid="auth-spam-hint">
              {t('mmo.otp.spamHint')}
            </small>
          </form>
        )}

        {!tabs && (
          <div class="mmo-auth-links">
            <button type="button" class="link" disabled={busy} data-testid="auth-back" onClick={() => go('signin')}>
              {t('auth.back')}
            </button>
          </div>
        )}

        {tabs && (showGoogle || showApple) && (
          <div class="mmo-oauth">
            {showGoogle && (
              <button
                type="button"
                class="btn"
                disabled={busy}
                onClick={() => setError(t('mmo.signIn.oauthUnavailable'))}
              >
                {t('mmo.signIn.google')}
              </button>
            )}
            {showApple && (
              <button
                type="button"
                class="btn"
                disabled={busy}
                onClick={() => setError(t('mmo.signIn.oauthUnavailable'))}
              >
                {t('mmo.signIn.apple')}
              </button>
            )}
          </div>
        )}
        {notice && !error && (
          <p class="dim" role="status">
            {notice}
          </p>
        )}
        {(error || props.error) && (
          <p class="mmo-error" role="alert" data-testid="auth-error">
            {error || props.error}
          </p>
        )}
      </div>
      <div class="mmo-title-foot">
        <button type="button" class="btn small" onClick={props.onOpenSettings}>
          {t('mmo.settings.title')}
        </button>
        <a
          class="link"
          href={FACEBOOK_GROUP_URL}
          target="_blank"
          rel="noopener noreferrer"
          data-testid="title-community-link"
        >
          {t('community.title')}
        </a>
      </div>
    </div>
  );
}
