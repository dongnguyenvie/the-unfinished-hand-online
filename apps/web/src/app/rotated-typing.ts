// Rotated mode's composer (client.md §9.5, "Rotated mode"). The phone's keyboard does not turn with the frame: it
// opens upright along the screen's bottom, across the sideways game, and the frame's chat field (turned with it) is
// not readable there. So while the chat field in the frame has the focus, the host lays an upright composer right
// above the keyboard (the visual viewport's bottom): the channel, the text being typed with its caret, a Send button
// and a button that hides the keyboard, and over them the last two lines of the chat. The field in the frame keeps the
// focus and every keystroke, so the keyboard's suggestions, Vietnamese input and the Return key work as they do
// anywhere; the Send button submits the frame's own form (the same send path as the Return key). Any other text field
// in the frame shows its label and text only (never a password). A tap in the game, outside the chat, hides the
// keyboard. It runs on events (focus, `input`, selection, the chat log's new lines, the visual viewport), never per frame.
import { t } from '../shared/i18n';
import { currentKeyboardBox, watchVisualViewport } from '../shared/keyboard-viewport';

/** How many of the chat's last lines show over the field. */
const LINES = 2;

/** The host's CSS for the composer (one string, added with the rest of the host's). */
export const TYPING_CSS = `
#rot-type{position:fixed;left:0;right:0;top:0;z-index:2;display:none;box-sizing:border-box;
  padding:6px max(10px,env(safe-area-inset-right,0px)) 0 max(10px,env(safe-area-inset-left,0px));
  border-top:1.5px solid #8a6a48;border-radius:14px 14px 0 0;background:#f3ecdc;color:#4a2e18;
  font:16px/1.3 system-ui,sans-serif;box-shadow:0 -2px 0 rgba(98,60,30,.18);touch-action:manipulation}
#rot-type.on{display:block}
#rot-type .rot-lines{display:flex;flex-direction:column;gap:2px;padding-bottom:6px;overflow:hidden}
#rot-type .rot-lines:empty{display:none}
#rot-type .rot-lines p{margin:0;overflow:hidden;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;
  overflow-wrap:anywhere}
#rot-type .rot-row{display:flex;align-items:stretch;gap:6px;padding-bottom:6px}
#rot-type .rot-to{flex:none;align-self:center;max-width:7em;overflow:hidden;white-space:nowrap;text-overflow:ellipsis;
  padding:2px 8px;border:1.4px solid #8a6a48;border-radius:10px;font-size:14px}
#rot-type .rot-to[hidden]{display:none}
#rot-type .rot-field{flex:1 1 auto;min-width:0;min-height:44px;box-sizing:border-box;display:flex;
  flex-direction:column-reverse;justify-content:flex-start;overflow:hidden;max-height:4.2em;padding:8px 10px;
  border:1.5px solid #4a2e18;border-radius:12px;background:#fffaf0}
#rot-type .rot-label{font-size:12px;opacity:.7}
#rot-type .rot-text{white-space:pre-wrap;overflow-wrap:anywhere}
#rot-type .rot-text.empty{opacity:.5}
#rot-type .rot-caret{display:inline-block;width:1.5px;height:1.1em;margin-left:1px;vertical-align:text-bottom;
  background:#d64634;animation:rot-blink 1s steps(1) infinite}
@keyframes rot-blink{50%{opacity:0}}
#rot-type button{flex:none;min-width:44px;min-height:44px;padding:0 12px;border:1.5px solid #4a2e18;border-radius:12px;
  background:#f3ecdc;color:inherit;font:600 16px/1 system-ui,sans-serif;touch-action:manipulation}
#rot-type button.rot-send{min-width:64px;background:#d64634;border-color:#8a2a1c;color:#fffaf0}
#rot-type button.rot-send.idle{background:#f3ecdc;border-color:#8a6a48;color:#4a2e18;opacity:.6}
#rot-type button.rot-hide{font-size:18px}
@media (prefers-reduced-motion:reduce){#rot-type .rot-caret{animation:none}}
`;

/** A field in the frame the player types into: a text input (not a password) or a text area. */
function typedField(el: EventTarget | null): HTMLInputElement | HTMLTextAreaElement | null {
  const view = (el as Node | null)?.ownerDocument?.defaultView;
  if (!view) return null;
  if (el instanceof view.HTMLTextAreaElement) return el;
  if (!(el instanceof view.HTMLInputElement)) return null;
  return /^(text|search|email|tel|url|number)$/.test(el.type) ? el : null;
}

function button(cls: string, text: string, label: string, onTap: () => void): HTMLButtonElement {
  const b = document.createElement('button');
  b.type = 'button';
  b.className = cls;
  b.textContent = text;
  b.setAttribute('aria-label', label);
  // The keyboard stays: a press on these must not take the focus from the field in the frame.
  b.addEventListener('pointerdown', (e) => e.preventDefault());
  b.addEventListener('mousedown', (e) => e.preventDefault());
  b.addEventListener('click', onTap);
  return b;
}

/** Submits a field's form the way the Return key does (the form's own `submit` handler sends). */
function submit(form: HTMLFormElement): void {
  if (typeof form.requestSubmit === 'function') form.requestSubmit();
  else form.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true }));
}

