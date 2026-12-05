// `pnpm --filter web test`: a refusal is told apart by the problem's code on `ApiError`, never by its localized line
// (features/mmo/{api-error,account-errors,social-api,economy-api}.ts). Vite loads the TypeScript.
import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';

import { createServer, type ViteDevServer } from 'vite';

type Errors = typeof import('../src/features/mmo/api-error.ts');
type Account = typeof import('../src/features/mmo/account-errors.ts');
type Social = typeof import('../src/features/mmo/social-api.ts');
type Economy = typeof import('../src/features/mmo/economy-api.ts');
type I18n = typeof import('../src/shared/i18n');

let server: ViteDevServer;
let errors: Errors;
let account: Account;
let social: Social;
let economy: Economy;
let i18n: I18n;

before(async () => {
  // The language reads the page's address.
  Object.assign(globalThis, {
    location: new URL('http://localhost/play/?lang=en'),
    document: { documentElement: {} },
  });
  server = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    logLevel: 'error',
    server: { middlewareMode: true, hmr: false },
    appType: 'custom',
    optimizeDeps: { noDiscovery: true, include: [] },
  });
  errors = (await server.ssrLoadModule('/src/features/mmo/api-error.ts')) as Errors;
  account = (await server.ssrLoadModule('/src/features/mmo/account-errors.ts')) as Account;
  social = (await server.ssrLoadModule('/src/features/mmo/social-api.ts')) as Social;
  economy = (await server.ssrLoadModule('/src/features/mmo/economy-api.ts')) as Economy;
  i18n = (await server.ssrLoadModule('/src/shared/i18n/index.ts')) as I18n;
});

after(() => server.close());

const refusal = (status: number, body: object): Response => new Response(JSON.stringify(body), { status });

test('apiError keeps the code and extras beside the line', async () => {
  const e = await errors.apiError(refusal(409, { code: 'PARTY_FULL', extra: { size: 4 } }), 'mmo');
  assert.equal(e.code, 'PARTY_FULL');
  assert.deepEqual(e.extra, { size: 4 });
  assert.match(e.message, /\(PARTY_FULL\)/);
  const limited = await errors.apiError(refusal(429, { code: 'RATE_LIMITED' }), 'mmo');
  assert.equal(limited.code, 'RATE_LIMITED');
  const page = await errors.apiError(new Response('<html>', { status: 502 }), 'mmo');
  assert.equal(page.code, undefined);
});

test('social and economy refusals are worded by code, whatever the line says', () => {
  const bare = (code: string) => new errors.ApiError(409, 'a line without the code', undefined, { code });
  assert.equal(social.socialErrorLine(bare('PARTY_FULL')), i18n.t('social.error.partyFull'));
  assert.equal(social.socialErrorLine(bare('INSUFFICIENT_GOLD')), i18n.t('social.error.gold'));
  assert.equal(economy.economyErrorLine(bare('INVALID_REALM')), i18n.t('economy.error.realm'));
  assert.equal(economy.economyErrorLine(bare('VALIDATION')), i18n.t('economy.error.filter'));
  assert.equal(social.socialErrorLine(bare('SOMETHING_ELSE')), 'a line without the code');
  assert.equal(economy.economyErrorLine(new errors.ApiError(500, 'quoted (VALIDATION)')), 'quoted (VALIDATION)');
});

test('accountError words a known code and passes any other refusal through', async () => {
  const taken = await account.accountError(refusal(409, { code: 'USERNAME_TAKEN' }));
  assert.equal(taken.message, i18n.t('auth.error.usernameTaken'));
  assert.equal(taken.field, 'username');
  assert.equal(taken.code, 'USERNAME_TAKEN');
  const locked = await account.accountError(
    refusal(429, { code: 'TOO_MANY_ATTEMPTS', extra: { retryAfterSeconds: 90 } }),
  );
  assert.equal(locked.message, i18n.t('auth.error.locked', { minutes: 2 }));
  assert.deepEqual(locked.extra, { retryAfterSeconds: 90 });
  const other = await account.accountError(refusal(409, { code: 'UNKNOWN_CODE', detail: 'no' }));
  assert.equal(other.code, 'UNKNOWN_CODE');
  assert.match(other.message, /no \(UNKNOWN_CODE\)/);
});
