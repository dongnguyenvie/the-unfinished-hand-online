// The refusals of the sign-in, sign-up and account routes (docs/specs/mmo.md §3.1) as one localized line each. Any
// other answer falls back to `apiError`.
import { t, type MessageKey } from '../../shared/i18n';
import { ApiError, apiError } from '../match/email-sign-in';

interface Problem {
  code?: string;
  extra?: { reason?: string; retryAfterSeconds?: number; attemptsLeft?: number };
}

const BY_CODE: Record<string, MessageKey> = {
  INVALID_CREDENTIALS: 'auth.error.credentials',
  USERNAME_TAKEN: 'auth.error.usernameTaken',
  INVALID_EMAIL: 'auth.error.emailInvalid',
  IDENTITY_IN_USE: 'auth.error.emailInUse',
  OTP_INVALID: 'auth.error.codeWrong',
  OTP_EXPIRED: 'auth.error.codeExpired',
  OTP_LOCKED: 'auth.error.codeLocked',
  TEMPORARILY_UNAVAILABLE: 'auth.error.busy',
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

/**
 * A failed auth response as an `ApiError` with a localized message. `currentPassword` says a 400
 * `INVALID_CREDENTIALS` is the wrong current password of a change.
 */
export async function accountError(res: Response, opts: { currentPassword?: boolean } = {}): Promise<ApiError> {
  let p: Problem | null = null;
  try {
    p = (await res.clone().json()) as Problem;
  } catch {
    // Not JSON
  }
  const code = p?.code ?? '';
  const extra = p?.extra ?? {};
  let key: MessageKey | undefined;
  let params: Record<string, string | number> | undefined;
  if (code === 'WEAK_PASSWORD') key = WEAK[extra.reason ?? ''] ?? 'auth.error.passwordCommon';
  else if (code === 'INVALID_USERNAME') key = USERNAME[extra.reason ?? ''] ?? 'auth.error.usernameShape';
  else if (code === 'INVALID_CREDENTIALS' && opts.currentPassword) key = 'auth.error.currentPassword';
  else if (code === 'TOO_MANY_ATTEMPTS') {
    key = 'auth.error.locked';
    params = { minutes: minutes(extra.retryAfterSeconds) };
  } else if (code === 'OTP_COOLDOWN') {
    key = 'auth.error.codeCooldown';
    params = { seconds: extra.retryAfterSeconds ?? 60 };
  } else if (code === 'RATE_LIMITED') {
    key = 'auth.error.rateLimited';
    params = { minutes: minutes(extra.retryAfterSeconds) };
  } else key = BY_CODE[code];
  if (!key) return apiError(res, 'signIn');
  return new ApiError(res.status, t(key, params));
}
