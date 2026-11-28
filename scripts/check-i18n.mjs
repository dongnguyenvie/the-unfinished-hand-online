#!/usr/bin/env node
// The web locale files (`pnpm check`, step `i18n`). TypeScript already rejects a key English lacks. This rejects an
// empty line and a translation whose `{slots}` differ from English, and warns about missing keys, which show in
// English. content/text is checked by rb_bin_content_gen.
import { en } from '../apps/web/src/shared/i18n/locales/en.ts';
import { vi } from '../apps/web/src/shared/i18n/locales/vi.ts';

const forms = (message) => (typeof message === 'string' ? [message] : Object.values(message));
const slots = (message) => [...new Set(forms(message).flatMap((l) => l.match(/\{\w+\}/g) ?? []))].sort().join();

let errors = 0;
for (const [lang, table] of Object.entries({ vi })) {
  const missing = Object.keys(en).filter((key) => table[key] === undefined);
  if (missing.length) {
    console.log(
      `check-i18n: warning: ${lang}.ts: ${missing.length} key(s) missing, using English: ${missing.join(' ')}`,
    );
  }
  for (const [key, message] of Object.entries(table)) {
    if (forms(message).some((l) => !l.trim())) {
      console.log(`check-i18n: ${lang}.ts: \`${key}\` is empty`);
      errors++;
    } else if (key in en && slots(message) !== slots(en[key])) {
      console.log(`check-i18n: ${lang}.ts: \`${key}\` must keep the {slots} of en.ts`);
      errors++;
    }
  }
}
process.exit(errors ? 1 : 0);
