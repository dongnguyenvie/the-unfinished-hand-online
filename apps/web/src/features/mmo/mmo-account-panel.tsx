// The Account panel, opened from Settings when signed in (docs/specs/mmo.md §3.1): the username, the email that
// recovers the account (added or changed with a code) and the password (added, or changed with the current one).
import { useEffect, useState } from 'preact/hooks';

import { lang, t } from '../../shared/i18n';
import { errorLine, normalizeEmail } from './api-error';
import type { MemberCredentials, MmoAuth } from './mmo-auth';
import { newPasswordProblem } from './mmo-sign-in';

export interface AccountPanelProps {
  auth: MmoAuth;
  onClose(): void;
}

type Editing = '' | 'email' | 'emailCode' | 'password';

export function AccountPanel({ auth, onClose }: AccountPanelProps) {
  const [creds, setCreds] = useState<MemberCredentials | null>(null);
  const [editing, setEditing] = useState<Editing>('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const [email, setEmail] = useState('');
  const [code, setCode] = useState('');
  const [current, setCurrent] = useState('');
  const [next, setNext] = useState('');
  const [repeat, setRepeat] = useState('');

  const load = async (): Promise<void> => {
    try {
      setCreds(await auth.myCredentials());
    } catch (e) {
      setError(errorLine(e));
    }
  };
  useEffect(() => {
    void load();
  }, []);

  const open = (what: Editing): void => {
    setEditing(what);
    setError('');
    setNotice('');
    setCode('');
    setCurrent('');
    setNext('');
    setRepeat('');
  };

  const run = (work: () => Promise<void>) => async (e: Event) => {
    e.preventDefault();
    if (busy) return;
    setBusy(true);
    setError('');
    try {
      await work();
    } catch (err) {
      setError(errorLine(err));
    } finally {
      setBusy(false);
    }
  };

  const sendEmailCode = run(async () => {
    const addr = normalizeEmail(email);
    if (!addr) {
      setError(t('auth.error.emailInvalid'));
      return;
    }
    await auth.requestEmailChange(addr, lang);
    setEditing('emailCode');
    setNotice(t('mmo.otp.sent', { email: addr }));
  });

  const confirmEmail = run(async () => {
    if (!code.trim()) {
      setError(t('mmo.otp.invalid'));
      return;
    }
    await auth.confirmEmailChange(code.trim());
    open('');
    setNotice(t('auth.account.emailSaved'));
    await load();
  });

  const savePassword = run(async () => {
    const had = creds?.hasPassword ?? false;
    if (had && !current) {
      setError(t('auth.error.currentPassword'));
      return;
    }
    const problem = newPasswordProblem(next, repeat);
    if (problem) {
      setError(problem);
      return;
    }
    await auth.setPassword(had ? current : null, next);
    open('');
    setNotice(had ? t('auth.account.passwordChanged') : t('auth.account.passwordAdded'));
    await load();
  });

  const input = (
    label: string,
    value: string,
    set: (v: string) => void,
    opts: { type?: string; name: string; autocomplete: string; inputMode?: 'numeric' | 'email' },
  ) => (
    <label class="mmo-field">
      <span>{label}</span>
      <input
        type={opts.type ?? 'text'}
        name={opts.name}
        autocomplete={opts.autocomplete}
        inputMode={opts.inputMode}
        autocapitalize="off"
        spellcheck={false}
        maxLength={opts.type === 'password' ? 256 : 320}
        value={value}
        disabled={busy}
        onInput={(e) => set(e.currentTarget.value)}
      />
    </label>
  );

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
            <p class="dim">{error ? '' : t('auth.account.loading')}</p>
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
                  {!creds.recoveryEmail && <small class="mmo-auth-warn">{t('auth.account.noRecovery')}</small>}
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
                <form class="mmo-account-form" onSubmit={sendEmailCode}>
                  {input(t('auth.field.email'), email, setEmail, {
                    type: 'email',
                    name: 'email',
                    autocomplete: 'email',
                    inputMode: 'email',
                  })}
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
                <form class="mmo-account-form" onSubmit={confirmEmail}>
                  {input(t('mmo.otp.codeLabel'), code, setCode, {
                    name: 'otp',
                    autocomplete: 'one-time-code',
                    inputMode: 'numeric',
                  })}
                  <small class="dim" data-testid="auth-spam-hint">
                    {t('mmo.otp.spamHint')}
                  </small>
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
                <form class="mmo-account-form" onSubmit={savePassword}>
                  {creds.hasPassword &&
                    input(t('auth.field.currentPassword'), current, setCurrent, {
                      type: 'password',
                      name: 'current-password',
                      autocomplete: 'current-password',
                    })}
                  {input(t('auth.field.newPassword'), next, setNext, {
                    type: 'password',
                    name: 'new-password',
                    autocomplete: 'new-password',
                  })}
                  {input(t('auth.field.repeat'), repeat, setRepeat, {
                    type: 'password',
                    name: 'repeat-password',
                    autocomplete: 'new-password',
                  })}
                  {creds.hasPassword && <small class="dim">{t('auth.account.endsOthers')}</small>}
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
          {notice && !error && (
            <p class="dim" role="status" data-testid="account-notice">
              {notice}
            </p>
          )}
          {error && (
            <p class="mmo-error" role="alert" data-testid="account-error">
              {error}
            </p>
          )}
        </div>
      </div>
    </div>
  );
}
