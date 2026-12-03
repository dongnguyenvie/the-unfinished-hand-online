// The pencil sign-in card (docs/specs/mmo.md §3.1): "Sign in" with a username or an email and a password, or a code
// mailed to the email instead; "Create account" with a username (no email, no recovery) or an email whose code
// confirms it; and "Forgot password", a code to the account's verified email. It keeps its own steps and calls
// `onSignedIn` with the member once a session is open.
import { useEffect, useRef, useState } from 'preact/hooks';

import { FACEBOOK_GROUP_URL } from '../../shared/community';
import { lang, t } from '../../shared/i18n';
import { ApiError, type ApiErrorField, errorLine, normalizeEmail } from './api-error';
import { FormErrorBanner, FormField, RuleMarks, useFocusFirstInvalid } from './form-field';
import { appleConfigured, googleConfigured, type MeAccount, type MmoAuth, type OtpChallenge } from './mmo-auth';

/** The username rule of the API, checked before the call (3-20 letters, digits or `_`). */
export const USERNAME_RE = /^[A-Za-z0-9_]{3,20}$/;
export const PASSWORD_MIN = 8;

type Screen = 'signin' | 'create' | 'code' | 'verify' | 'forgot' | 'reset';
type FieldErrors = Partial<Record<ApiErrorField, string>>;

export interface SignInFlowProps {
  auth: MmoAuth;
  /** The email last used on this device, to fill in. */
  email: string;
  /** A failure of the shell after sign-in (heroes did not load), shown when the card has none. */
  error: string;
  onSignedIn(me: MeAccount): Promise<void>;
  onOpenSettings(): void;
}

/** Validates a new password and its repeat, returning field errors for every wrong field. */
export function newPasswordErrors(password: string, repeat: string): FieldErrors {
  const errs: FieldErrors = {};
  if (password.length < PASSWORD_MIN) errs.password = t('auth.error.passwordShort');
  if (password !== repeat) errs.repeat = t('auth.error.passwordMismatch');
  return errs;
}

