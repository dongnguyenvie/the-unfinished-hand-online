// Shared pencil form field, inline error, live rule marks, and form-level error banner (mmo-sign-in,
// mmo-account-panel, mmo-title).
import type { ComponentChildren } from 'preact';
import { useId, useLayoutEffect } from 'preact/hooks';

export interface FieldRule {
  label: string;
  met: boolean;
}

export interface FormFieldProps {
  label: string;
  type?: string;
  name: string;
  autocomplete?: string;
  inputMode?: 'numeric' | 'email' | 'text';
  enterKeyHint?: 'next' | 'done' | 'go' | 'send';
  maxLength?: number;
  placeholder?: string;
  value: string;
  busy?: boolean;
  error?: string;
  errorTestId?: string;
  class?: string;
  togglePassword?: {
    shown: boolean;
    showLabel: string;
    hideLabel: string;
    onToggle(): void;
  };
  onInput(v: string): void;
  onBlur?(): void;
  children?: ComponentChildren;
}

/** Small exclamation icon in a circle so red is never the only sign of an error. */
export function ErrorIcon() {
  return (
    <svg class="mmo-err-ico" viewBox="0 0 16 16" aria-hidden="true" focusable="false">
      <circle cx="8" cy="8" r="6.5" fill="none" stroke="currentColor" stroke-width="1.5" />
      <path d="M8 4.4v4.4" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" />
      <circle cx="8" cy="11.4" r="0.9" fill="currentColor" />
    </svg>
  );
}

function EyeIcon({ open }: { open: boolean }) {
  return (
    <svg viewBox="0 0 20 20" aria-hidden="true" focusable="false">
      <path
        d="M2.2 10s3-5.2 7.8-5.2S17.8 10 17.8 10s-3 5.2-7.8 5.2S2.2 10 2.2 10z"
        fill="none"
        stroke="currentColor"
        stroke-width="1.6"
        stroke-linejoin="round"
      />
      <circle cx="10" cy="10" r="2.3" fill="none" stroke="currentColor" stroke-width="1.6" />
      {!open && <path d="M3.5 16.5L16.5 3.5" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" />}
    </svg>
  );
}

/** Focuses the next enabled input in the same form on Enter when `enterKeyHint === 'next'`. */
function handleEnterNext(e: KeyboardEvent, enterKeyHint?: string): void {
  if (enterKeyHint !== 'next' || e.key !== 'Enter' || e.isComposing) return;
  const current = e.currentTarget as HTMLInputElement | null;
  const form = current?.form;
  if (!current || !form) return;
  const inputs = [...form.querySelectorAll<HTMLInputElement>('input:not([type="hidden"]):not(:disabled)')].filter(
    (el) => el.offsetParent !== null,
  );
  const idx = inputs.indexOf(current);
  if (idx >= 0 && idx < inputs.length - 1) {
    const next = inputs[idx + 1];
    if (!next) return;
    e.preventDefault();
    next.focus();
    next.scrollIntoView({ block: 'nearest' });
  }
}

/** Focuses and scrolls into view the first invalid input inside `container`. */
export function focusFirstInvalid(container: HTMLElement | null): void {
  if (!container) return;
  const first = container.querySelector<HTMLInputElement>('input[aria-invalid="true"]:not(:disabled)');
  if (!first) return;
  first.focus({ preventScroll: true });
  first.scrollIntoView({ block: 'center', behavior: 'smooth' });
}

/** Focuses and scrolls to the first invalid input after a failed submit once the form is no longer busy. */
export function useFocusFirstInvalid(
  containerRef: { current: HTMLElement | null },
  focusTick: number,
  busy: boolean,
): void {
  useLayoutEffect(() => {
    if (focusTick > 0 && !busy) focusFirstInvalid(containerRef.current);
  }, [focusTick, busy]);
}

/** A labelled field with inline error, optional password visibility button, and optional live rule marks. */
export function FormField(props: FormFieldProps) {
  const uid = useId();
  const inputId = `${uid}-in`;
  const errorId = `${uid}-err`;
  const rulesId = `${uid}-rules`;
  const hasError = Boolean(props.error);
  const hasRules = Boolean(props.children);
  const describedBy = hasError ? errorId : hasRules ? rulesId : undefined;
  const toggle = props.togglePassword;

  return (
    <div class={`mmo-field${props.class ? ` ${props.class}` : ''}${hasError ? ' is-invalid' : ''}`}>
      <label for={inputId}>{props.label}</label>
      <div class={`mmo-input-wrap${toggle ? ' has-toggle' : ''}`}>
        <input
          id={inputId}
          type={props.type ?? 'text'}
          name={props.name}
          autocomplete={props.autocomplete}
          inputMode={props.inputMode}
          enterKeyHint={props.enterKeyHint}
          maxLength={props.maxLength}
          placeholder={props.placeholder}
          autocapitalize="off"
          spellcheck={false}
          value={props.value}
          disabled={props.busy}
          aria-invalid={hasError ? 'true' : undefined}
          aria-describedby={describedBy}
          onInput={(e) => props.onInput(e.currentTarget.value)}
          onBlur={props.onBlur}
          onKeyDown={(e) => handleEnterNext(e, props.enterKeyHint)}
        />
        {toggle && (
          <button
            type="button"
            class="mmo-pw-toggle"
            aria-label={toggle.shown ? toggle.hideLabel : toggle.showLabel}
            aria-pressed={toggle.shown}
            disabled={props.busy}
            onClick={(e) => {
              e.preventDefault();
              toggle.onToggle();
            }}
          >
            <EyeIcon open={toggle.shown} />
          </button>
        )}
      </div>
      {(hasError || hasRules) && (
        <div class={`mmo-field-sub${hasRules ? ' has-rules' : ''}`}>
          {hasError ? (
            <p id={errorId} class="mmo-field-error" role="alert" data-testid={props.errorTestId}>
              <ErrorIcon />
              <span>{props.error}</span>
            </p>
          ) : (
            <div id={rulesId} class="mmo-field-rules">
              {props.children}
            </div>
          )}
        </div>
      )}
    </div>
  );
}

/** Small live rule marks under a field that turn into a check mark when met. */
export function RuleMarks({ rules }: { rules: readonly FieldRule[] }) {
  return (
    <ul class="mmo-rules">
      {rules.map((r) => (
        <li key={r.label} class={r.met ? 'met' : undefined}>
          <svg class="mmo-rule-ico" viewBox="0 0 14 14" aria-hidden="true" focusable="false">
            {r.met ? (
              <path
                d="M2.5 7.3L5.6 10.4L11.5 3.6"
                fill="none"
                stroke="currentColor"
                stroke-width="1.8"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
            ) : (
              <circle cx="7" cy="7" r="2.2" fill="none" stroke="currentColor" stroke-width="1.5" />
            )}
          </svg>
          <span>{r.label}</span>
        </li>
      ))}
    </ul>
  );
}

/** Form-level error box placed directly above the main submit button. */
export function FormErrorBanner({ error, testId }: { error: string; testId?: string }) {
  if (!error) return null;
  return (
    <div class="mmo-error-box" role="alert" data-testid={testId}>
      <ErrorIcon />
      <span>{error}</span>
    </div>
  );
}
