// The classes page: every class from content/classes.json with its text, resource, weapons, first skills, ultimates
// and its whole skill tree (content/skills.json), and a picture of a geared hero of that class.
import { fillSkillParams } from '../../shared/skill-params.ts';
import type { BranchDef, ClassDef, SkillDef } from '../build/data.ts';
import { esc, fill, prose } from './html.ts';
import { type Ctx, pic } from './layout.ts';

/** Classes players cannot make yet (the hero creator's own rule): shown last, with a note. */
export const LOCKED_CLASSES = new Set(['cyborg']);

/** The skill tree's groups, in the order the tree shows them. */
export const CATEGORIES: SkillDef['category'][] = ['basic', 'core', 'defensive', 'mobility', 'mastery', 'ultimate'];

/** A weapon type's name: that of the first item base of the type (`bow` is the Shortbow). */
function typeName(c: Ctx, type: string): string {
  const base = c.data.itemBases.find((b) => b.type === type);
  return c.ct(`item_base.${base?.id ?? type}.name`);
}

function skillLine(c: Ctx, s: SkillDef): string {
  const desc = fillSkillParams(c.ct(`skill.${s.id}.desc`), s.params ?? {});
  return `<li><strong>${esc(c.ct(`skill.${s.id}.name`))}</strong> ${esc(desc)}</li>`;
}

/** Skills under their group's name, in the tree's order. */
function grouped(c: Ctx, skills: SkillDef[]): string {
  return CATEGORIES.map((cat) => {
    const group = skills.filter((s) => s.category === cat);
    if (!group.length) return '';
    return `<h4>${esc(c.ct(`cluster.${cat}.name`))}</h4><ul class="skills">${group.map((s) => skillLine(c, s)).join('')}</ul>`;
  }).join('');
}

/** A class's branches with their lines; nothing for a class without any. */
function branchList(c: Ctx, branches: BranchDef[]): string {
  if (!branches.length) return '';
  const rows = branches.map(
    (b) => `<li><strong>${esc(c.ct(`branch.${b.id}.name`))}</strong> ${esc(c.ct(`branch.${b.id}.line`))}</li>`,
  );
  return `<h3>${esc(c.s.classes.branches)}</h3>
    <p>${prose(c.s.classes.branchesNote)}</p>
    <ul class="skills">${rows.join('')}</ul>`;
}

function classCard(c: Ctx, cls: ClassDef): string {
  const t = c.s.classes;
  const name = c.ct(`class.${cls.id}.name`);
  const skills = c.data.skills.filter((s) => s.class === cls.id);
  const list = (ids: string[]): string => ids.map((id) => typeName(c, id)).join(', ') || t.none;
  const facts: [string, string][] = [
    [t.role, t.roles[cls.id as keyof typeof t.roles] ?? ''],
    [t.resource, c.ct(`class.${cls.id}.resource`)],
    [t.primary, c.ct(`stat.${cls.primary}.name`)],
    [t.weapons, list(cls.weapons)],
    [t.offhand, list(cls.offhands)],
    [t.starts, cls.start.map((id) => c.ct(`skill.${id}.name`)).join(', ')],
  ];
  const ultimates = skills.filter((s) => s.category === 'ultimate');
  const branches = c.data.branches.filter((b) => b.class === cls.id);
  const trunk = skills.filter((s) => !s.branch);
  const tree = branches.length
    ? [
        `<h3>${esc(t.trunk)}</h3>${grouped(c, trunk)}`,
        ...branches.map(
          (b) =>
            `<h3>${esc(c.ct(`branch.${b.id}.name`))}</h3>${grouped(
              c,
              skills.filter((s) => s.branch === b.id),
            )}`,
        ),
      ]
    : [grouped(c, trunk)];
  const locked = LOCKED_CLASSES.has(cls.id);
  return `<article class="plate class-card${locked ? ' locked' : ''}" id="${cls.id}" aria-labelledby="${cls.id}-name">
  <figure class="class-pic">${pic(c, `class-${cls.id}`, fill(c.s.alt.class, { name }))}</figure>
  <div class="class-text">
    <h2 id="${cls.id}-name">${esc(name)}</h2>
    <p class="tagline">${esc(c.ct(`class.${cls.id}.tagline`))}</p>
    ${locked ? `<p class="note">${prose(t.locked)}</p>` : ''}
    <p>${esc(c.ct(`class.${cls.id}.about`))}</p>
    <dl class="facts">${facts.map(([k, v]) => `<dt>${esc(k)}</dt><dd>${esc(v)}</dd>`).join('')}</dl>
    ${branchList(c, branches)}
    <h3>${esc(t.signature)}</h3>
    <ul class="skills">${ultimates.map((s) => skillLine(c, s)).join('')}</ul>
    <details class="tree">
      <summary>${esc(t.allSkills)} (${skills.length})</summary>
      ${tree.join('')}
    </details>
  </div>
</article>`;
}

export function classes(c: Ctx): string {
  const t = c.s.classes;
  const order = [...c.data.classes].sort((a, b) => Number(LOCKED_CLASSES.has(a.id)) - Number(LOCKED_CLASSES.has(b.id)));
  const jump = order.map((cls) => `<li><a href="#${cls.id}">${esc(c.ct(`class.${cls.id}.name`))}</a></li>`);
  return `<div class="wrap">
  <header class="page-head narrow">
    <h1>${esc(t.title)}</h1>
    <p class="lead">${prose(t.lead)}</p>
  </header>
  <nav class="jump" aria-label="${esc(t.title)}"><ul>${jump.join('')}</ul></nav>
  ${order.map((cls) => classCard(c, cls)).join('\n')}
</div>`;
}
