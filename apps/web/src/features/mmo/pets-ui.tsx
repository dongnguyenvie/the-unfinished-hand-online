// The tamer's pet frames (docs/content/variety.md): each companion's name, bond level and life, the seconds until a
// fallen one is sketched again, and the Attack / Guard / Heel buttons. Pencil plate markup, like the party frames.
import { t } from '../../shared/i18n';
import { Btn } from './economy-ui';
import { PET_ORDER, type PetFrame, type Pets } from './pets';

/** Resolved once, so a re-render looks nothing up. */
const TEXT = {
  title: t('pets.title'),
  attack: t('pets.attack'),
  guard: t('pets.guard'),
  heel: t('pets.heel'),
  attackHint: t('pets.attackHint'),
  guardHint: t('pets.guardHint'),
  heelHint: t('pets.heelHint'),
  empty: t('pets.empty'),
  bond: t('pets.bond'),
  back: t('pets.back'),
};

function Frame({ f }: { f: PetFrame }) {
  const pet = f.pet.value;
  if (pet < 0) {
    return (
      <div class="mmo-member mmo-pet empty">
        <span class="who dim">{TEXT.empty}</span>
      </div>
    );
  }
  const back = f.back.value;
  const down = back > 0 || f.hp.value <= 0;
  return (
    <div class={`mmo-member mmo-pet ${down ? 'away' : ''}`} data-pet={pet}>
      <span class="who">
        <span>{f.name.value}</span>
        <span class="dim small">{down ? `${TEXT.back} ${back}s` : `${TEXT.bond} ${f.bond.value}`}</span>
      </span>
      <span class="bar hp">
        <i style={{ transform: `scaleX(${down ? 0 : f.hp.value})` }} />
      </span>
    </div>
  );
}

export function PetFrames({ p }: { p: Pets }) {
  const slots = p.slots.value;
  if (slots <= 0) return null;
  const order = p.order.value;
  const frames = p.frames.slice(0, slots);
  return (
    <section id="pets" class="plate" aria-label={TEXT.title}>
      {frames.map((f, i) => (
        <Frame key={i} f={f} />
      ))}
      <div class="mmo-actions mmo-pet-orders">
        <Btn
          class={`btn small ${order === PET_ORDER.attack ? 'on' : ''}`}
          data-order="attack"
          title={TEXT.attackHint}
          onClick={() => p.command(PET_ORDER.attack)}
        >
          {TEXT.attack}
        </Btn>
        <Btn
          class={`btn small ${order === PET_ORDER.guard ? 'on' : ''}`}
          data-order="guard"
          title={TEXT.guardHint}
          onClick={() => p.command(PET_ORDER.guard)}
        >
          {TEXT.guard}
        </Btn>
        <Btn
          class={`btn small ${order === PET_ORDER.heel ? 'on' : ''}`}
          data-order="heel"
          title={TEXT.heelHint}
          onClick={() => p.command(PET_ORDER.heel)}
        >
          {TEXT.heel}
        </Btn>
      </div>
    </section>
  );
}
