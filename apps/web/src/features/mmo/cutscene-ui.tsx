// The cutscene overlay: two paper bands, the line in a pencil plate, Next and Skip. It covers the screen, so a click
// anywhere passes the beat and nothing under it is pressed by accident.
import { content, story } from '@repo/contract';
import { useEffect } from 'preact/hooks';

import { t } from '../../shared/i18n';
import { Btn } from './economy-ui';
import type { Quests } from './quests';
import { fillSlots, npcName, text } from './story-text';

export function CutsceneOverlay({ q }: { q: Quests }) {
  const playing = q.cutscene.now.value;
  const on = !!playing;
  useEffect(() => {
    document.body.classList.toggle('cutscene', on);
    return () => document.body.classList.remove('cutscene');
  }, [on]);
  if (!playing) return null;
  const beat = story.CUES[playing.cue]?.[playing.index];
  if (!beat) return null;
  const total = story.CUES[playing.cue]?.length ?? 1;
  return (
    <section
      id="cutscene"
      aria-label={t('cutscene.label')}
      data-testid="cutscene"
      data-cue={content.CUE_KEYS[playing.cue] ?? ''}
      data-beat={playing.index}
      data-beats={total}
      onClick={() => q.cutscene.next()}
    >
      <div class="band top" />
      <div class="band bottom">
        <div class="plate words" role="status" aria-live="polite">
          {beat.speaker >= 0 && <div class="label">{npcName(q.content, beat.speaker)}</div>}
          <p data-testid="cutscene-line">{fillSlots(text(q.content, beat.text), q.slotsText())}</p>
          <div class="mmo-actions">
            {/* The click then reaches the overlay, whose `next` finds nothing playing. */}
            <Btn class="btn small" data-act="cutscene-skip" onClick={() => q.cutscene.skip()}>
              {t('cutscene.skip')}
            </Btn>
            {/* Next is the overlay's own click. */}
            <Btn class="btn small primary" data-act="cutscene-next" onClick={() => {}}>
              {t('cutscene.next')}
            </Btn>
          </div>
        </div>
      </div>
    </section>
  );
}
