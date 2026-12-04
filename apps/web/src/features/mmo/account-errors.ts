// The refusals of the sign-in, sign-up and account routes (docs/specs/mmo.md §3.1) as one localized line each. Any
// other answer falls back to `apiError`.
import { t } from '../../shared/i18n';
import { type AccountProblemExtra, resolveAccountProblem } from './account-error-map';
import { ApiError, apiError } from './api-error';

interface Problem {
  code?: string;
  extra?: AccountProblemExtra;
}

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
  const resolved = resolveAccountProblem(p?.code ?? '', p?.extra ?? {}, opts);
  if (!resolved) return apiError(res, 'signIn');
  return new ApiError(res.status, t(resolved.key, resolved.params), resolved.field);
}
