// Tutorial prompts (the reference's "first steps" plate). A quest stage names its hint cues in content
// (`play_cue`, content/quests); the prompt shows while the stage lasts, so a reload keeps it, until the player puts it
// away. The words are web UI text.
import { content } from '@repo/contract';

import type { MessageKey } from '../../shared/i18n';

/**
 * Cue key → its line, and what of the HUD it points at; `touch` and `touchPoints` stand in for them in touch mode
 * (client.md §9.5), where there is no mouse and no key to name. `locked` and `touchLocked` replace the lines while the
 * camera view keeps north up (client.md §9.7), when a drag no longer turns it.
 */
export const HINTS: Readonly<
  Record<
    string,
    {
      line: MessageKey;
      points?: string;
      touch: MessageKey;
      touchPoints?: string;
      locked?: MessageKey;
      touchLocked?: MessageKey;
    }
  >
> = {
  wet_ink_intro: { line: 'quest.hint.talk', touch: 'quest.hint.touch.talk' },
  hint_move: { line: 'quest.hint.move', touch: 'quest.hint.touch.move' },
  hint_camera: {
    line: 'quest.hint.camera',
    touch: 'quest.hint.touch.camera',
    locked: 'quest.hint.cameraLocked',
    touchLocked: 'quest.hint.touch.cameraLocked',
  },
  hint_attack: {
    line: 'quest.hint.attack',
    points: '#hotbar .slot.s0',
    touch: 'quest.hint.touch.attack',
    touchPoints: '#hotbar .slot.act',
  },
  hint_stash: { line: 'quest.hint.stash', touch: 'quest.hint.touch.stash' },
  hint_skill_tree: {
    line: 'quest.hint.skillTree',
    points: '#menu button[data-menu="skills"]',
    touch: 'quest.hint.touch.skillTree',
    touchPoints: '#menu button[data-menu="skills"]',
  },
  hint_stat_points: {
    line: 'quest.hint.statPoints',
    points: '#menu button[data-menu="character"]',
    touch: 'quest.hint.touch.statPoints',
    touchPoints: '#menu button[data-menu="character"]',
  },
  hint_bounty_board: { line: 'quest.hint.board', touch: 'quest.hint.touch.board' },
  hint_duel: { line: 'quest.hint.duel', touch: 'quest.hint.touch.duel' },
  hint_ghostline: { line: 'quest.hint.ghostline', touch: 'quest.hint.touch.ghostline' },
};

export const cueKey = (id: number): string => content.CUE_KEYS[id] ?? '';

/** The hints the player has put away, per character. */
export class SeenHints {
  private readonly seen: Set<string>;
  private readonly key: string;

  constructor(characterId: string) {
    this.key = `mmo.hints.${characterId}`;
    this.seen = new Set(read(this.key));
  }

  has(id: string): boolean {
    return this.seen.has(id);
  }

  add(id: string): void {
    this.seen.add(id);
    try {
      localStorage.setItem(this.key, JSON.stringify([...this.seen]));
    } catch {
      // Storage is off: the hint stays away until the page reloads.
    }
  }
}

function read(key: string): string[] {
  try {
    const v: unknown = JSON.parse(localStorage.getItem(key) ?? '[]');
    return Array.isArray(v) ? v.filter((x): x is string => typeof x === 'string') : [];
  } catch {
    return [];
  }
}
