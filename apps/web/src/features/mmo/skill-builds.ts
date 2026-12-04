// The build archetypes of docs/content/classes.md, as tags on the skill tree. Only skills and key passives that
// exist in content are listed; the doc's skills still to be built are added with their content.
export interface Build {
  /** Text keys `skills.build.<id>.name` and `.play`. */
  id: string;
  /** Skill keys of content/skills.json. */
  skills: readonly string[];
  /** Key passive of content/key_passives.json. */
  key?: string;
}

export const BUILDS = [
  {
    id: 'return_blow',
    skills: ['bash', 'keep_door', 'ironhide', 'earthsplitter', 'charge', 'laststand'],
    key: 'unbroken',
  },
  { id: 'post', skills: ['bash', 'shieldwall', 'rally', 'keep_door', 'hauling', 'laststand'], key: 'unbroken' },
  {
    id: 'creditor',
    skills: ['debt_cut', 'call_in', 'reaping', 'ironhide', 'leap', 'page_ripper'],
    key: 'bloodrage',
  },
  {
    id: 'clean_sweep',
    skills: ['debt_cut', 'whirl', 'reaping', 'leap', 'hauling', 'page_ripper'],
    key: 'bloodrage',
  },
  {
    id: 'hearth_keeper',
    skills: ['cinderstroke', 'pyreline', 'hauling', 'ironhide', 'charge', 'avalanche'],
    key: 'cinderoath',
  },
  {
    id: 'firebrand',
    skills: ['cinderstroke', 'pyreline', 'take_fire', 'brand', 'cleave', 'avalanche'],
    key: 'cinderoath',
  },
  {
    id: 'shut_door',
    skills: ['cinderling', 'flamewreath', 'crackle_glaze', 'inkfall', 'vent', 'firestorm'],
    key: 'conflagration',
  },
  {
    id: 'coal_thrower',
    skills: ['cinderling', 'emberstep', 'emberbolt', 'galestep', 'vent', 'firestorm'],
    key: 'conflagration',
  },
  {
    id: 'temper',
    skills: ['frostshard', 'emberbolt', 'icelance', 'galestep', 'hammer_tap', 'deepfreeze'],
    key: 'shatter',
  },
  {
    id: 'rime_ruler',
    skills: ['frostshard', 'frost_rule', 'frostward', 'emberbolt', 'hammer_tap', 'deepfreeze'],
    key: 'shatter',
  },
  {
    id: 'closed_circuit',
    skills: ['spark', 'set_nib', 'back_to_nib', 'chainlightning', 'stormring', 'stormcall'],
    key: 'livingstorm',
  },
  {
    id: 'iron_pen',
    skills: ['spark', 'set_nib', 'ruled_bolt', 'galestep', 'emberbolt', 'stormcall'],
    key: 'livingstorm',
  },
  {
    id: 'circler',
    skills: ['quickshot', 'folded_arrow', 'run_wind', 'arrowfan', 'piercingshot', 'hundredarrows'],
    key: 'precision',
  },
  {
    id: 'one_breath',
    skills: ['quickshot', 'huntersmark', 'tumble', 'run_wind', 'longdraw', 'hawkseye'],
    key: 'precision',
  },
  {
    id: 'trapper',
    skills: ['thornshot', 'snaretrap', 'trip_cord', 'caltrops', 'tumble', 'dead_end'],
    key: 'venomous',
  },
  {
    id: 'poisoner',
    skills: ['thornshot', 'venomburst', 'rainofarrows', 'snaretrap', 'huntersmark', 'dead_end'],
    key: 'venomous',
  },
  {
    id: 'single_stitch',
    skills: ['twincut', 'thread_through', 'shadowfang', 'huntersmark', 'smokepouch', 'nightfall'],
    key: 'nightwalker',
  },
  {
    id: 'running_stitch',
    skills: ['twincut', 'grapple', 'thread_through', 'shadowfang', 'nightfall'],
    key: 'nightwalker',
  },
  { id: 'beam', skills: ['attentionbeam', 'regularize'] },
  { id: 'swarm', skills: ['droneswarm', 'overclock'] },
  { id: 'collapse', skills: ['singularity', 'gradientdescent'] },
  { id: 'brawler', skills: ['rocketfist', 'rollout'] },
  {
    id: 'hunt',
    skills: ['lash', 'sketch_finch', 'sketch_mastiff', 'fan_out', 'pounce', 'sic', 'crowded_margin'],
    key: 'pack_leader',
  },
  {
    id: 'brood',
    skills: ['lash', 'sketch_beetle', 'fan_out', 'bound', 'heel', 'crowded_margin'],
    key: 'pack_leader',
  },
  {
    id: 'shoulder',
    skills: ['lash', 'back_to_back', 'bold_strokes', 'redraw', 'sic', 'great_sketch'],
    key: 'great_beast',
  },
  {
    id: 'trading',
    skills: ['lash', 'ram', 'scamper', 'heel', 'back_to_back', 'great_sketch'],
    key: 'great_beast',
  },
  {
    id: 'drag_net',
    skills: ['lash', 'the_lead', 'reel_in', 'whipcrack', 'heel', 'the_string'],
    key: 'bonded_hand',
  },
  {
    id: 'set_upon',
    skills: ['lash', 'the_lead', 'set_them_on', 'sketch_moth', 'sic', 'the_string'],
    key: 'bonded_hand',
  },
  { id: 'hold_line', skills: ['inkflick', 'draft_sword', 'transpose', 'stet', 'first_draft'], key: 'pentimento' },
  { id: 'fast_drafts', skills: ['inkflick', 'draft_sword', 'draft_archer', 'blot', 'first_draft'], key: 'pentimento' },
  {
    id: 'one_paper',
    skills: ['nibstroke', 'rubric', 'circle', 'hand_back', 'strikethrough', 'redpen'],
    key: 'overwrite',
  },
  {
    id: 'whole_class',
    skills: ['nibstroke', 'circle', 'rubric', 'redline', 'strikethrough', 'redpen'],
    key: 'overwrite',
  },
  {
    id: 'clean_page',
    skills: ['inkflick', 'word_mending', 'stet_other', 'read_aloud', 'footnote', 'palimpsest'],
    key: 'scholiast',
  },
  {
    id: 'words_power',
    skills: ['inkflick', 'write_word', 'footnote', 'read_aloud', 'circle', 'palimpsest'],
    key: 'scholiast',
  },
] as const satisfies readonly Build[];

export type BuildId = (typeof BUILDS)[number]['id'];

/** The builds a skill or key passive (by content key) belongs to. */
export function buildsOf(kind: 'skill' | 'key', contentKey: string) {
  return BUILDS.filter((b: Build) =>
    kind === 'skill' ? b.skills.includes(contentKey) : b.key === contentKey,
  ) as (typeof BUILDS)[number][];
}
