// The tamer's pet frames (docs/content/variety.md): each companion's name, bond level and life, the seconds until a
// fallen one is sketched again, and the Attack / Guard / Heel buttons. With the companion orders (mmo.md §15.17) the
// pack's stance, a pack of one life as one bar, and a great beast as the one frame. Pencil plate markup, like the
// party frames.
// Each button carries its word and a pencil icon: a mouse sees the words, a phone the icons in one strip (mmo.css,
// client.md §9.5), the word kept for screen readers.
import { t } from '../../shared/i18n';
import { Btn } from './economy-ui';
import { PET_ORDER, PET_STANCE, type PetFrame, type Pets } from './pets';

/** Resolved once, so a re-render looks nothing up. */
const TEXT = {
  title: t('pets.title'),
  attack: t('pets.attack'),
  guard: t('pets.guard'),
  heel: t('pets.heel'),
  town: t('pets.town'),
  attackHint: t('pets.attackHint'),
  guardHint: t('pets.guardHint'),
  heelHint: t('pets.heelHint'),
  townHint: t('pets.townHint'),
  empty: t('pets.empty'),
  bond: t('pets.bond'),
  back: t('pets.back'),
  selling: t('pets.selling'),
  out: t('pets.stance.out'),
  in: t('pets.stance.in'),
  pack: t('pets.pack'),
  packDown: t('pets.packDown'),
  took: t('pets.took'),
};

/** Stroke icons for the orders (24 u box), drawn in the pen colour. */
const ICON = {
  attack: 'M20 4 9.5 14.5M20 4h-4M20 4v4M6.5 12l5.5 5.5M8.5 15.5 4 20',
  guard: 'M12 3.5 19 6v5c0 4.4-2.9 7.8-7 9.5-4.1-1.7-7-5.1-7-9.5V6z',
  heel: 'M9 13.5 4.5 9 9 4.5M4.5 9h10a5.5 5.5 0 0 1 0 11H11',
  town: 'M6 9h12l-1 10H7zM9 9V7a3 3 0 0 1 6 0v2',
};

function Order({ order, on, path, word, hint, p }: OrderProps) {
  return (
    <Btn
      class={`btn small ${on ? 'on' : ''}`}
      data-order={order}
      title={hint}
      aria-pressed={on}
      onClick={() => p.command(PET_ORDER[order])}
    >
      <svg class="ico" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
        <path d={path} />
      </svg>
      <span class="word">{word}</span>
    </Btn>
  );
}

interface OrderProps {
  order: keyof typeof PET_ORDER;
  on: boolean;
  path: string;
  word: string;
  hint: string;
  p: Pets;
}

/** `took`: the wait is for a beast that fell in its owner's place. */
function Frame({ f, took = false }: { f: PetFrame; took?: boolean }) {
  const pet = f.pet.value;
  if (pet < 0) {
    return (
      <div class="mmo-member mmo-pet empty">
        <span class="who dim">{TEXT.empty}</span>
      </div>
    );
  }
  const back = f.back.value;
  const selling = back > 0 && f.hp.value > 0;
  const down = back > 0 || f.hp.value <= 0;
  return (
    <div class={`mmo-member mmo-pet ${down ? 'away' : ''} ${took && down ? 'pack took' : ''}`} data-pet={pet}>
      <span class="who">
        <span>{f.name.value}</span>
        <span class="dim small">
          {selling
            ? `${TEXT.selling} ${back}s`
            : down
              ? `${took ? `${TEXT.took} · ` : ''}${TEXT.back} ${back}s`
              : `${TEXT.bond} ${f.bond.value}`}
        </span>
      </span>
      <span class="bar hp">
        <i style={{ transform: `scaleX(${down && !selling ? 0 : f.hp.value})` }} />
      </span>
    </div>
  );
}

const selling = (f: PetFrame): boolean => f.back.value > 0 && f.hp.value > 0;

/** A roster that shares one life: one bar for all of them, and the wait once they fell. One in town keeps its own
 *  frame. */
function Pack({ frames, gone }: { frames: readonly PetFrame[]; gone: boolean }) {
  const names: string[] = [];
  let hp = 0;
  let back = 0;
  for (const f of frames) {
    if (f.pet.value < 0 || selling(f)) continue;
    names.push(f.name.value);
    hp = Math.max(hp, f.hp.value);
    back = Math.max(back, f.back.value);
  }
  const down = gone || (names.length > 0 && hp <= 0);
  return (
    <>
      {names.length > 0 ? (
        <div class={`mmo-member mmo-pet pack ${down ? 'away' : ''}`} data-pack={down ? 'down' : 'up'}>
          <span class="who">
            <span>{TEXT.pack}</span>
            <span class="dim small">
              {down && back > 0 ? `${TEXT.packDown} · ${TEXT.back} ${back}s` : names.join(' · ')}
            </span>
          </span>
          <span class="bar hp">
            <i style={{ transform: `scaleX(${down ? 0 : hp})` }} />
          </span>
        </div>
      ) : (
        <Frame f={frames[0] as PetFrame} />
      )}
      {frames.filter(selling).map((f, i) => (
        <Frame key={i} f={f} />
      ))}
    </>
  );
}

/** Fanned out or closed in, and about how long a closed-in pack can still be paid for. */
function Stance({ p }: { p: Pets }) {
  const stance = p.stance.value;
  if (stance === PET_STANCE.free) return null;
  const closed = stance === PET_STANCE.close;
  const hold = p.hold.value;
  return (
    <div class={`mmo-pet-stance ${closed ? 'in' : 'out'}`} role="status" data-testid="pet-stance" data-stance={stance}>
      <span>{closed ? TEXT.in : TEXT.out}</span>
      {closed && hold > 0 && <span>{`~${hold}s`}</span>}
    </div>
  );
}

export function PetFrames({ p }: { p: Pets }) {
  const slots = p.slots.value;
  if (slots <= 0) return null;
  const order = p.order.value;
  const frames = p.frames.slice(0, slots);
  const inTown = frames.some((f) => f.pet.value >= 0 && selling(f));
  const gone = p.gone.value;
  // A great beast fills the roster: its entry alone.
  const great = p.great.value;
  const held = great ? frames.filter((f) => f.pet.value >= 0) : frames;
  const shown = held.length > 0 ? held : frames.slice(0, 1);
  return (
    <section id="pets" class="plate" aria-label={TEXT.title}>
      <Stance p={p} />
      {p.shared.value ? (
        <Pack frames={frames} gone={gone} />
      ) : (
        shown.map((f, i) => <Frame key={i} f={f} took={great && gone} />)
      )}
      <div class="mmo-actions mmo-pet-orders">
        <Order
          order="attack"
          on={order === PET_ORDER.attack}
          path={ICON.attack}
          word={TEXT.attack}
          hint={TEXT.attackHint}
          p={p}
        />
        <Order
          order="guard"
          on={order === PET_ORDER.guard}
          path={ICON.guard}
          word={TEXT.guard}
          hint={TEXT.guardHint}
          p={p}
        />
        <Order
          order="heel"
          on={order === PET_ORDER.heel}
          path={ICON.heel}
          word={TEXT.heel}
          hint={TEXT.heelHint}
          p={p}
        />
        <Order order="town" on={inTown} path={ICON.town} word={TEXT.town} hint={TEXT.townHint} p={p} />
      </div>
    </section>
  );
}
