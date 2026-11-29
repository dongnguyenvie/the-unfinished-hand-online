// Tutorial prompts (the reference's "first steps" plate). A quest stage names its hint cues in content
// (`play_cue`, content/quests); the prompt shows while the stage lasts, so a reload keeps it, until the player puts it
// away. The words are web UI text.
import { content } from '@repo/contract';

import type { MessageKey } from '../../shared/i18n';

/** Cue key → its line, and what of the HUD it points at. */
export const HINTS: Readonly<Record<string, { line: MessageKey; points?: string }>> = {
  wet_ink_intro: { line: 'quest.hint.talk' },
  hint_move: { line: 'quest.hint.move' },
  hint_camera: { line: 'quest.hint.camera' },
  hint_attack: { line: 'quest.hint.attack', points: '#hotbar .slot.s0' },
  hint_stash: { line: 'quest.hint.stash' },
  hint_skill_tree: { line: 'quest.hint.skillTree', points: '#menu button[data-menu="skills"]' },
  hint_stat_points: { line: 'quest.hint.statPoints', points: '#menu button[data-menu="character"]' },
  hint_bounty_board: { line: 'quest.hint.board' },
  hint_duel: { line: 'quest.hint.duel' },
  hint_ghostline: { line: 'quest.hint.ghostline' },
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
