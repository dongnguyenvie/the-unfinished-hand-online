// Every icon of the Tamer's branches, a file a branch (docs/content/skill-effects.md §4.11).
import { BEAST_ICONS } from './tamer-beast-icons';
import { LASH_ICONS } from './tamer-lash-icons';
import { PACK_ICONS } from './tamer-pack-icons';

export const TAMER_ICONS: Record<string, (c: string) => string> = { ...PACK_ICONS, ...BEAST_ICONS, ...LASH_ICONS };

/** The pencil each branch's icon (`branch_<key>`) is filled with. */
export const TAMER_BRANCH_COLORS: Record<string, string> = {
  branch_pack: '#5a8c22',
  branch_great_beast: '#d99417',
  branch_lead_lash: '#b84d17',
};
