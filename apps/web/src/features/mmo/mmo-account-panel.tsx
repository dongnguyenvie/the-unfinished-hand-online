// The Account panel, opened from Settings when signed in (docs/specs/mmo.md §3.1): the username, the email that
// recovers the account (added or changed with a code) and the password (added, or changed with the current one).
import { useEffect, useRef, useState } from 'preact/hooks';

import { lang, t } from '../../shared/i18n';
import { ApiError, type ApiErrorField, errorLine, normalizeEmail } from './api-error';
import { FormErrorBanner, FormField, RuleMarks, useFocusFirstInvalid } from './form-field';
import type { MemberCredentials, MmoAuth } from './mmo-auth';
import { newPasswordErrors, PASSWORD_MIN } from './mmo-sign-in';

export interface AccountPanelProps {
  auth: MmoAuth;
  onClose(): void;
}

type Editing = '' | 'email' | 'emailCode' | 'password';
type FieldErrors = Partial<Record<ApiErrorField, string>>;

export function AccountPanel({ auth, onClose }: AccountPanelProps) {
  const [creds, setCreds] = useState<MemberCredentials | null>(null);
  const [editing, setEditing] = useState<Editing>('');
  const [busy, setBusy] = useState(false);
  const [formError, setFormError] = useState('');
  const [fieldErrors, setFieldErrors] = useState<FieldErrors>({});
  const [notice, setNotice] = useState('');
  const [email, setEmail] = useState('');
  const [code, setCode] = useState('');
  const [current, setCurrent] = useState('');
  const [next, setNext] = useState('');
  const [repeat, setRepeat] = useState('');
  const [showPassword, setShowPassword] = useState(false);
  const [focusTick, setFocusTick] = useState(0);
  const formRef = useRef<HTMLFormElement>(null);
  useFocusFirstInvalid(formRef, focusTick, busy);

  const load = async (): Promise<void> => {
    try {
      setCreds(await auth.myCredentials());
    } catch (e) {
      setFormError(errorLine(e));
    }
  };
  useEffect(() => {
    void load();
  }, []);

  const open = (what: Editing): void => {
    setEditing(what);
    setFormError('');
    setFieldErrors({});
    setNotice('');
    setCode('');
    setCurrent('');
    setNext('');
    setRepeat('');
    setShowPassword(false);
  };

  const clearField = (field: ApiErrorField): void => {
    setFormError('');
    setFieldErrors((prev) => {
      if (!prev[field] && !(field === 'password' && prev.repeat)) return prev;
      const copy = { ...prev };
      delete copy[field];
      if (field === 'password') delete copy.repeat;
      return copy;
    });
  };

  const failFields = (errs: FieldErrors): void => {
    setFormError('');
    setFieldErrors(errs);
    setFocusTick((n) => n + 1);
  };

  const run = (work: () => Promise<void>) => async (e: Event) => {
    e.preventDefault();
    if (busy) return;
    setBusy(true);
    setFormError('');
    setFieldErrors({});
    try {
      await work();
    } catch (err) {
      if (err instanceof ApiError && err.field) {
        setFieldErrors({ [err.field]: err.message });
        setFocusTick((n) => n + 1);
      } else {
        setFormError(errorLine(err));
      }
    } finally {
      setBusy(false);
    }
  };

  const sendEmailCode = run(async () => {
    const addr = normalizeEmail(email);
    if (!addr) {
      failFields({ email: t('auth.error.emailInvalid') });
      return;
    }
    await auth.requestEmailChange(addr, lang);
    setEditing('emailCode');
    setNotice(t('mmo.otp.sent', { email: addr }));
  });

  const confirmEmail = run(async () => {
    if (!code.trim()) {
      failFields({ code: t('mmo.otp.invalid') });
      return;
    }
    await auth.confirmEmailChange(code.trim());
    open('');
    setNotice(t('auth.account.emailSaved'));
    await load();
  });

  const savePassword = run(async () => {
    const had = creds?.hasPassword ?? false;
    const errs: FieldErrors = newPasswordErrors(next, repeat);
    if (had && !current) errs.currentPassword = t('auth.error.currentPassword');
    if (Object.keys(errs).length > 0) {
      failFields(errs);
      return;
    }
    await auth.setPassword(had ? current : null, next);
    open('');
    setNotice(had ? t('auth.account.passwordChanged') : t('auth.account.passwordAdded'));
    await load();
  });

  const passwordToggle = {
    shown: showPassword,
    showLabel: t('auth.password.show'),
    hideLabel: t('auth.password.hide'),
    onToggle: () => setShowPassword((v) => !v),
  };
  const passwordRules = [
    { label: t('auth.rule.passwordLength', { min: PASSWORD_MIN }), met: next.length >= PASSWORD_MIN },
    { label: t('auth.rule.passwordMatch'), met: next.length > 0 && next === repeat },
  ];

  return (
    <div class="scrim" role="dialog" aria-modal="true" aria-label={t('auth.account.title')}>
      <div class="plate panel mmo-account" data-testid="account-panel">
        <header>
          <h2>{t('auth.account.title')}</h2>
          <button type="button" class="x" aria-label={t('mmo.settings.close')} onClick={onClose}>
            ×
          </button>
        </header>
        <div class="body">
          {!creds ? (
            <>
              {!formError && <p class="dim">{t('auth.account.loading')}</p>}
              <FormErrorBanner error={formError} testId="account-error" />
            </>
          ) : (
            <>
              <div class="setting">
                <div>
                  <strong>{t('auth.field.username')}</strong>
                  <small data-testid="account-username">{creds.username ?? t('auth.account.none')}</small>
                </div>
              </div>

              <div class="setting">
                <div>
                  <strong>{t('auth.field.email')}</strong>
                  <small data-testid="account-email">{creds.recoveryEmail ?? t('auth.account.none')}</small>
                  {!creds.recoveryEmail && <small class="mmo-auth-info">{t('auth.account.noRecovery')}</small>}
                </div>
                {editing !== 'email' && editing !== 'emailCode' && (
                  <button
                    type="button"
                    class="btn small"
                    data-testid="account-email-edit"
                    onClick={() => {
                      setEmail('');
                      open('email');
                    }}
                  >
                    {creds.recoveryEmail ? t('auth.account.changeEmail') : t('auth.account.addEmail')}
                  </button>
                )}
              </div>
              {editing === 'email' && (
                <form ref={formRef} class="mmo-account-form" onSubmit={sendEmailCode}>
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
                    errorTestId="account-error-email"
                    onInput={(v) => {
                      setEmail(v);
                      clearField('email');
                    }}
                    onBlur={() => {
                      if (email.trim().length > 0 && !normalizeEmail(email)) {
                        setFieldErrors((prev) => ({ ...prev, email: t('auth.error.emailInvalid') }));
                      }
                    }}
                  />
                  <FormErrorBanner error={formError} testId="account-error" />
                  <div class="mmo-account-actions">
                    <button type="button" class="link" onClick={() => open('')} disabled={busy}>
                      {t('auth.account.cancel')}
                    </button>
                    <button type="submit" class="btn primary" disabled={busy}>
                      {t('mmo.signIn.button')}
                    </button>
                  </div>
                </form>
              )}
              {editing === 'emailCode' && (
                <form ref={formRef} class="mmo-account-form" onSubmit={confirmEmail}>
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
                    errorTestId="account-error-code"
                    onInput={(v) => {
                      setCode(v);
                      clearField('code');
                    }}
                  />
                  <small class="dim" data-testid="auth-spam-hint">
                    {t('mmo.otp.spamHint')}
                  </small>
                  <FormErrorBanner error={formError} testId="account-error" />
                  <div class="mmo-account-actions">
                    <button type="button" class="link" onClick={() => open('')} disabled={busy}>
                      {t('auth.account.cancel')}
                    </button>
                    <button type="submit" class="btn primary" disabled={busy}>
                      {t('auth.account.confirm')}
                    </button>
                  </div>
                </form>
              )}

              <div class="setting">
                <div>
                  <strong>{t('auth.field.password')}</strong>
                  <small data-testid="account-password">
                    {creds.hasPassword ? t('auth.account.passwordSet') : t('auth.account.none')}
                  </small>
                </div>
                {editing !== 'password' && (
                  <button
                    type="button"
                    class="btn small"
                    data-testid="account-password-edit"
                    onClick={() => open('password')}
                  >
                    {creds.hasPassword ? t('auth.account.changePassword') : t('auth.account.addPassword')}
                  </button>
                )}
              </div>
              {editing === 'password' && (
                <form ref={formRef} class="mmo-account-form" onSubmit={savePassword}>
                  {creds.hasPassword && (
                    <FormField
                      label={t('auth.field.currentPassword')}
                      type={showPassword ? 'text' : 'password'}
                      name="current-password"
                      autocomplete="current-password"
                      enterKeyHint="next"
                      maxLength={256}
                      value={current}
                      busy={busy}
                      error={fieldErrors.currentPassword}
                      errorTestId="account-error-currentPassword"
                      togglePassword={passwordToggle}
                      onInput={(v) => {
                        setCurrent(v);
                        clearField('currentPassword');
                      }}
                    />
                  )}
                  <FormField
                    label={t('auth.field.newPassword')}
                    type={showPassword ? 'text' : 'password'}
                    name="new-password"
                    autocomplete="new-password"
                    enterKeyHint="next"
                    maxLength={256}
                    value={next}
                    busy={busy}
                    error={fieldErrors.password}
                    errorTestId="account-error-password"
                    togglePassword={!creds.hasPassword ? passwordToggle : undefined}
                    onInput={(v) => {
                      setNext(v);
                      clearField('password');
                    }}
                    onBlur={() => {
                      if (next.length > 0 && next.length < PASSWORD_MIN) {
                        setFieldErrors((prev) => ({ ...prev, password: t('auth.error.passwordShort') }));
                      }
                      if (repeat.length > 0 && next !== repeat) {
                        setFieldErrors((prev) => ({ ...prev, repeat: t('auth.error.passwordMismatch') }));
                      }
                    }}
                  />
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
                    errorTestId="account-error-repeat"
                    onInput={(v) => {
                      setRepeat(v);
                      clearField('repeat');
                    }}
                    onBlur={() => {
                      if (repeat.length > 0 && next !== repeat) {
                        setFieldErrors((prev) => ({ ...prev, repeat: t('auth.error.passwordMismatch') }));
                      }
                    }}
                  >
                    <RuleMarks rules={passwordRules} />
                  </FormField>
                  {creds.hasPassword && <small class="dim">{t('auth.account.endsOthers')}</small>}
                  <FormErrorBanner error={formError} testId="account-error" />
                  <div class="mmo-account-actions">
                    <button type="button" class="link" onClick={() => open('')} disabled={busy}>
                      {t('auth.account.cancel')}
                    </button>
                    <button type="submit" class="btn primary" disabled={busy}>
                      {t('auth.account.save')}
                    </button>
                  </div>
                </form>
              )}
            </>
          )}
          {notice && !formError && (
            <p class="dim" role="status" data-testid="account-notice">
              {notice}
            </p>
          )}
          {!editing && <FormErrorBanner error={formError} testId="account-error" />}
        </div>
      </div>
    </div>
  );
}
