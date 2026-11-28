// MMO title screens: sign-in, character select, and character create, styled with the vendored pencil sheets.
import { useState } from 'preact/hooks';
import { CLASS_LOOKS, HAIRS, TUNICS, type Pencil } from '@repo/renderer-three/pencil';

import { chooseLang, lang, LANG_NAMES, LANGS, t, type Lang } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { glyph, ELEMENT_PENCIL } from '../world/icons';
import type { CharacterSummary } from './mmo-api';

export type MmoTitleStep = 'signin' | 'heroes' | 'create';

export interface MmoTitleProps {
  step: MmoTitleStep;
  content: ContentText;
  email: string;
  characters: readonly CharacterSummary[];
  busy: boolean;
  error: string;
  cyborgUnlocked: boolean;
  onSignIn(email: string): void;
  onSelectHero(c: CharacterSummary): void;
  onDeleteHero(c: CharacterSummary): void;
  onGoCreate(): void;
  onBackToHeroes(): void;
  onSwitchAccount(): void;
  onCreateHero(name: string, cls: string, tunic: string, hair: string): void;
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
  { id: 'cyborg', skills: ['pulselaser', 'attentionbeam'], color: ELEMENT_PENCIL.storm, lockedLevel: 99 },
];

const TUNIC_OPTIONS: readonly { key: string; pencil: Pencil }[] = TUNICS.map((p) => ({
  key: `tunic_${p.name.toLowerCase()}`,
  pencil: p,
}));

const HAIR_OPTIONS: readonly { key: string; pencil: Pencil }[] = HAIRS.map((p) => ({
  key: `hair_${p.name.toLowerCase()}`,
  pencil: p,
}));

const cssRgb = (rgb: readonly [number, number, number]): string => `rgb(${rgb[0]}, ${rgb[1]}, ${rgb[2]})`;

function LangPicker() {
  return (
    <label class="title-lang">
      {t('lang.label')}
      <select value={lang} onChange={(e) => chooseLang(e.currentTarget.value as Lang)}>
        {LANGS.map((l) => (
          <option key={l} value={l} lang={l}>
            {LANG_NAMES[l]}
          </option>
        ))}
      </select>
    </label>
  );
}

function SignInCard(props: { email: string; busy: boolean; error: string; onSignIn(email: string): void }) {
  const [email, setEmail] = useState(props.email);
  return (
    <div class="title-card">
      <h1>Brushwild</h1>
      <p class="tag">{t('title.tagline')}</p>
      <form
        class="mmo-signin-form"
        onSubmit={(e) => {
          e.preventDefault();
          props.onSignIn(email);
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
      {props.error && (
        <p class="mmo-error" role="alert">
          {props.error}
        </p>
      )}
      <LangPicker />
    </div>
  );
}

function HeroesCard(props: {
  content: ContentText;
  characters: readonly CharacterSummary[];
  busy: boolean;
  error: string;
  onSelectHero(c: CharacterSummary): void;
  onDeleteHero(c: CharacterSummary): void;
  onGoCreate(): void;
  onSwitchAccount(): void;
}) {
  return (
    <div class="title-card heroes">
      <div class="row">
        <h2>{t('mmo.heroes.title')}</h2>
        <button type="button" class="link" onClick={props.onSwitchAccount} disabled={props.busy}>
          {t('mmo.signIn.changeAccount')}
        </button>
      </div>
      {props.characters.length === 0 ? (
        <p class="dim">{props.busy ? t('mmo.heroes.loading') : t('mmo.heroes.empty')}</p>
      ) : (
        <ul class="hero-list">
          {props.characters.map((c) => {
            const clsName = props.content[`class.${c.class}.name`] ?? CLASS_LOOKS[c.class]?.name ?? c.class;
            return (
              <li key={c.id} class="hero">
                <button type="button" class="hero-play" disabled={props.busy} onClick={() => props.onSelectHero(c)}>
                  <strong>{c.name}</strong>
                  <span>
                    {clsName} · {t('hud.plateLevel', { level: c.level })} · {c.zoneKey}
                  </span>
                </button>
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
      <LangPicker />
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
        {props.hasHeroes && (
          <button type="button" class="btn small" onClick={props.onBack} disabled={props.busy}>
            {t('mmo.create.back')}
          </button>
        )}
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
      <LangPicker />
    </div>
  );
}

export function MmoTitle(props: MmoTitleProps) {
  return (
    <div id="title">
      {props.step === 'signin' && (
        <SignInCard email={props.email} busy={props.busy} error={props.error} onSignIn={props.onSignIn} />
      )}
      {props.step === 'heroes' && (
        <HeroesCard
          content={props.content}
          characters={props.characters}
          busy={props.busy}
          error={props.error}
          onSelectHero={props.onSelectHero}
          onDeleteHero={props.onDeleteHero}
          onGoCreate={props.onGoCreate}
          onSwitchAccount={props.onSwitchAccount}
        />
      )}
      {props.step === 'create' && (
        <CreateCard
          content={props.content}
          busy={props.busy}
          error={props.error}
          cyborgUnlocked={props.cyborgUnlocked}
          hasHeroes={props.characters.length > 0}
          onBack={props.onBackToHeroes}
          onCreate={props.onCreateHero}
        />
      )}
    </div>
  );
}
