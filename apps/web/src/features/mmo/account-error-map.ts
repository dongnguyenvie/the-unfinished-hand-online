// Pure mapping from account API error codes to i18n message keys and form fields (docs/specs/mmo.md §3.1).
import type { MessageKey } from '../../shared/i18n';
import type { ApiErrorField } from './api-error';

export interface AccountProblemExtra {
  reason?: string;
  retryAfterSeconds?: number;
  attemptsLeft?: number;
}

export interface ResolvedAccountError {
  key: MessageKey;
  field?: ApiErrorField;
  params?: Record<string, string | number>;
}

const BY_CODE: Record<string, { key: MessageKey; field?: ApiErrorField }> = {
  INVALID_CREDENTIALS: { key: 'auth.error.credentials' },
  USERNAME_TAKEN: { key: 'auth.error.usernameTaken', field: 'username' },
  INVALID_EMAIL: { key: 'auth.error.emailInvalid', field: 'email' },
  IDENTITY_IN_USE: { key: 'auth.error.emailInUse', field: 'email' },
  OTP_INVALID: { key: 'auth.error.codeWrong', field: 'code' },
  OTP_EXPIRED: { key: 'auth.error.codeExpired', field: 'code' },
  OTP_LOCKED: { key: 'auth.error.codeLocked', field: 'code' },
  TEMPORARILY_UNAVAILABLE: { key: 'auth.error.busy' },
};

const WEAK: Record<string, MessageKey> = {
  too_short: 'auth.error.passwordShort',
  too_long: 'auth.error.passwordLong',
  common: 'auth.error.passwordCommon',
  personal: 'auth.error.passwordPersonal',
};

const USERNAME: Record<string, MessageKey> = {
  shape: 'auth.error.usernameShape',
  reserved: 'auth.error.usernameReserved',
  blocked: 'auth.error.usernameBlocked',
};

/** Whole minutes of a wait, at least 1. */
const minutes = (seconds: number | undefined): number => Math.max(1, Math.ceil((seconds ?? 60) / 60));

/** Resolves an account API problem code into its localized message key, target field, and format parameters. */
export function resolveAccountProblem(
  code: string,
  extra: AccountProblemExtra = {},
  opts: { currentPassword?: boolean } = {},
): ResolvedAccountError | null {
  if (code === 'WEAK_PASSWORD') {
    return { key: WEAK[extra.reason ?? ''] ?? 'auth.error.passwordCommon', field: 'password' };
  }
  if (code === 'INVALID_USERNAME') {
    return { key: USERNAME[extra.reason ?? ''] ?? 'auth.error.usernameShape', field: 'username' };
  }
  if (code === 'INVALID_CREDENTIALS' && opts.currentPassword) {
    return { key: 'auth.error.currentPassword', field: 'currentPassword' };
  }
  if (code === 'TOO_MANY_ATTEMPTS') {
    return { key: 'auth.error.locked', params: { minutes: minutes(extra.retryAfterSeconds) } };
  }
  if (code === 'OTP_COOLDOWN') {
    return { key: 'auth.error.codeCooldown', params: { seconds: extra.retryAfterSeconds ?? 60 } };
  }
  if (code === 'RATE_LIMITED') {
    return { key: 'auth.error.rateLimited', params: { minutes: minutes(extra.retryAfterSeconds) } };
  }
  const mapped = BY_CODE[code];
  return mapped ? { key: mapped.key, field: mapped.field } : null;
}
