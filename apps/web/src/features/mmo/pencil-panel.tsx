// The reference's sheet, tabs and picture, from procedural-rpg src/ui/components.tsx (MIT, THIRD_PARTY_NOTICES.md):
// the same markup and classes, so the vendored styles apply unchanged.
import type { ComponentChildren } from 'preact';
import { useLayoutEffect, useRef } from 'preact/hooks';

import { t } from '../../shared/i18n';
import { Btn } from './economy-ui';

export function Panel(props: {
  id: string;
  title: string;
  side?: 'left' | 'right';
  wide?: boolean;
  actions?: ComponentChildren;
  onClose(): void;
  children: ComponentChildren;
}) {
  return (
    <section
      class={`panel plate ${props.side ?? ''} ${props.wide ? 'wide' : ''} p-${props.id}`}
      role="dialog"
      aria-label={props.title}
      data-testid={`panel-${props.id}`}
    >
      <header>
        <h2>{props.title}</h2>
        <div class="head-actions">
          {props.actions}
          <Btn class="x" aria-label={t('social.close')} data-act="close" onClick={props.onClose}>
            ×
          </Btn>
        </div>
      </header>
      <div class="body">{props.children}</div>
    </section>
  );
}

export function Tabs<T extends string>(props: {
  tabs: readonly (readonly [T, string])[];
  value: T;
  label: string;
  onChange(tab: NoInfer<T>): void;
}) {
  return (
    <div class="tabs row" role="tablist" aria-label={props.label}>
      {props.tabs.map(([id, line]) => (
        <Btn
          key={id}
          role="tab"
          aria-selected={id === props.value}
          class={`tab ${id === props.value ? 'on' : ''}`}
          data-tab={id}
          onClick={() => props.onChange(id)}
        >
          {line}
        </Btn>
      ))}
    </div>
  );
}

/** A canvas picture painted at its shown size. */
export function Painting(props: { paint(px: number): HTMLCanvasElement; deps: string; class: string }) {
  const ref = useRef<HTMLCanvasElement>(null);
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    const px = Math.max(24, Math.round((el.clientWidth || 96) * Math.min(3, window.devicePixelRatio || 1)));
    const src = props.paint(px);
    if (el.width !== src.width) el.width = src.width;
    if (el.height !== src.height) el.height = src.height;
    const ctx = el.getContext('2d');
    ctx?.clearRect(0, 0, el.width, el.height);
    ctx?.drawImage(src, 0, 0);
  }, [props.deps]);
  return <canvas ref={ref} class={props.class} aria-hidden="true" />;
}
