// API failures as one readable line, for the MMO's REST calls (sign-in, characters, zones, social, economy).
import { t, type MessageKey } from '../../shared/i18n';

interface ProblemBody {
  code?: string;
  title?: string;
  detail?: string;
  errors?: { location?: string; message?: string }[];
  extra?: ProblemExtra;
}

/** The code-specific members of a problem (`retryAfterSeconds`, `attemptsLeft`...). */
export type ProblemExtra = Readonly<Record<string, unknown>>;

/** Form field an API refusal belongs to, when it is about one input rather than the whole form. */
export type ApiErrorField = 'username' | 'email' | 'password' | 'repeat' | 'code' | 'identifier' | 'currentPassword';

/** An API failure as one readable line, with the problem's code and extras to branch on (never parse the line). */
export class ApiError extends Error {
  readonly code?: string;
  readonly extra?: ProblemExtra;

  constructor(
    readonly status: number,
    message: string,
    readonly field?: ApiErrorField,
    problem?: { code?: string; extra?: ProblemExtra },
  ) {
    super(message);
    this.code = problem?.code;
    this.extra = problem?.extra;
  }
}

/** What was being asked of the API, as the message names it. */
export type ApiOp = 'signIn' | 'mmo' | 'zones';
const OP_NAMES: Record<ApiOp, MessageKey> = {
  signIn: 'error.what.signIn',
  mmo: 'error.what.mmo',
  zones: 'error.what.zones',
};

/** Reads a failed response into one line: the problem's detail (or field error), code and status. */
export async function apiError(res: Response, op: ApiOp): Promise<ApiError> {
  let p: ProblemBody | null = null;
  try {
    p = (await res.json()) as ProblemBody;
  } catch {
    // Not JSON (a proxy page): the status alone.
  }
  const problem = { code: p?.code, extra: p?.extra ?? undefined };
  const field = p?.errors?.[0]?.message;
  const why = (field ?? p?.detail ?? p?.title ?? res.statusText) || t('error.requestFailed');
  if (res.status === 404 && op === 'signIn') return new ApiError(404, t('error.signInDisabled'), undefined, problem);
  const what = t(OP_NAMES[op]);
  if (res.status === 429) return new ApiError(429, t('error.tooMany', { what }), undefined, problem);
  const code = p?.code ? ` (${p.code})` : '';
  const line = t('error.api', { what, why: `${why}${code}`, status: res.status });
  return new ApiError(res.status, line, undefined, problem);
}

/** Any thrown value as one line. */
export function errorLine(e: unknown): string {
  if (e instanceof ApiError) return e.message;
  if (e instanceof TypeError) return t('error.unreachable');
  return e instanceof Error ? e.message : String(e);
}

/** Basic shape check, like the API's: trimmed, lower case, `a@b`, at most 320 characters. */
export function normalizeEmail(raw: string): string | null {
  const e = raw.trim().toLowerCase();
  const at = e.indexOf('@');
  if (e.length > 320 || at < 1 || at === e.length - 1) return null;
  return e;
}
