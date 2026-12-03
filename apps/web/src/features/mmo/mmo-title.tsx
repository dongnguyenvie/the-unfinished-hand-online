// MMO title screens: Sign in / Create account (mmo-sign-in.tsx), Realm select, Character select, and Character create.
// Styled with the vendored pencil sheets (ui.css, game.css).
import { useEffect, useRef, useState } from 'preact/hooks';
import { content as ids } from '@repo/contract';
import { CLASS_LOOKS } from '@repo/renderer-three/pencil';

import { lang, t } from '../../shared/i18n';
import { FACEBOOK_GROUP_URL } from '../../shared/community';
import type { ContentText } from '../../shared/i18n/content-text';
import type { CharacterLook, CharacterSeason, CharacterSummary, SeasonInfo } from './mmo-api';
import type { MeAccount, MmoAuth } from './mmo-auth';
import { CLASS_CHOICES, LOOK_CHOICES, type LookChoice } from './mmo-creation';
import type { HeroStage, PreviewHero } from './hero-stage';
import { focusFirstInvalid, FormField } from './form-field';
import { SignInFlow } from './mmo-sign-in';
import { skillIcon } from './skill-icons';
import { zoneIndexOf } from './zone-map';

export type MmoTitleStep = 'signin' | 'realm' | 'heroes' | 'create' | 'journey';

export interface MmoTitleProps {
  step: MmoTitleStep;
  content: ContentText;
  email: string;
  selectedRealm: number;
  characters: readonly CharacterSummary[];
  busy: boolean;
  error: string;
  cyborgUnlocked: boolean;
  /** The live season, or null between seasons (P26). */
  season: SeasonInfo | null;
  /** The journey of the hero opened on the `journey` step; null while it loads. */
  journey: CharacterSeason | null;
  journeyHero: CharacterSummary | null;
  auth: MmoAuth;
  /** The hero preview beside the character cards (the title's own world, `hero-preview.ts`). */
  heroStage: HeroStage;
  /** A session is open: load the member's heroes. */
  onSignedIn(me: MeAccount): Promise<void>;
  onSelectRealm(realm: number): void;
  onChangeRealm(): void;
  onSelectHero(c: CharacterSummary): void;
  onDeleteHero(c: CharacterSummary): void;
  onGoCreate(): void;
  onBackToHeroes(): void;
  onSignOut(): void;
  onOpenSettings(): void;
  onCreateHero(name: string, cls: string, look: CharacterLook): void;
  onClearError?(): void;
  onOpenJourney(c: CharacterSummary): void;
  onClaimGoal(goal: string): void;
}

/** A season date as the reader's day (no time). */
const day = (iso: string): string => new Date(iso).toLocaleDateString(lang);

/**
 * Where the hero stands: an empty pane the title's world shows through, beside the card (above it on a phone), with
 * the name plate. Kept across the select and create steps, so the camera does not leave the hero between them.
 */
function HeroStagePane(props: { stage: HeroStage }) {
  const pane = useRef<HTMLDivElement>(null);
  const plate = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const s = pane.current;
    const p = plate.current;
    if (!s || !p) return;
    props.stage.attach(s, p);
    return () => props.stage.detach(s);
  }, [props.stage]);
  return (
    <div ref={pane} class="hero-stage" role="img" aria-label={t('mmo.preview.label')} title={t('mmo.preview.hint')}>
      <div ref={plate} class="np pc" hidden>
        <span />
        <small />
      </div>
    </div>
  );
}

/** The player-facing name of a hero's zone (content text), or '' when the key names no known zone. */
function zoneNameOf(text: ContentText, key: string): string {
  const index = zoneIndexOf(key);
  if (index < 0) return '';
  const zones = ids.ZONE as Readonly<Record<string, number>>;
  const id = Object.keys(zones).find((k) => zones[k] === index);
  return (id !== undefined ? text[`zone.${id}.name`] : undefined) ?? '';
}

const previewOf = (c: CharacterSummary): PreviewHero => ({ cls: c.class, look: c.look, name: c.name, level: c.level });