export function typingMirror(): { el: HTMLElement; watch: (doc: Document) => void } {
  const el = document.createElement('div');
  el.id = 'rot-type';
  el.dataset.testid = 'rotated-typing';
  const lines = document.createElement('div');
  lines.className = 'rot-lines';
  lines.setAttribute('aria-hidden', 'true');
  const row = document.createElement('div');
  row.className = 'rot-row';
  const to = document.createElement('span');
  to.className = 'rot-to';
  to.dataset.testid = 'rotated-typing-to';
  const box = document.createElement('div');
  box.className = 'rot-field';
  box.setAttribute('aria-hidden', 'true');
  const text = document.createElement('div');
  text.className = 'rot-text';
  const label = document.createElement('div');
  label.className = 'rot-label';
  // Column-reverse: the end of a long text stays in view; the label is the box's last child, drawn at the top.
  box.append(text, label);

  let field: HTMLInputElement | HTMLTextAreaElement | null = null;
  let log: MutationObserver | null = null;
  let unwatch: (() => void) | null = null;

  const send = button('rot-send', t('social.chat.send'), t('social.chat.send'), () => {
    if (field?.form && field.value.trim() !== '') submit(field.form);
    else if (field?.form && field.form.querySelector('.chat-share-pin.on')) submit(field.form);
  });
  send.dataset.testid = 'rotated-typing-send';
  const hide = button('rot-hide', '✕', t('touch.chat.hideKeyboard'), () => field?.blur());
  hide.dataset.testid = 'rotated-typing-hide';
  row.append(to, box, send, hide);
  el.append(lines, row);

  const place = (): void => {
    const b = currentKeyboardBox();
    const bottom = b.top + b.height;
    el.style.transform = `translateY(${Math.max(0, bottom - el.offsetHeight)}px)`;
  };

  const showText = (): void => {
    if (!field) return;
    const value = field.value;
    const empty = value === '';
    text.classList.toggle('empty', empty);
    text.replaceChildren();
    if (empty) text.append(field.placeholder || ' ');
    else text.append(value);
    const caret = document.createElement('span');
    caret.className = 'rot-caret';
    caret.setAttribute('aria-hidden', 'true');
    if (!empty) text.append(caret);
    send.classList.toggle('idle', empty && !field.form?.querySelector('.chat-share-pin.on'));
    place();
  };

  /** The channel a line typed now goes to: the 'all' tab's picker, else the open tab's name. */
  const channel = (f: HTMLInputElement | HTMLTextAreaElement): string => {
    const chat = f.closest('#chat');
    if (!chat) return '';
    const pick = chat.querySelector<HTMLSelectElement>('.chat-send-on');
    if (pick) return pick.selectedOptions[0]?.textContent?.trim() ?? '';
    return chat.querySelector('.mmo-tabs .btn.on')?.textContent?.trim() ?? '';
  };

  const showLines = (f: HTMLInputElement | HTMLTextAreaElement): void => {
    const source = f.closest('#chat')?.querySelector('#log');
    lines.replaceChildren();
    if (!source) return;
    const view = f.ownerDocument.defaultView;
    for (const p of Array.from(source.querySelectorAll('p')).slice(-LINES)) {
      const copy = p.cloneNode(true) as HTMLElement;
      copy.querySelector('time')?.remove();
      const line = document.createElement('p');
      line.textContent = (copy.textContent ?? '').replace(/\s+/g, ' ').trim();
      if (view) line.style.color = view.getComputedStyle(p).color;
      lines.append(line);
    }
  };

  const open = (f: HTMLInputElement | HTMLTextAreaElement): void => {
    field = f;
    const chat = f.id === 'chat-input';
    const name = channel(f);
    to.textContent = name;
    to.hidden = !chat || name === '';
    label.textContent = chat ? '' : (f.getAttribute('aria-label') ?? f.labels?.[0]?.textContent ?? '').trim();
    label.hidden = label.textContent === '';
    send.hidden = !chat;
    hide.hidden = false;
    lines.hidden = !chat;
    log?.disconnect();
    log = null;
    const source = chat ? f.closest('#chat')?.querySelector('#log') : null;
    if (source) {
      showLines(f);
      log = new MutationObserver(() => {
        if (!field) return;
        showLines(field);
        place();
      });
      log.observe(source, { childList: true });
    }
    el.classList.add('on');
    showText();
    unwatch ??= watchVisualViewport(place);
  };
  const close = (): void => {
    field = null;
    el.classList.remove('on');
    text.replaceChildren();
    lines.replaceChildren();
    log?.disconnect();
    log = null;
    unwatch?.();
    unwatch = null;
  };

  const watch = (doc: Document): void => {
    doc.addEventListener('focusin', (e) => {
      const f = typedField(e.target);
      if (f) open(f);
      else close();
    });
    doc.addEventListener('focusout', (e) => {
      if (e.target === field) close();
    });
    doc.addEventListener('input', (e) => {
      if (e.target === field) showText();
    });
    // A message sent clears the field without an `input` event; a channel pick changes the chip.
    doc.addEventListener('keyup', (e) => {
      if (e.target === field) showText();
    });
    doc.addEventListener('change', () => {
      if (field?.id === 'chat-input') {
        const name = channel(field);
        to.textContent = name;
        to.hidden = name === '';
      }
    });
    // The field's value is cleared by the app after a send, with no event of its own: look again after a submit.
    doc.addEventListener('submit', () => setTimeout(showText, 0));
    // A tap in the game, outside the chat, hides the keyboard.
    doc.addEventListener(
      'pointerdown',
      (e) => {
        if (field && !(e.target instanceof Element && e.target.closest('#chat'))) field.blur();
      },
      { capture: true, passive: true },
    );
    doc.defaultView?.addEventListener('pagehide', close);
  };
  return { el, watch };
}
