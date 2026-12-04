// `pnpm --filter web test`: `resolveAccountProblem` field mapping (no DOM required).
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { type AccountProblemExtra, resolveAccountProblem } from '../src/features/mmo/account-error-map.ts';

test('resolveAccountProblem maps field-specific refusals to their field', () => {
  const cases: Array<[string, AccountProblemExtra, { currentPassword?: boolean }, string | undefined, string]> = [
    ['USERNAME_TAKEN', {}, {}, 'username', 'auth.error.usernameTaken'],
    ['INVALID_USERNAME', { reason: 'reserved' }, {}, 'username', 'auth.error.usernameReserved'],
    ['INVALID_USERNAME', { reason: 'blocked' }, {}, 'username', 'auth.error.usernameBlocked'],
    ['INVALID_EMAIL', {}, {}, 'email', 'auth.error.emailInvalid'],
    ['IDENTITY_IN_USE', {}, {}, 'email', 'auth.error.emailInUse'],
    ['WEAK_PASSWORD', { reason: 'common' }, {}, 'password', 'auth.error.passwordCommon'],
    ['OTP_INVALID', {}, {}, 'code', 'auth.error.codeWrong'],
    ['OTP_EXPIRED', {}, {}, 'code', 'auth.error.codeExpired'],
    ['OTP_LOCKED', {}, {}, 'code', 'auth.error.codeLocked'],
    ['INVALID_CREDENTIALS', {}, { currentPassword: true }, 'currentPassword', 'auth.error.currentPassword'],
    ['INVALID_CREDENTIALS', {}, {}, undefined, 'auth.error.credentials'],
    ['TOO_MANY_ATTEMPTS', { retryAfterSeconds: 90 }, {}, undefined, 'auth.error.locked'],
    ['TEMPORARILY_UNAVAILABLE', {}, {}, undefined, 'auth.error.busy'],
  ];
  for (const [code, extra, opts, expectedField, expectedKey] of cases) {
    const resolved = resolveAccountProblem(code, extra, opts);
    assert.ok(resolved, `expected resolution for ${code}`);
    assert.equal(resolved.field, expectedField, `code=${code}`);
    assert.equal(resolved.key, expectedKey, `code=${code}`);
  }
  assert.equal(resolveAccountProblem('UNKNOWN_CODE'), null);
});
