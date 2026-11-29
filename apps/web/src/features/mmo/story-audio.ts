// Story sounds that come from the UI's state, not from a zone event (docs/audio.md): a sting when a cutscene opens, at
// each beat and when it closes, and a few syllables for each new line of dialogue.
import { effect, type ReadonlySignal } from '@preact/signals';

import { gameAudio } from '../../shared/audio';
import type { Quests } from './quests';

export function installStorySounds(quests: ReadonlySignal<Quests | null>): void {
  let cue = -1;
  let beat = -1;
  effect(() => {
    const playing = quests.value?.cutscene.now.value ?? null;
    const nextCue = playing?.cue ?? -1;
    const nextBeat = playing?.index ?? -1;
    if (nextCue === cue && nextBeat === beat) return;
    if (nextCue < 0) gameAudio.play('cutscene:end');
    else gameAudio.play(nextCue === cue ? 'cutscene:beat' : 'cutscene:start');
    cue = nextCue;
    beat = nextBeat;
  });

  let line = -1;
  const speaker = { pitch: 1 };
  effect(() => {
    const talk = quests.value?.talk.value;
    const node = talk?.node;
    const next = node ? (node.dialogue << 8) | node.node : -1;
    if (next === line) return;
    line = next;
    if (!talk || !node) return;
    // Each of the town folk has a voice of their own, from low to high.
    speaker.pitch = 0.75 + (Math.max(0, talk.npc) % 9) * 0.09;
    gameAudio.play('dialog:blip', speaker);
  });
}
