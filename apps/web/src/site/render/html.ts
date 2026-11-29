// Small string helpers for the build-time pages. Text from the locale tables may hold `*emphasis*`.

/** HTML-escapes text. */
export function esc(text: string | number): string {
  return String(text)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

/** Escapes `text` and turns `*words*` into `<em>words</em>`. */
export function prose(text: string): string {
  return esc(text).replace(/\*([^*]+)\*/g, '<em>$1</em>');
}

/** `{slot}`s of a locale line filled with already-escaped HTML. */
export function fill(line: string, slots: Readonly<Record<string, string | number>>): string {
  return line.replace(/\{(\w+)\}/g, (s, k: string) => (slots[k] === undefined ? s : String(slots[k])));
}

/** A number with thousands separators for the page's language. */
export function num(n: number, lang: string): string {
  return n.toLocaleString(lang === 'vi' ? 'vi-VN' : 'en-US');
}

/** Joins the truthy parts with newlines. */
export function lines(parts: readonly (string | false | null | undefined)[]): string {
  return parts.filter(Boolean).join('\n');
}
