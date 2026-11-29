// The character screens' way to the hero preview (`hero-preview.ts`), which loads only when a character screen first
// opens, so that the sign-in card stays light. Calls made before it has loaded are kept and played when it arrives.
import type { PencilEntity, PencilView } from '@repo/renderer-three/pencil';

import type { HeroPreview, PreviewHero } from './hero-preview';

export type { PreviewHero } from './hero-preview';

/** What the title screens use: a stage element with a name plate inside, and the hero to stand on it. */
export interface HeroStage {
  attach(stage: HTMLElement, plate: HTMLElement): void;
  show(hero: PreviewHero): void;
  detach(stage: HTMLElement): void;
}

export interface HeroStageHost extends HeroStage {
  /** Once per title frame; true while the hero is shown (the title's own camera turn then rests). */
  frame(dt: number): boolean;
  dispose(): void;
}

export function heroStage(
  view: PencilView,
  entities: PencilEntity[],
  setFocus: (f: { x: number; z: number } | null) => void,
): HeroStageHost {
  let preview: HeroPreview | null = null;
  let loading = false;
  let disposed = false;
  let stage: HTMLElement | null = null;
  let plate: HTMLElement | null = null;
  let hero: PreviewHero | null = null;

  const load = (): void => {
    if (loading) return;
    loading = true;
    void import('./hero-preview').then(({ HeroPreview }) => {
      if (disposed) return;
      preview = new HeroPreview(view, entities, setFocus);
      if (stage && plate) preview.attach(stage, plate);
      if (hero) preview.show(hero);
    });
  };

  return {
    attach(s, p) {
      stage = s;
      plate = p;
      if (preview) preview.attach(s, p);
      else load();
    },
    show(h) {
      hero = h;
      preview?.show(h);
    },
    detach(s) {
      if (stage !== s) return;
      stage = null;
      plate = null;
      preview?.detach(s);
    },
    frame(dt) {
      if (!preview) return false;
      preview.frame(dt);
      return preview.showing;
    },
    dispose() {
      disposed = true;
      preview?.dispose();
      preview = null;
    },
  };
}