export function SignInFlow(props: SignInFlowProps) {
  const [screen, setScreen] = useState<Screen>('signin');
  const [busy, setBusy] = useState(false);
  const [formError, setFormError] = useState('');
  const [fieldErrors, setFieldErrors] = useState<FieldErrors>({});
  const [notice, setNotice] = useState('');
  const [identifier, setIdentifier] = useState(props.email);
  const [password, setPassword] = useState('');
  const [repeat, setRepeat] = useState('');
  const [showPassword, setShowPassword] = useState(false);
  const [kind, setKind] = useState<'username' | 'email'>('username');
  const [username, setUsername] = useState('');
  const [email, setEmail] = useState(props.email);
  const [code, setCode] = useState('');
  const [challengeId, setChallengeId] = useState('');
  /** Where the code of the `verify` step went. */
  const [sentTo, setSentTo] = useState('');
  const [verifySource, setVerifySource] = useState<'code' | 'signup'>('code');
  const [resendAt, setResendAt] = useState(0);
  const [now, setNow] = useState(() => Date.now());
  const [focusTick, setFocusTick] = useState(0);
  const signupPwRef = useRef('');
  const formRef = useRef<HTMLFormElement>(null);
  useFocusFirstInvalid(formRef, focusTick, busy);

  useEffect(() => {
    if ((screen !== 'verify' && screen !== 'reset') || resendAt <= Date.now()) return;
    const id = setInterval(() => {
      const tNow = Date.now();
      setNow(tNow);
      if (tNow >= resendAt) clearInterval(id);
    }, 1000);
    return () => clearInterval(id);
  }, [screen, resendAt]);

  const resendLeft = Math.max(0, Math.ceil((resendAt - now) / 1000));

  const applyChallenge = (ch: OtpChallenge): void => {
    setChallengeId(ch.challengeId);
    const at = Date.parse(ch.resendAvailableAt);
    setResendAt(Number.isFinite(at) ? at : Date.now() + 60_000);
    setNow(Date.now());
  };

  const go = (next: Screen): void => {
    setFormError('');
    setFieldErrors({});
    setNotice('');
    setPassword('');
    setRepeat('');
    setShowPassword(false);
    setCode('');
    if (next !== 'verify') signupPwRef.current = '';
    setScreen(next);
  };

  const clearField = (field: ApiErrorField): void => {
    setFormError('');
    setFieldErrors((prev) => {
      if (!prev[field] && !(field === 'password' && prev.repeat)) return prev;
      const next = { ...prev };
      delete next[field];
      if (field === 'password') delete next.repeat;
      return next;
    });
  };

  const setFieldErr = (field: ApiErrorField, msg: string): void => {
    setFieldErrors((prev) => (prev[field] === msg ? prev : { ...prev, [field]: msg }));
  };

  const failFields = (errs: FieldErrors): void => {
    setFormError('');
    setFieldErrors(errs);
    setFocusTick((n) => n + 1);
  };

  const run = async (work: () => Promise<void>): Promise<void> => {
    setBusy(true);
    setFormError('');
    setFieldErrors({});
    try {
      await work();
    } catch (e) {
      if (e instanceof ApiError && e.field) {
        setFieldErrors({ [e.field]: e.message });
        setFocusTick((n) => n + 1);
      } else {
        setFormError(errorLine(e));
      }
    } finally {
      setBusy(false);
    }
  };

  const signIn = (): Promise<void> =>
    run(async () => {
      const errs: FieldErrors = {};
      if (!identifier.trim()) errs.identifier = t('auth.error.fillIdentifier');
      if (!password) errs.password = t('auth.error.fillPassword');
      if (Object.keys(errs).length > 0) {
        failFields(errs);
        return;
      }
      await props.onSignedIn(await props.auth.signInWithPassword(identifier.trim(), password));
    });

  const sendCode = (): Promise<void> =>
    run(async () => {
      const addr = normalizeEmail(email);
      if (!addr) {
        failFields({ email: t('auth.error.emailInvalid') });
        return;
      }
      const ch = await props.auth.requestEmailOtp(addr, lang);
      setVerifySource('code');
      setSentTo(addr);
      go('verify');
      applyChallenge(ch);
    });

  const create = (): Promise<void> =>
    run(async () => {
      const errs: FieldErrors = newPasswordErrors(password, repeat);
      if (kind === 'username') {
        if (!USERNAME_RE.test(username.trim())) errs.username = t('auth.error.usernameShape');
        if (Object.keys(errs).length > 0) {
          failFields(errs);
          return;
        }
        await props.onSignedIn(await props.auth.signUpWithUsername(username.trim(), password));
        return;
      }
      const addr = normalizeEmail(email);
      if (!addr) errs.email = t('auth.error.emailInvalid');
      if (Object.keys(errs).length > 0 || !addr) {
        failFields(errs);
        return;
      }
      const ch = await props.auth.signUpWithEmail(addr, password, lang);
      signupPwRef.current = password;
      setVerifySource('signup');
      setSentTo(addr);
      go('verify');
      applyChallenge(ch);
    });

  const verify = (): Promise<void> =>
    run(async () => {
      if (!code.trim()) {
        failFields({ code: t('mmo.otp.invalid') });
        return;
      }
      await props.onSignedIn(await props.auth.verifyEmailOtp(challengeId, code.trim(), sentTo));
    });

  const forgot = (): Promise<void> =>
    run(async () => {
      if (!identifier.trim()) {
        failFields({ identifier: t('auth.error.fillIdentifier') });
        return;
      }
      const ch = await props.auth.requestPasswordReset(identifier.trim(), lang);
      go('reset');
      applyChallenge(ch);
      setNotice(t('auth.forgot.sent'));
    });

  const resend = (): Promise<void> =>
    run(async () => {
      if (screen === 'reset') {
        const ch = await props.auth.requestPasswordReset(identifier.trim(), lang);
        applyChallenge(ch);
        setNotice(t('auth.forgot.sent'));
        return;
      }
      const ch =
        verifySource === 'signup'
          ? await props.auth.signUpWithEmail(sentTo, signupPwRef.current, lang)
          : await props.auth.requestEmailOtp(sentTo, lang);
      applyChallenge(ch);
      setNotice(t('mmo.otp.sent', { email: sentTo }));
    });

  const reset = (): Promise<void> =>
    run(async () => {
      const errs: FieldErrors = newPasswordErrors(password, repeat);
      if (!code.trim()) errs.code = t('mmo.otp.invalid');
      if (Object.keys(errs).length > 0) {
        failFields(errs);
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
  const compact = screen === 'create' || screen === 'verify' || screen === 'reset';
  const bannerError = formError || props.error;
  const passwordToggle = {
    shown: showPassword,
    showLabel: t('auth.password.show'),
    hideLabel: t('auth.password.hide'),
    onToggle: () => setShowPassword((v) => !v),
  };
  const passwordLengthRule = [
    { label: t('auth.rule.passwordLength', { min: PASSWORD_MIN }), met: password.length >= PASSWORD_MIN },
  ];
  const passwordMatchRule = [{ label: t('auth.rule.passwordMatch'), met: password.length > 0 && password === repeat }];

  const onBlurUsername = () => {
    if (username.trim().length > 0 && !USERNAME_RE.test(username.trim())) {
      setFieldErr('username', t('auth.error.usernameShape'));
    }
  };
  const onBlurNewPassword = () => {
    if (password.length > 0 && password.length < PASSWORD_MIN) {
      setFieldErr('password', t('auth.error.passwordShort'));
    }
    if (repeat.length > 0 && password !== repeat) {
      setFieldErr('repeat', t('auth.error.passwordMismatch'));
    }
  };
  const onBlurRepeat = () => {
    if (repeat.length > 0 && password !== repeat) {
      setFieldErr('repeat', t('auth.error.passwordMismatch'));
    }
  };

  return (
    <div class={`title-card mmo-auth${compact ? ' compact' : ''}`} data-testid="auth-card">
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
          <form ref={formRef} class="mmo-signin-form" data-testid="auth-signin" onSubmit={submit(signIn)}>
            <FormField
              label={t('auth.field.identifier')}
              name="username"
              autocomplete="username"
              enterKeyHint="next"
              maxLength={320}
              value={identifier}
              busy={busy}
              error={fieldErrors.identifier}
              errorTestId="auth-error-identifier"
              onInput={(v) => {
                setIdentifier(v);
                clearField('identifier');
              }}
            />
            <FormField
              label={t('auth.field.password')}
              type={showPassword ? 'text' : 'password'}
              name="password"
              autocomplete="current-password"
              enterKeyHint="done"
              maxLength={256}
              value={password}
              busy={busy}
              error={fieldErrors.password}
              errorTestId="auth-error-password"
              togglePassword={passwordToggle}
              onInput={(v) => {
                setPassword(v);
                clearField('password');
              }}
            />
            <FormErrorBanner error={bannerError} testId="auth-error" />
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
          <form ref={formRef} class="mmo-signin-form" data-testid="auth-create" onSubmit={submit(create)}>
            <div class="chips mmo-auth-kind" role="group" aria-label={t('auth.create.kind')}>
              <button
                type="button"
                class={`chip ${kind === 'username' ? 'on' : ''}`}
                aria-pressed={kind === 'username'}
                data-testid="auth-kind-username"
                onClick={() => {
                  setKind('username');
                  clearField('email');
                  clearField('username');
                }}
              >
                {t('auth.create.withUsername')}
              </button>
              <button
                type="button"
                class={`chip ${kind === 'email' ? 'on' : ''}`}
                aria-pressed={kind === 'email'}
                data-testid="auth-kind-email"
                onClick={() => {
                  setKind('email');
                  clearField('username');
                  clearField('email');
                }}
              >
                {t('auth.create.withEmail')}
              </button>
            </div>
            {kind === 'username' ? (
              <FormField
                label={t('auth.field.username')}
                name="username"
                autocomplete="username"
                enterKeyHint="next"
                maxLength={20}
                value={username}
                busy={busy}
                error={fieldErrors.username}
                errorTestId="auth-error-username"
                onInput={(v) => {
                  setUsername(v);
                  clearField('username');
                }}
                onBlur={onBlurUsername}
              >
                <RuleMarks rules={[{ label: t('auth.rule.username'), met: USERNAME_RE.test(username.trim()) }]} />
              </FormField>
            ) : (
              <FormField
                label={t('auth.field.email')}
                type="email"
                name="email"
                autocomplete="email"
                inputMode="email"
                enterKeyHint="next"
                maxLength={320}
                value={email}
                busy={busy}
                error={fieldErrors.email}
                errorTestId="auth-error-email"
                onInput={(v) => {
                  setEmail(v);
                  clearField('email');
                }}
              />
            )}
            <FormField
              label={t('auth.field.password')}
              type={showPassword ? 'text' : 'password'}
              name="new-password"
              autocomplete="new-password"
              enterKeyHint="next"
              maxLength={256}
              value={password}
              busy={busy}
              error={fieldErrors.password}
              errorTestId="auth-error-password"
              togglePassword={passwordToggle}
              onInput={(v) => {
                setPassword(v);
                clearField('password');
              }}
              onBlur={onBlurNewPassword}
            >
              <RuleMarks rules={passwordLengthRule} />
            </FormField>
            <FormField
              label={t('auth.field.repeat')}
              type={showPassword ? 'text' : 'password'}
              name="repeat-password"
              autocomplete="new-password"
              enterKeyHint="done"
              maxLength={256}
              value={repeat}
              busy={busy}
              error={fieldErrors.repeat}
              errorTestId="auth-error-repeat"
              onInput={(v) => {
                setRepeat(v);
                clearField('repeat');
              }}
              onBlur={onBlurRepeat}
            >
              <RuleMarks rules={passwordMatchRule} />
            </FormField>
            {kind === 'username' && (
              <p class="mmo-auth-info" role="note" data-testid="auth-no-recovery">
                {t('auth.create.noRecovery')}
              </p>
            )}
            <FormErrorBanner error={bannerError} testId="auth-error" />
            <div class="title-actions">
              <button type="submit" class="primary" disabled={busy}>
                {busy ? t('auth.create.busy') : t('auth.create.button')}
              </button>
            </div>
            <small class="dim">{t('auth.create.legal')}</small>
          </form>
        )}

        {screen === 'code' && (
          <form ref={formRef} class="mmo-signin-form" data-testid="auth-code" onSubmit={submit(sendCode)}>
            <h2>{t('auth.code.title')}</h2>
            <FormField
              label={t('auth.field.email')}
              type="email"
              name="email"
              autocomplete="email"
              inputMode="email"
              enterKeyHint="send"
              maxLength={320}
              value={email}
              busy={busy}
              error={fieldErrors.email}
              errorTestId="auth-error-email"
              onInput={(v) => {
                setEmail(v);
                clearField('email');
              }}
            />
            <FormErrorBanner error={bannerError} testId="auth-error" />
            <div class="title-actions">
              <button type="submit" class="primary" disabled={busy}>
                {busy ? t('mmo.signIn.signingIn') : t('mmo.signIn.button')}
              </button>
            </div>
          </form>
        )}

        {screen === 'verify' && (
          <form ref={formRef} class="mmo-signin-form" data-testid="auth-verify" onSubmit={submit(verify)}>
            <h2>{t('mmo.otp.title')}</h2>
            <p class="dim">{t('mmo.otp.sent', { email: sentTo })}</p>
            <FormField
              label={t('mmo.otp.codeLabel')}
              name="otp"
              autocomplete="one-time-code"
              inputMode="numeric"
              enterKeyHint="done"
              maxLength={16}
              value={code}
              busy={busy}
              error={fieldErrors.code}
              errorTestId="auth-error-code"
              onInput={(v) => {
                setCode(v);
                clearField('code');
              }}
            />
            <FormErrorBanner error={bannerError} testId="auth-error" />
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
          <form ref={formRef} class="mmo-signin-form" data-testid="auth-forgot" onSubmit={submit(forgot)}>
            <h2>{t('auth.forgot.title')}</h2>
            <p class="dim">{t('auth.forgot.hint')}</p>
            <FormField
              label={t('auth.field.identifier')}
              name="username"
              autocomplete="username"
              enterKeyHint="send"
              maxLength={320}
              value={identifier}
              busy={busy}
              error={fieldErrors.identifier}
              errorTestId="auth-error-identifier"
              onInput={(v) => {
                setIdentifier(v);
                clearField('identifier');
              }}
            />
            <FormErrorBanner error={bannerError} testId="auth-error" />
            <div class="title-actions">
              <button type="submit" class="primary" disabled={busy}>
                {busy ? t('mmo.signIn.signingIn') : t('mmo.signIn.button')}
              </button>
            </div>
          </form>
        )}

        {screen === 'reset' && (
          <form ref={formRef} class="mmo-signin-form" data-testid="auth-reset" onSubmit={submit(reset)}>
            <h2>{t('auth.reset.title')}</h2>
            {notice && !bannerError && (
              <p class="dim" role="status">
                {notice}
              </p>
            )}
            <FormField
              label={t('mmo.otp.codeLabel')}
              name="otp"
              autocomplete="one-time-code"
              inputMode="numeric"
              enterKeyHint="next"
              maxLength={16}
              value={code}
              busy={busy}
              error={fieldErrors.code}
              errorTestId="auth-error-code"
              onInput={(v) => {
                setCode(v);
                clearField('code');
              }}
            />
            <FormField
              label={t('auth.field.newPassword')}
              type={showPassword ? 'text' : 'password'}
              name="new-password"
              autocomplete="new-password"
              enterKeyHint="next"
              maxLength={256}
              value={password}
              busy={busy}
              error={fieldErrors.password}
              errorTestId="auth-error-password"
              togglePassword={passwordToggle}
              onInput={(v) => {
                setPassword(v);
                clearField('password');
              }}
              onBlur={onBlurNewPassword}
            >
              <RuleMarks rules={passwordLengthRule} />
            </FormField>
            <FormField
              label={t('auth.field.repeat')}
              type={showPassword ? 'text' : 'password'}
              name="repeat-password"
              autocomplete="new-password"
              enterKeyHint="done"
              maxLength={256}
              value={repeat}
              busy={busy}
              error={fieldErrors.repeat}
              errorTestId="auth-error-repeat"
              onInput={(v) => {
                setRepeat(v);
                clearField('repeat');
              }}
              onBlur={onBlurRepeat}
            >
              <RuleMarks rules={passwordMatchRule} />
            </FormField>
            <FormErrorBanner error={bannerError} testId="auth-error" />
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
            {(screen === 'verify' || screen === 'reset') && (
              <button
                type="button"
                class="link"
                disabled={busy || resendLeft > 0}
                data-testid="auth-resend"
                onClick={() => void resend()}
              >
                {resendLeft > 0 ? t('auth.code.resendWait', { seconds: resendLeft }) : t('auth.code.resend')}
              </button>
            )}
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
                onClick={() => setFormError(t('mmo.signIn.oauthUnavailable'))}
              >
                {t('mmo.signIn.google')}
              </button>
            )}
            {showApple && (
              <button
                type="button"
                class="btn"
                disabled={busy}
                onClick={() => setFormError(t('mmo.signIn.oauthUnavailable'))}
              >
                {t('mmo.signIn.apple')}
              </button>
            )}
          </div>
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
