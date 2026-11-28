// MMO title screens: Email OTP (request + verify), Realm select, Character select, and Character create.
// Styled with the vendored pencil sheets (ui.css, game.css).
import { useState } from 'preact/hooks';
import { CLASS_LOOKS, EXTRA_HAIRS, EXTRA_TUNICS, HAIRS, TUNICS, type Pencil } from '@repo/renderer-three/pencil';

import { lang, t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { glyph, ELEMENT_PENCIL } from '../world/icons';
import type { CharacterSeason, CharacterSummary, SeasonInfo } from './mmo-api';
import { appleConfigured, googleConfigured } from './mmo-auth';

export type MmoTitleStep = 'signin' | 'otp' | 'realm' | 'heroes' | 'create' | 'journey';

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
  onRequestOtp(email: string): void;
  onVerifyOtp(code: string): void;
  onBackToSignIn(): void;
  onSelectRealm(realm: number): void;
  onChangeRealm(): void;
  onSelectHero(c: CharacterSummary): void;
  onDeleteHero(c: CharacterSummary): void;
  onGoCreate(): void;
  onBackToHeroes(): void;
  onSignOut(): void;
  onOpenSettings(): void;
  onOAuthHint(): void;
  onCreateHero(name: string, cls: string, tunic: string, hair: string): void;
  onOpenJourney(c: CharacterSummary): void;
  onClaimGoal(goal: string): void;
}

interface ClassDef {
  id: string;
  skills: readonly string[];
  color: string;
  lockedLevel?: number;
}

const CLASSES: readonly ClassDef[] = [
  { id: 'warden', skills: ['strike', 'cleave'], color: ELEMENT_PENCIL.physical },
  { id: 'emberwright', skills: ['spark', 'emberbolt'], color: ELEMENT_PENCIL.fire },
  { id: 'strider', skills: ['quickshot', 'arrowfan'], color: ELEMENT_PENCIL.poison },
  { id: 'tamer', skills: ['lash', 'sketch_mastiff'], color: ELEMENT_PENCIL.poison },
  { id: 'cyborg', skills: ['pulselaser', 'attentionbeam'], color: ELEMENT_PENCIL.storm, lockedLevel: 99 },
];

const TUNIC_OPTIONS: readonly { key: string; pencil: Pencil }[] = [...TUNICS, ...EXTRA_TUNICS].map((p) => ({
  key: `tunic_${p.name.toLowerCase()}`,
  pencil: p,
}));

const HAIR_OPTIONS: readonly { key: string; pencil: Pencil }[] = [...HAIRS, ...EXTRA_HAIRS].map((p) => ({
  key: `hair_${p.name.toLowerCase()}`,
  pencil: p,
}));

/** A season date as the reader's day (no time). */
const day = (iso: string): string => new Date(iso).toLocaleDateString(lang);

const cssRgb = (rgb: readonly [number, number, number]): string => `rgb(${rgb[0]}, ${rgb[1]}, ${rgb[2]})`;

function SignInCard(props: {
  email: string;
  busy: boolean;
  error: string;
  onRequestOtp(email: string): void;
  onOpenSettings(): void;
  onOAuthHint(): void;
}) {
  const [email, setEmail] = useState(props.email);
  const showGoogle = googleConfigured();
  const showApple = appleConfigured();
  return (
    <div class="title-card">
      <h1>Brushwild</h1>
      <p class="tag">{t('title.tagline')}</p>
      <form
        class="mmo-signin-form"
        onSubmit={(e) => {
          e.preventDefault();
          props.onRequestOtp(email);
        }}
      >
        <input
          type="email"
          name="email"
          autocomplete="email"
          placeholder={t('lobby.email.placeholder')}
          aria-label={t('lobby.email.label')}
          value={email}
          onInput={(e) => setEmail(e.currentTarget.value)}
          disabled={props.busy}
        />
        <div class="title-actions">
          <button type="submit" class="primary" disabled={props.busy}>
            {props.busy ? t('mmo.signIn.signingIn') : t('mmo.signIn.button')}
          </button>
        </div>
      </form>
      {(showGoogle || showApple) && (
        <div class="mmo-oauth">
          {showGoogle && (
            <button type="button" class="btn" disabled={props.busy} onClick={props.onOAuthHint}>
              {t('mmo.signIn.google')}
            </button>
          )}
          {showApple && (
            <button type="button" class="btn" disabled={props.busy} onClick={props.onOAuthHint}>
              {t('mmo.signIn.apple')}
            </button>
          )}
        </div>
      )}
      {props.error && (
        <p class="mmo-error" role="alert">
          {props.error}
        </p>
      )}
      <div class="mmo-title-foot">
        <button type="button" class="btn small" onClick={props.onOpenSettings}>
          {t('mmo.settings.title')}
        </button>
      </div>
    </div>
  );
}