function RealmCard(props: {
  content: ContentText;
  season: SeasonInfo | null;
  busy: boolean;
  error: string;
  onSelectRealm(realm: number): void;
  onSignOut(): void;
  onOpenSettings(): void;
}) {
  return (
    <div class="title-card heroes">
      <div class="row">
        <h2>{t('mmo.realm.title')}</h2>
        <div class="head-actions">
          <button type="button" class="btn small" onClick={props.onOpenSettings}>
            {t('mmo.settings.title')}
          </button>
          <button type="button" class="link" onClick={props.onSignOut} disabled={props.busy}>
            {t('mmo.signIn.changeAccount')}
          </button>
        </div>
      </div>
      <div class="mmo-realm-list">
        <button type="button" class="mmo-realm-card" disabled={props.busy} onClick={() => props.onSelectRealm(0)}>
          <strong>{t('mmo.realm.eternal')}</strong>
          <span>{t('mmo.realm.eternalDesc')}</span>
        </button>
        {props.season ? (
          <button
            type="button"
            class="mmo-realm-card"
            disabled={props.busy}
            onClick={() => props.season && props.onSelectRealm(props.season.number)}
          >
            <strong>{props.content[`season.${props.season.key}.name`] ?? t('mmo.realm.season')}</strong>
            <span>{props.content[`season.${props.season.key}.theme`] ?? ''}</span>
            <span class="dim">{t('mmo.realm.seasonEnds', { date: day(props.season.endsAt) })}</span>
          </button>
        ) : (
          <button type="button" class="mmo-realm-card" disabled>
            <strong>{t('mmo.realm.season')}</strong>
            <span>{t('mmo.realm.seasonLocked')}</span>
          </button>
        )}
      </div>
      {props.error && (
        <p class="mmo-error" role="alert">
          {props.error}
        </p>
      )}
    </div>
  );
}