function OtpCard(props: {
  email: string;
  busy: boolean;
  error: string;
  onVerify(code: string): void;
  onBack(): void;
  onOpenSettings(): void;
}) {
  const [code, setCode] = useState('');
  return (
    <div class="title-card">
      <h2>{t('mmo.otp.title')}</h2>
      <p class="tag">{t('mmo.otp.sent', { email: props.email })}</p>
      <form
        class="mmo-signin-form"
        onSubmit={(e) => {
          e.preventDefault();
          props.onVerify(code);
        }}
      >
        <input
          type="text"
          name="otp"
          inputMode="numeric"
          autocomplete="one-time-code"
          maxLength={16}
          placeholder={t('mmo.otp.placeholder')}
          aria-label={t('mmo.otp.codeLabel')}
          value={code}
          onInput={(e) => setCode(e.currentTarget.value)}
          disabled={props.busy}
        />
        <div class="title-actions">
          <button type="submit" class="primary" disabled={props.busy}>
            {props.busy ? t('mmo.otp.verifying') : t('mmo.otp.verify')}
          </button>
        </div>
      </form>
      {props.error && (
        <p class="mmo-error" role="alert">
          {props.error}
        </p>
      )}
      <div class="mmo-title-foot">
        <button type="button" class="link" onClick={props.onBack} disabled={props.busy}>
          {t('mmo.otp.back')}
        </button>
        <button type="button" class="btn small" onClick={props.onOpenSettings}>
          {t('mmo.settings.title')}
        </button>
      </div>
    </div>
  );
}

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
}) {
  const inRealm = props.characters.filter((c) => c.realm === props.selectedRealm);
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
            return (
              <li key={c.id} class="hero">
                <button type="button" class="hero-play" disabled={props.busy} onClick={() => props.onSelectHero(c)}>
                  <strong>{c.name}</strong>
                  <span>
                    {clsName} · {t('hud.plateLevel', { level: c.level })} · {c.zoneKey}
                  </span>
                </button>
                {c.realm > 0 && (
                  <button type="button" class="btn small" disabled={props.busy} onClick={() => props.onOpenJourney(c)}>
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
      <div class="title-actions">
        <button type="button" class="primary" onClick={props.onGoCreate} disabled={props.busy}>
          {t('mmo.heroes.new')}
        </button>
      </div>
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
  onCreate(name: string, cls: string, tunic: string, hair: string): void;
}) {
  const [cls, setCls] = useState('warden');
  const [name, setName] = useState('');
  const [tunic, setTunic] = useState(TUNIC_OPTIONS[0]?.key ?? 'tunic_vermilion');
  const [hair, setHair] = useState(HAIR_OPTIONS[0]?.key ?? 'hair_umber');

  const selectedDef = CLASSES.find((c) => c.id === cls);
  const classDesc = props.content[`class.${cls}.desc`] ?? '';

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

      <div class="classes">
        {CLASSES.map((c) => {
          const locked = c.id === 'cyborg' && !props.cyborgUnlocked;
          const title = props.content[`class.${c.id}.name`] ?? CLASS_LOOKS[c.id]?.name ?? c.id;
          const tagline = props.content[`class.${c.id}.role`] ?? (locked ? t('mmo.create.lockedNote') : '');
          const active = cls === c.id;
          return (
            <button
              key={c.id}
              type="button"
              class={`class-card ${active ? 'on' : ''} ${locked ? 'locked' : ''}`}
              disabled={locked || props.busy}
              aria-disabled={locked}
              title={locked ? t('mmo.create.lockedNote') : title}
              onClick={() => {
                if (!locked) setCls(c.id);
              }}
            >
              {c.lockedLevel !== undefined && (
                <em class="class-level">{t('mmo.create.lockedBadge', { level: c.lockedLevel })}</em>
              )}
              <strong>{title}</strong>
              <small>{tagline}</small>
              <div class="class-skills">
                {c.skills.map((sk, idx) => (
                  <span
                    key={sk}
                    class="ico"
                    dangerouslySetInnerHTML={{ __html: glyph(idx === 0 ? 'slash' : 'cleave', c.color) }}
                  />
                ))}
              </div>
            </button>
          );
        })}
      </div>

      {classDesc && <p class="about dim">{classDesc}</p>}

      <div class="swatches">
        <span>{t('mmo.create.tunic')}</span>
        {TUNIC_OPTIONS.map((o) => (
          <button
            key={o.key}
            type="button"
            class={`swatch ${tunic === o.key ? 'on' : ''}`}
            style={{ backgroundColor: cssRgb(o.pencil.rgb) }}
            aria-label={o.pencil.name}
            title={o.pencil.name}
            onClick={() => setTunic(o.key)}
            disabled={props.busy}
          />
        ))}
      </div>

      <div class="swatches">
        <span>{t('mmo.create.hair')}</span>
        {HAIR_OPTIONS.map((o) => (
          <button
            key={o.key}
            type="button"
            class={`swatch ${hair === o.key ? 'on' : ''}`}
            style={{ backgroundColor: cssRgb(o.pencil.rgb) }}
            aria-label={o.pencil.name}
            title={o.pencil.name}
            onClick={() => setHair(o.key)}
            disabled={props.busy}
          />
        ))}
      </div>

      <form
        class="mmo-signin-form"
        onSubmit={(e) => {
          e.preventDefault();
          if (selectedDef && !(selectedDef.id === 'cyborg' && !props.cyborgUnlocked)) {
            props.onCreate(name, cls, tunic, hair);
          }
        }}
      >
        <label class="name-field">
          <span>{t('mmo.create.nameLabel')}</span>
          <input
            type="text"
            maxLength={16}
            placeholder={t('mmo.create.namePlaceholder')}
            value={name}
            onInput={(e) => setName(e.currentTarget.value)}
            disabled={props.busy}
          />
        </label>
        {props.error && (
          <p class="mmo-error" role="alert">
            {props.error}
          </p>
        )}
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
  return (
    <div id="title">
      {props.step === 'signin' && (
        <SignInCard
          email={props.email}
          busy={props.busy}
          error={props.error}
          onRequestOtp={props.onRequestOtp}
          onOpenSettings={props.onOpenSettings}
          onOAuthHint={props.onOAuthHint}
        />
      )}
      {props.step === 'otp' && (
        <OtpCard
          email={props.email}
          busy={props.busy}
          error={props.error}
          onVerify={props.onVerifyOtp}
          onBack={props.onBackToSignIn}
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