function HeroesCard(props: {
  content: ContentText;
  selectedRealm: number;
  characters: readonly CharacterSummary[];
  busy: boolean;
  error: string;
  onSelectHero(c: CharacterSummary): void;
  onDeleteHero(c: CharacterSummary): void;
  onOpenJourney(c: CharacterSummary): void;
  onGoCreate(): void;
  onChangeRealm(): void;
  onSignOut(): void;
  onOpenSettings(): void;
  onPreview(h: PreviewHero): void;
}) {
  const inRealm = props.characters.filter((c) => c.realm === props.selectedRealm);
  const first = inRealm[0];
  const [pickedId, setPickedId] = useState('');
  const picked = inRealm.find((c) => c.id === pickedId) ?? first;
  const pick = (c: CharacterSummary): void => setPickedId(c.id);
  // The figure follows the inked row, also when the list loads again: Enter plays the hero that is shown.
  useEffect(() => {
    if (picked) props.onPreview(previewOf(picked));
  }, [picked]);
  // Enter anywhere on the card (not on a button or a field, which handle it themselves) enters with the picked hero.
  useEffect(() => {
    const onKey = (e: KeyboardEvent): void => {
      if (e.key !== 'Enter' || e.repeat || e.defaultPrevented || props.busy || !picked) return;
      const el = e.target as HTMLElement | null;
      if (el && el.closest('button, a, input, textarea, select, [role="dialog"]')) return;
      e.preventDefault();
      props.onSelectHero(picked);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [picked, props.busy, props.onSelectHero]);
  return (
    <div class="title-card heroes">
      <div class="row">
        <h2>{t('mmo.heroes.title')}</h2>
        <div class="head-actions">
          <button type="button" class="btn small" onClick={props.onOpenSettings}>
            {t('mmo.settings.title')}
          </button>
          <button type="button" class="link" onClick={props.onChangeRealm} disabled={props.busy}>
            {t('mmo.realm.change')}
          </button>
          <button type="button" class="link" onClick={props.onSignOut} disabled={props.busy}>
            {t('mmo.signIn.changeAccount')}
          </button>
        </div>
      </div>
      {inRealm.length === 0 ? (
        <p class="dim">{props.busy ? t('mmo.heroes.loading') : t('mmo.heroes.empty')}</p>
      ) : (
        <ul class="hero-list">
          {inRealm.map((c) => {
            const clsName = props.content[`class.${c.class}.name`] ?? CLASS_LOOKS[c.class]?.name ?? c.class;
            const zone = zoneNameOf(props.content, c.zoneKey);
            return (
              <li
                key={c.id}
                class={`hero${picked?.id === c.id ? ' picked' : ''}`}
                onMouseEnter={() => pick(c)}
                onFocusIn={() => pick(c)}
              >
                <button type="button" class="hero-play" disabled={props.busy} onClick={() => props.onSelectHero(c)}>
                  <strong>{c.name}</strong>
                  <span>
                    {clsName} · {t('hud.plateLevel', { level: c.level })}
                    {zone && ` · ${zone}`}
                  </span>
                </button>
                <div class="hero-actions">
                  <button
                    type="button"
                    class="btn primary mmo-hero-enter"
                    disabled={props.busy}
                    onClick={() => props.onSelectHero(c)}
                  >
                    {t('mmo.heroes.enter')}
                  </button>
                  {c.realm > 0 && (
                    <button
                      type="button"
                      class="btn small"
                      disabled={props.busy}
                      onClick={() => props.onOpenJourney(c)}
                    >
                      {t('mmo.journey.open')}
                    </button>
                  )}
                  <button
                    type="button"
                    class="btn danger mmo-hero-del"
                    disabled={props.busy}
                    onClick={() => props.onDeleteHero(c)}
                  >
                    {t('mmo.heroes.delete')}
                  </button>
                </div>
              </li>
            );
          })}
        </ul>
      )}
      {props.error && (
        <p class="mmo-error" role="alert">
          {props.error}
        </p>
      )}
      <div class="heroes-foot">
        <div class="title-actions">
          <button type="button" class="primary" onClick={props.onGoCreate} disabled={props.busy}>
            {t('mmo.heroes.new')}
          </button>
        </div>
        <CommunityBanner />
      </div>
    </div>
  );
}

/**
 * The players' Facebook group on the hero card: one paper banner that is a single link (a new tab), second to Enter.
 * The picture is drawn here, two people and a speech mark in pen, so no logo file ships.
 */
function CommunityBanner() {
  return (
    <a
      class="hero-community"
      href={FACEBOOK_GROUP_URL}
      target="_blank"
      rel="noopener noreferrer"
      data-testid="heroes-community"
    >
      <svg class="hc-art" viewBox="0 0 40 40" aria-hidden="true" focusable="false">
        <circle cx="15" cy="15" r="5" fill="#f4be3e" fill-opacity=".55" />
        <path d="M5.5 33c.6-6.6 4-9.6 9.5-9.6s8.9 3 9.5 9.6" fill="#d8584a" fill-opacity=".35" />
        <circle cx="26" cy="13" r="4" fill="#5e9c4e" fill-opacity=".45" />
        <g fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <circle cx="15" cy="15" r="5" />
          <path d="M5.5 33c.6-6.6 4-9.6 9.5-9.6s8.9 3 9.5 9.6z" />
          <path d="M26.5 8.6a4 4 0 1 1-.4 8" />
          <path d="M29 24c3.4.7 5.2 3.4 5.6 8.6" />
          <path d="M30.5 3.5l1.4 2.4 2.6.5" stroke-width="1.6" />
        </g>
      </svg>
      <span class="hc-text">
        <strong>{t('community.menu')}</strong>
        <small>{t('community.card.why')}</small>
      </span>
      <span class="hc-join">{t('community.join')}</span>
    </a>
  );
}

/** A row of round pencil swatches, one per colour. */
function Swatches(props: {
  label: string;
  content: ContentText;
  choices: readonly LookChoice[];
  value: string;
  busy: boolean;
  onPick(key: string): void;
}) {
  return (
    <div class="swatches" role="group" aria-label={props.label}>
      <span>{props.label}</span>
      {props.choices.map((o) => {
        const name = props.content[`look.${o.key}.name`] ?? o.key;
        return (
          <button
            key={o.key}
            type="button"
            class={`swatch ${props.value === o.key ? 'on' : ''}`}
            style={{ backgroundColor: o.css }}
            aria-label={name}
            aria-pressed={props.value === o.key}
            title={name}
            onClick={() => props.onPick(o.key)}
            disabled={props.busy}
          />
        );
      })}
    </div>
  );
}

/** A row of named choices: faces, hair styles and cloaks. A cloak shows its colour. */
function Chips(props: {
  label: string;
  content: ContentText;
  choices: readonly LookChoice[];
  value: string;
  busy: boolean;
  /** The label of the "none" choice, whose value is empty. */
  none?: string;
  dots?: boolean;
  onPick(key: string): void;
}) {
  const chip = (key: string, name: string, css: string) => (
    <button
      key={key}
      type="button"
      class={`mmo-chip ${props.value === key ? 'on' : ''}`}
      aria-pressed={props.value === key}
      onClick={() => props.onPick(key)}
      disabled={props.busy}
    >
      {css && <i style={{ backgroundColor: css }} />}
      {name}
    </button>
  );
  return (
    <div class="swatches" role="group" aria-label={props.label}>
      <span>{props.label}</span>
      {props.none !== undefined && chip('', props.none, '')}
      {props.choices.map((o) => chip(o.key, props.content[`look.${o.key}.name`] ?? o.key, props.dots ? o.css : ''))}
    </div>
  );
}

function CreateCard(props: {
  content: ContentText;
  busy: boolean;
  error: string;
  cyborgUnlocked: boolean;
  hasHeroes: boolean;
  onBack(): void;
  onOpenSettings(): void;
  onCreate(name: string, cls: string, look: CharacterLook): void;
  onClearError?(): void;
  onPreview(h: PreviewHero): void;
}) {
  const [cls, setCls] = useState(CLASS_CHOICES[0]?.id ?? 'warden');
  const [name, setName] = useState('');
  const [localError, setLocalError] = useState('');
  const [tunic, setTunic] = useState('tunic_vermilion');
  const [hair, setHair] = useState('hair_umber');
  const [face, setFace] = useState('face_cheerful');
  const [hairStyle, setHairStyle] = useState('style_classic');
  const [cloak, setCloak] = useState('');
  const formRef = useRef<HTMLFormElement>(null);
  const nameError = localError || props.error;
  useEffect(() => {
    if (props.error) focusFirstInvalid(formRef.current);
  }, [props.error]);

  const open = (id: string) => CLASS_CHOICES.some((c) => c.id === id && (c.creatable || props.cyborgUnlocked));
  const classDesc = props.content[`class.${cls}.about`] ?? '';
  useEffect(() => {
    const level = CLASS_CHOICES.find((c) => c.id === cls)?.startLevel ?? 1;
    props.onPreview({ cls, look: { tunic, hair, face, hairStyle, cloak }, name, level });
  }, [cls, name, tunic, hair, face, hairStyle, cloak]);

  return (
    <div class="title-card create">
      <div class="row">
        <h2>{t('mmo.create.title')}</h2>
        <div class="head-actions">
          <button type="button" class="btn small" onClick={props.onOpenSettings}>
            {t('mmo.settings.title')}
          </button>
          {props.hasHeroes && (
            <button type="button" class="btn small" onClick={props.onBack} disabled={props.busy}>
              {t('mmo.create.back')}
            </button>
          )}
        </div>
      </div>

      {/* The choices scroll on their own on a phone, between the header and the name row (mmo.css "create-looks"). */}
      <div class="create-looks">
        <div class="classes mmo-classes">
          {CLASS_CHOICES.map((c) => {
            const locked = !open(c.id);
            const title = props.content[`class.${c.id}.name`] ?? CLASS_LOOKS[c.id]?.name ?? c.id;
            const tagline = locked ? t('mmo.create.lockedNote') : (props.content[`class.${c.id}.tagline`] ?? '');
            return (
              <button
                key={c.id}
                type="button"
                class={`class-card ${cls === c.id ? 'on' : ''} ${locked ? 'locked' : ''}`}
                disabled={locked || props.busy}
                aria-disabled={locked}
                aria-pressed={cls === c.id}
                title={locked ? t('mmo.create.lockedNote') : title}
                onClick={() => {
                  if (!locked) setCls(c.id);
                }}
              >
                {!c.creatable && <em class="class-level">{t('mmo.create.lockedBadge', { level: 99 })}</em>}
                <strong>{title}</strong>
                <small>{tagline}</small>
                <div class="class-skills">
                  {c.start.map((sk) => (
                    <span key={sk} class="ico" dangerouslySetInnerHTML={{ __html: skillIcon(sk) }} />
                  ))}
                </div>
              </button>
            );
          })}
        </div>

        {classDesc && <p class="about dim">{classDesc}</p>}

        <Swatches
          label={t('mmo.create.tunic')}
          content={props.content}
          choices={LOOK_CHOICES.tunic}
          value={tunic}
          busy={props.busy}
          onPick={setTunic}
        />
        <Swatches
          label={t('mmo.create.hair')}
          content={props.content}
          choices={LOOK_CHOICES.hair}
          value={hair}
          busy={props.busy}
          onPick={setHair}
        />
        <Chips
          label={t('mmo.create.hairStyle')}
          content={props.content}
          choices={LOOK_CHOICES.hairStyle}
          value={hairStyle}
          busy={props.busy}
          onPick={setHairStyle}
        />
        <Chips
          label={t('mmo.create.face')}
          content={props.content}
          choices={LOOK_CHOICES.face}
          value={face}
          busy={props.busy}
          onPick={setFace}
        />
        <Chips
          label={t('mmo.create.cloak')}
          content={props.content}
          choices={LOOK_CHOICES.cloak}
          value={cloak}
          busy={props.busy}
          none={t('mmo.create.noCloak')}
          dots
          onPick={setCloak}
        />
      </div>

      <form
        ref={formRef}
        class="mmo-signin-form"
        onSubmit={(e) => {
          e.preventDefault();
          const trimmed = name.trim();
          if (trimmed.length < 3 || trimmed.length > 16) {
            setLocalError(t('mmo.create.nameInvalid'));
            focusFirstInvalid(formRef.current);
            return;
          }
          if (open(cls)) props.onCreate(name, cls, { tunic, hair, face, hairStyle, cloak });
        }}
      >
        <FormField
          class="name-field"
          label={t('mmo.create.nameLabel')}
          name="hero-name"
          enterKeyHint="done"
          maxLength={16}
          placeholder={t('mmo.create.namePlaceholder')}
          value={name}
          busy={props.busy}
          error={nameError}
          errorTestId="create-name-error"
          onInput={(v) => {
            setName(v);
            setLocalError('');
            if (props.error) props.onClearError?.();
          }}
          onBlur={() => {
            const trimmed = name.trim();
            if (trimmed.length > 0 && (trimmed.length < 3 || trimmed.length > 16)) {
              setLocalError(t('mmo.create.nameInvalid'));
            }
          }}
        />
        <div class="title-actions">
          <button type="submit" class="primary" disabled={props.busy}>
            {props.busy ? t('mmo.create.creating') : t('mmo.create.submit')}
          </button>
        </div>
      </form>
    </div>
  );
}

function JourneyCard(props: {
  content: ContentText;
  hero: CharacterSummary | null;
  journey: CharacterSeason | null;
  busy: boolean;
  error: string;
  onClaim(goal: string): void;
  onBack(): void;
}) {
  const j = props.journey;
  const seasonName = j ? (props.content[`season.${j.season.key}.name`] ?? j.season.key) : '';
  return (
    <div class="title-card heroes">
      <div class="row">
        <h2>{t('mmo.journey.title', { name: props.hero?.name ?? '' })}</h2>
        <div class="head-actions">
          <button type="button" class="link" onClick={props.onBack} disabled={props.busy}>
            {t('mmo.create.back')}
          </button>
        </div>
      </div>
      {!j ? (
        <p class="dim">{t('mmo.heroes.loading')}</p>
      ) : (
        <>
          <p class="dim">
            {seasonName} · {t('mmo.realm.seasonEnds', { date: day(j.season.endsAt) })}
          </p>
          {j.ended && <p class="dim">{t('mmo.journey.ended')}</p>}
          <ul class="hero-list">
            {j.goals.map((g) => {
              const reached = g.progress >= g.target;
              const title = g.title ? (props.content[`title.${g.title}.name`] ?? g.title) : '';
              return (
                <li key={g.id} class="hero">
                  <div class="hero-play">
                    <strong>{props.content[`season.${j.season.key}.goal.${g.id}`] ?? g.id}</strong>
                    <span>
                      {t('mmo.journey.progress', { progress: Math.min(g.progress, g.target), target: g.target })}
                      {' · '}
                      {title
                        ? t('mmo.journey.rewardTitle', { gold: g.gold, title })
                        : t('mmo.journey.reward', { gold: g.gold })}
                    </span>
                  </div>
                  {g.claimed ? (
                    <span class="dim">{t('mmo.journey.claimed')}</span>
                  ) : (
                    <button
                      type="button"
                      class="btn small"
                      disabled={props.busy || j.ended || !reached}
                      onClick={() => props.onClaim(g.id)}
                    >
                      {t('mmo.journey.claim')}
                    </button>
                  )}
                </li>
              );
            })}
          </ul>
          <p class="dim">{t('mmo.journey.mailHint')}</p>
        </>
      )}
      {props.error && (
        <p class="mmo-error" role="alert">
          {props.error}
        </p>
      )}
    </div>
  );
}

export function MmoTitle(props: MmoTitleProps) {
  const withHero =
    props.step === 'create' ||
    (props.step === 'heroes' && props.characters.some((c) => c.realm === props.selectedRealm));
  const preview = (h: PreviewHero): void => props.heroStage.show(h);
  return (
    <div id="title" class={withHero ? 'side with-hero' : undefined}>
      {withHero && <HeroStagePane stage={props.heroStage} />}
      {props.step === 'signin' && (
        <SignInFlow
          auth={props.auth}
          email={props.email}
          error={props.error}
          onSignedIn={props.onSignedIn}
          onOpenSettings={props.onOpenSettings}
        />
      )}
      {props.step === 'realm' && (
        <RealmCard
          content={props.content}
          season={props.season}
          busy={props.busy}
          error={props.error}
          onSelectRealm={props.onSelectRealm}
          onSignOut={props.onSignOut}
          onOpenSettings={props.onOpenSettings}
        />
      )}
      {props.step === 'heroes' && (
        <HeroesCard
          content={props.content}
          selectedRealm={props.selectedRealm}
          characters={props.characters}
          busy={props.busy}
          error={props.error}
          onSelectHero={props.onSelectHero}
          onDeleteHero={props.onDeleteHero}
          onOpenJourney={props.onOpenJourney}
          onGoCreate={props.onGoCreate}
          onChangeRealm={props.onChangeRealm}
          onSignOut={props.onSignOut}
          onOpenSettings={props.onOpenSettings}
          onPreview={preview}
        />
      )}
      {props.step === 'create' && (
        <CreateCard
          content={props.content}
          busy={props.busy}
          error={props.error}
          cyborgUnlocked={props.cyborgUnlocked}
          hasHeroes={props.characters.some((c) => c.realm === props.selectedRealm)}
          onBack={props.onBackToHeroes}
          onOpenSettings={props.onOpenSettings}
          onCreate={props.onCreateHero}
          onClearError={props.onClearError}
          onPreview={preview}
        />
      )}
      {props.step === 'journey' && (
        <JourneyCard
          content={props.content}
          hero={props.journeyHero}
          journey={props.journey}
          busy={props.busy}
          error={props.error}
          onClaim={props.onClaimGoal}
          onBack={props.onBackToHeroes}
        />
      )}
    </div>
  );
}
