// `/play/`: the MMO client shell (Email OTP auth, realm select, character select/create, ZoneApi.enter/travel,
// Settings panel, Esc menu, and PencilView zone).
import '@fontsource/alegreya/700.css';
import '@fontsource/patrick-hand/400.css';
import '@fontsource/atkinson-hyperlegible/400.css';
import '@fontsource/atkinson-hyperlegible/700.css';
import './mmo.css';

import { FramePacer, type ZoneTransferInfo } from '@repo/engine';
import {
  makeEntity,
  PENCIL_GAME,
  PencilView,
  READABLE_NIGHT,
  type PencilEntity,
  type PencilScene,
} from '@repo/renderer-three/pencil';
import { render } from 'preact';
import { computed, effect, signal } from '@preact/signals';

import { bootLoader } from '../../app/boot-loader/boot-loader';
import { gameAudio, TITLE_SCAPE, zonePrefix } from '../../shared/audio';
import { armFullscreen, disarmFullscreen, fullscreenOn, installFullscreen } from '../../shared/fullscreen';
import { chooseLang, lang, t } from '../../shared/i18n';
import { FACEBOOK_GROUP_URL } from '../../shared/community';
import { loadContentText, zoneLabel } from '../../shared/i18n/content-text';
import { ApiError, errorLine } from './api-error';
import { showFatal } from '../overlay/fatal-overlay';
import { App, type HudActions } from '../world/hud';
import { ZoneMap } from './zone-map';
import { AutoWalk } from './auto-walk';
import { AutoHuntBadge, AutoWalkBadge } from './walk-ui';
import { KeyList } from './key-list';
import { hud, showToast } from '../world/hud-store';
import { Plates } from '../world/plates';
import { CharacterSheetPanel } from './character-ui';
import { figureFiles, meshFiguresOn } from './mesh-figures';
import { MmoApi, type CharacterSeason, type CharacterSummary, type SeasonInfo } from './mmo-api';
import { Quests } from './quests';
import { CutsceneOverlay } from './cutscene-ui';
import { BookPanel } from './book-ui';
import { DialogueWindow, GuidePlate, JournalPanel, Prompt, QuestSheet, Tracker } from './quest-ui';
import { heldSlot, SlotCard } from './slot-card';
import { BRANCHES, pointsEarned, pointsSpent } from './skill-rules';
import { SagePanel, RESPEC } from './sage-ui';
import { markRespecHint } from './sage-rules';
import { nearestSage } from './sage-way';
import { SkillsPanel } from './skills-ui';
import { content as ids, story } from '@repo/contract';
import { MmoAuth } from './mmo-auth';
import { choiceWaits, freePoints } from './branch-rules';
import { Economy } from './economy';
import { Endgame } from './endgame';
import { EndgameOverlays } from './endgame-ui';
import { GoldenHourSign } from './golden-hour-ui';
import { Pets } from './pets';
import { PetFrames } from './pets-ui';
import { Companion } from './companion';
import { CompanionFrame, CompanionPanel } from './companion-ui';
import { DebtsOnMe } from './debt-ui';
import { EmberPlate } from './classes/ember/ember-ui';
import { CorrectionsOnMe } from './classes/gloss/gloss-ui';
import { EconomyApi } from './economy-api';
import { EconomyBar, EconomyOverlays } from './economy-ui';
import { Social } from './social';
import { SocialApi } from './social-api';
import { PartyFrame, SocialCentre, SocialLeft, SocialOverlays, SocialRight, TouchMenuRows } from './social-ui';
import { TradeOverlays } from './trade-ui';
import { Online, ONLINE_LIST } from './online';
import { OnlineButton, OnlinePanel } from './online-ui';
import { PersonCard } from './person-ui';
import { loadSettings, saveSettings, type MmoSettings } from './mmo-settings';
import { AccountPanel } from './mmo-account-panel';
import { SettingsPanel } from './mmo-settings-panel';
import { heroStage } from './hero-stage';
import { MmoTitle, type MmoTitleStep } from './mmo-title';
import { frameCap, windowFocus } from './frame-rate';
import { HitchCauses } from './hitch-causes';
import { osOf, PerfReporter } from './perf-report';
import { startMmoZone, type MmoZoneHandle } from './mmo-zone';
import { chatOpen, startTouchMode, touchMode, touchSettings } from './touch-mode';
import { activeBigSlot, TouchButtons, TouchHudRows, TouchStick } from './touch-ui';
import { InstallGuide, installed, openInstallGuide, startInstallGuide } from './install-guide';
import { installStorySounds } from './story-audio';
import { installUiSounds, panelSounds } from './ui-audio';
import { TRAVEL_MS, ZoneApi, travelLines, type ZoneTicket } from './zone-travel';
import { LoadingOverlay } from '../overlay/loading-overlay';
import { nextFrame, ZoneLoading } from './zone-loading';
import { ZonePreload } from './zone-preload';
import { loadProps, propsLoad } from './world-props';
import { RECONNECT_TRIES, ZoneReconnect } from './zone-reconnect';
import { LinkLostModal, ReconnectBadge, type LinkState } from './reconnect-ui';
import { VersionBanner } from './version-ui';
import { debugSeen } from './version-debug';
import { fetchServerVersion, fetchWebVersion, tabStorage, VersionWatch, type WatchState } from './version-watch';
import { GraphicsLost, type GraphicsEnd } from './graphics-ui';
import { neighbourFigures, START_ZONE, zoneFigures } from './zone-figures';

/** Set once the loading screen warmed the figures on ANGLE D3D11: its first-visit line is not shown again. */
const GFX_WARMED = 'mmo.gfxWarmed';

/** Where a zone change's bar stands (zone-loading.ts) after each step; the figures' warm-up runs between the first two. */
const LOAD_TICKET = 0.1;
const LOAD_WARMED = 0.85;
const LOAD_ENGINE = 0.9;
/** The overlay never stays longer than this once the engine is up: the zone's own notices must be reachable. */
const LOAD_GIVE_UP_MS = 15_000;
/** Ground chunks a frame, usually and while a zone loads (about 1.5 ms of generation and upload each). */
const GROUND_BUDGET = 2;
const GROUND_BUDGET_LOADING = 6;
/** A warm-up's draws are waited for no longer than this. */
const GPU_WAIT_MS = 10_000;
/** The same under the first loading screen, where one draw's compile can take far longer on a cold cache. */
const LOAD_WARM_WAIT_MS = 60_000;
/** Warm-ups the GPU ran within this were quick (its shaders were cached): more go at once next. */
const WARM_QUICK_MS = 60;
/** How long a zone's start waits for its figure meshes (cached files: a few frames); past it they come in later. */
const FIGURE_WAIT_MS = 3_000;

function apiBase(q: URLSearchParams): string {
  const built = import.meta.env.VITE_API_URL?.replace(/\/+$/, '');
  if (built) return `${built}/v1`;
  return q.get('api') ?? `${location.protocol}//${location.hostname}:7001/v1`;
}

export async function bootMmo(canvas: HTMLCanvasElement, hudRoot: HTMLElement): Promise<void> {
  const q = new URLSearchParams(location.search);
  const base = apiBase(q);
  const region = q.get('region') ?? undefined;
  const cyborgUnlocked = q.get('cyborg') === '1' || localStorage.getItem('mmo.cyborg_unlocked') === '1';

  const auth = new MmoAuth(base);
  const content = await loadContentText(lang);
  bootLoader.progress('world', 1);
  const initialSettings = loadSettings(auth.currentUserId || undefined);
  // `?lite` forces the Low preset (as before the Graphics setting); otherwise the setting applies, live.
  const forceLow = q.has('lite');

  canvas.id = 'view';
  canvas.setAttribute('role', 'img');
  canvas.setAttribute('aria-label', t('world.canvas'));
  hudRoot.id = 'app';
  document.title = t('app.title');
  document.body.classList.add('titled');

  // Touch mode first: a phone's Auto graphics start a tier lower (`compact`, client.md §9.5).
  startTouchMode(q);
  const meshes = meshFiguresOn(q);
  const view = new PencilView(canvas, {
    graphics: forceLow ? 'low' : initialSettings.graphics,
    compact: touchMode.peek(),
    // Every touch device, and an iPad with a mouse or on its desktop site.
    sparing: touchMode.peek() || osOf(navigator.userAgent, navigator.maxTouchPoints || 0) === 'ios',
    props: loadProps,
    // The figures as meshes or raymarched (issue 338), apart from the world's switch.
    meshFigures: { all: meshes, files: figureFiles() },
    // Hero style Classic: the strokes of before too, from the next load (a page's programs have one set). Where the setting
    // is not shown only the link asks for them.
    classicStrokes: initialSettings.heroStyle === 'classic' && (meshes || q.has('hero')),
  });
  view.setHeroStyle(initialSettings.heroStyle === 'new');
  view.fill(3.5, 6.5);
  // The first-load screen (app/boot-loader, client.md §12.3) covers the page until the first world frames are drawn
  // (the programs compile in the background: a first visit on Windows takes seconds), the saved session is checked
  // and the fonts are in; a notice with Reload comes up if the WebGL context is lost (graphics-ui.tsx).
  const gfxReady = signal(false);
  // Page start to the first drawn world and to the sign-in card, for the performance report (perf-report.ts).
  let firstLoadMs: number | null = null;
  let signInMs: number | null = null;
  const sessionChecked = signal(false);
  const loaded = signal(false);
  // Where a program's first draw holds the page for seconds (ANGLE D3D11: Chrome and Edge on Windows), the loader also
  // waits for every figure program's first draw (`warmNext`), so that none comes during the sign-in, the cards or play
  // (issue 168). Elsewhere a first draw costs little: the loader goes after two frames and the title warms the rest.
  const warmFirst = view.heavyFirstDraws;
  /** A zone's figures are being warmed before it starts (the debug kit's hitch log tells those frames apart). */
  let zoneWarming = false;
  /** The "entering zone" overlay of a zone change, and the neighbours' figures compiled ahead during play (D3D11). */
  const zoneLoading = new ZoneLoading();
  const preload = new ZonePreload(view);
  /** The overlay's line: the zone by name where the content has one (a dungeon's or rift's key is not shown). */
  const enteringLine = (key: string): string => {
    const name = zoneLabel(content, key, '');
    return name ? t('zone.loading.entering', { zone: name }) : t('zone.loading.unnamed');
  };
  // The start zone's figure meshes load first (when the switch takes them), behind the title. Heroes in the new style have
  // their own file: the humanoid's, which the townsfolk keep, then wait for the first zone.
  const startFigures = (zoneFigures(START_ZONE, '') ?? []).filter((id) => id !== 'humanoid' || !view.heroStyleNew);
  view.wantMeshFigures(startFigures);
  // A phone makes only the figures a zone shows, a few at a time behind the title (its browser kills a page that takes
  // much GPU memory); the loading screen does not wait for them.
  if (view.sparing) view.wantFigures(startFigures);
  if (warmFirst) {
    // Only the start zone's figures under the loading screen; each zone's own as it loads (zone-figures.ts).
    view.wantFigures(startFigures);
    // The first time here, the wait is said for what it is (the next visit has the shaders cached).
    if (localStorage.getItem(GFX_WARMED) !== '1') bootLoader.hint('hint.windows');
  }
  // After the loading screen: the guide opens by itself once, over the title.
  startInstallGuide(() => hud.screen.value === 'title' && loaded.value);
  // The end of drawing on this page. Before the title the loader says so (and the notice is under it); after it, the notice.
  const gfxEnd = signal<GraphicsEnd | null>(null);
  view.onContextLost(() => {
    gfxEnd.value = 'lost';
    bootLoader.fail('gpu', 'WebGL context lost');
  });
  view.onFailed((why) => {
    // The props' file is waited for under the loader only.
    if (why === 'draw') gfxEnd.value ??= 'draw';
    bootLoader.fail(why);
  });
  /** A program or a target of the Graphics settings over Low failed: Low is drawn for this visit, the setting stays. */
  const onlyLow = signal(false);
  effect(() => {
    if (!gfxReady.value || !sessionChecked.value || loaded.peek()) return;
    loaded.value = true;
    // The title's faces, so the card does not change font as it shows (at most 3 s: a font is no reason to wait).
    const fonts = Promise.race([document.fonts.ready, new Promise((r) => setTimeout(r, 3000))]);
    void fonts.then(() => {
      bootLoader.done();
      signInMs = performance.now();
    });
  });

  const step = signal<MmoTitleStep>('signin');
  const busy = signal(false);
  const error = signal('');
  const otpEmail = signal(auth.savedEmail);
  const selectedRealm = signal(0);
  const characters = signal<CharacterSummary[]>([]);
  const season = signal<SeasonInfo | null>(null);
  const journey = signal<CharacterSeason | null>(null);
  const journeyHero = signal<CharacterSummary | null>(null);
  const dead = signal(false);
  const menuOpen = signal(false);
  const mapOpen = signal(false);
  /** Where the map opens next instead of on the hero (a shared location's chip in this zone), once. */
  let mapFocus: { x: number; z: number } | null = null;
  const takeMapFocus = (): { x: number; z: number } | null => {
    const f = mapFocus;
    mapFocus = null;
    return f;
  };
  /** The map's Share location: the map closes, the chat opens with the location on its next line (issue 305). */
  const shareFromMap = (s: Social): void => {
    s.armShare(true);
    if (!s.shareArmed.peek()) return;
    mapOpen.value = false;
    if (touchMode.peek()) chatOpen.value = true;
    requestAnimationFrame(() => document.getElementById('chat-input')?.focus());
  };
  /** The zone's link while it is down (mmo.md §9.5): the badge while it tries, the modal when the tries gave up. */
  const link = signal<LinkState>({ kind: 'up' });
  let zoneKey = '';
  let zoneName = '';
  // A release in progress (client.md §9.8): the notice, and the hero whose entry is tried again once the versions match.
  const releaseState = signal<WatchState>({ kind: 'idle' });
  let retryHero: CharacterSummary | null = null;
  const release = new VersionWatch({
    own: { contentHash: ids.CONTENT_HASH, build: __BUILD_ID__ },
    fetchWeb: () => debugSeen('web') ?? fetchWebVersion('/version.json'),
    fetchServer: () => debugSeen('server') ?? fetchServerVersion(base),
    reload: () => location.reload(),
    retryEnter: () => {
      const hero = retryHero;
      retryHero = null;
      if (hero && hud.screen.value !== 'game') void enterCharacter(hero);
    },
    onState: (s) => {
      releaseState.value = s;
    },
    storage: tabStorage(),
    now: () => Date.now(),
    setInterval: (fn, ms) => window.setInterval(fn, ms),
    clearInterval: (id) => window.clearInterval(id),
  });
  const settingsOpen = signal(false);
  const accountOpen = signal(false);
  const settings = signal<MmoSettings>(initialSettings);
  if (!forceLow) effect(() => view.setGraphics(settings.value.graphics));
  effect(() => view.setHeroStyle(settings.value.heroStyle === 'new'));
  // Night is drawn light outdoors unless Dark nights is on (issue 106); dungeons, rifts and lairs keep the full dark.
  // Only the look: the HUD clock and the night rules (mmo.md M15) go by the real hour.
  const outdoors = signal(true);
  effect(() => view.setNightCap(settings.value.darkNights || !outdoors.value ? 1 : READABLE_NIGHT));
  // The frames drawn a second: the setting in play, 30 on the quiet screens (frame-rate.ts).
  const focused = windowFocus();
  const quietScreen = computed(
    () =>
      hud.screen.value !== 'game' ||
      !focused.value ||
      menuOpen.value ||
      mapOpen.value ||
      settingsOpen.value ||
      accountOpen.value,
  );
  const fpsCap = frameCap(
    () => settings.value.frameRate,
    () => quietScreen.value,
  );
  // A menu, the map or the window put aside is a settle point for Graphics 'auto' (issue 170): what play asked of the
  // scale is done there, unseen, never mid-fight.
  effect(() => {
    if (quietScreen.value) view.settle(false);
  });
  // Anonymous performance reports (issue 172, client.md §12.4): the frames of play only, never a quiet screen's.
  let gpuName: string | null = null;
  const hitches = new HitchCauses();
  view.onDroppedToLow(() => {
    onlyLow.value = true;
    hitches.lowFallback();
  });
  const perf = new PerfReporter(`${base}/perf/reports`, {
    graphics: () => (forceLow || onlyLow.peek() ? 'low' : settings.peek().graphics),
    frameCap: () => settings.peek().frameRate,
    autoScale: () => view.renderScale,
    gpu: () => (gpuName ??= view.gpuName()),
    touch: () => touchMode.peek(),
    zone: () => zoneKey,
    firstLoadMs: () => firstLoadMs,
    signInMs: () => signInMs,
    hitches,
  });
  const recordFrame = (ms: number): void => {
    if (quietScreen.peek()) {
      perf.skipNext();
      hitches.skipNext();
    } else {
      perf.record(ms);
      hitches.frame(ms, view.groundDrawn, view.firstDraws, view.renderScale);
    }
  };
  const titlePacer = new FramePacer();

  // Fullscreen (F10, the HUD button, Settings): the page resizes the view and the zone's HUD, and remembers the choice.
  // Esc leaving fullscreen turns the setting off; a setting that is on enters at the next click or key (a gesture).
  installFullscreen((on) => {
    requestAnimationFrame(() => {
      view.resize(canvas.clientWidth, canvas.clientHeight, devicePixelRatio);
      zoneHandle?.layout();
    });
    if (settings.peek().fullscreen !== on) {
      const next = { ...settings.peek(), fullscreen: on };
      settings.value = next;
      saveSettings(next, auth.currentUserId || undefined);
    }
  });
  effect(() => {
    if (settings.value.fullscreen && !fullscreenOn.value) armFullscreen();
    else disarmFullscreen();
  });

  // Sound starts with the first click or key (docs/audio.md); the title has soft music of its own.
  effect(() => gameAudio.setMix(settings.value.audio));
  gameAudio.install();
  installUiSounds(document);
  effect(() => {
    if (hud.screen.value !== 'title') return;
    const s = gameAudio.state;
    s.scape = TITLE_SCAPE;
    s.hour = PENCIL_GAME.START_HOUR;
    s.env.night = 0;
    s.world = null;
    s.dead = false;
    s.paused = false;
  });

  let api: MmoApi | null = null;
  let zoneApi: ZoneApi | null = null;
  let activeCharacter: CharacterSummary | null = null;
  let zoneHandle: MmoZoneHandle | null = null;
  // After `zoneHandle`: the effect runs at once.
  effect(() => {
    const fps = fpsCap.value;
    titlePacer.setFps(fps);
    view.setFrameCap(fps);
    zoneHandle?.setFrameRate(fps);
  });
  effect(() => {
    const on = settings.value.healthBars;
    zoneHandle?.setHealthBars(on);
  });
  effect(() => {
    const on = settings.value.impactMotion;
    zoneHandle?.setImpactMotion(on);
  });
  effect(() => {
    const on = settings.value.hideScraperTaunts;
    zoneHandle?.setHideScraperTaunts(on);
  });
  /** The touch HUD without its player frame shows our own health over the hero (client.md §9.5). */
  const ownBar = (): boolean => touchMode.value && touchSettings.value.hideFrame;
  effect(() => {
    const on = ownBar();
    zoneHandle?.setOwnBar(on);
  });
  let titleRaf = 0;
  /** The character's chat, party and PK state; it outlives zone transfers. */
  const social = signal<Social | null>(null);
  const dropSocial = (): void => {
    social.value?.dispose();
    social.value = null;
    online.value?.dispose();
    online.value = null;
    quests.value?.dispose();
    quests.value = null;
    economy.value?.dispose();
    economy.value = null;
    endgame.value?.dispose();
    endgame.value = null;
  };
  /** The character's bag, gear and economy panels; it outlives zone transfers too. */
  const economy = signal<Economy | null>(null);
  /** The world tier, rifts, ladders and boss warnings. */
  const endgame = signal<Endgame | null>(null);
  /** The quest log, dialogue and guide; it outlives zone transfers. */
  const quests = signal<Quests | null>(null);
  /** Auto-walk to quests and the map pin; bound to each zone in turn. */
  const walk = new AutoWalk();
  /** The online list and its "Go to" (mmo.md §11.6); it outlives zone transfers with the social state. */
  const online = signal<Online | null>(null);

  installStorySounds(quests);
  panelSounds(() => [
    menuOpen.value && 'menu',
    settingsOpen.value && 'settings',
    accountOpen.value && 'account',
    mapOpen.value && 'map',
    economy.value?.panel.value,
    social.value?.panel.value,
    quests.value?.talk.value && 'talk',
  ]);

  // The menu bar shows the open sheet, and what has points waiting.
  effect(() => {
    const eco = economy.value;
    if (!eco) {
      hud.menuOn.value = '';
      hud.menuAlert.value = '';
      return;
    }
    const panel = eco.panel.value;
    hud.menuOn.value = panel === 'bag' ? 'inventory' : panel;
    const classId = (ids.CLASS_KEYS as readonly string[]).indexOf(eco.classKey);
    const tree = story.SKILL_TREES[classId] ?? [];
    const left =
      pointsEarned(eco.level.value, eco.bonusPoints.value + freePoints(eco.branches.value)) -
      pointsSpent(tree, eco.tree.value);
    const alerts: string[] = [];
    if (eco.points.value > 0) alerts.push('character');
    const choose = choiceWaits(BRANCHES, classId, eco.level.value, eco.branches.value);
    if (eco.tree.value.length > 0 && (left > 0 || choose)) alerts.push('skills');
    // Touch mode keeps the social buttons in the menu sheet (client.md §9.5): the menu button says when they wait.
    const so = social.value;
    const o = so?.overview.value;
    const gone = so?.dismissed.value ?? [];
    if (touchMode.value && o && (o.mail > 0 || o.invites.some((i) => !gone.includes(i.id)))) alerts.push('menu');
    // The compact touch HUD folds the character and skills buttons into the menu sheet: the menu button says when
    // points wait.
    const folded = alerts.includes('character') || alerts.includes('skills');
    if (touchMode.value && touchSettings.value.compactHud && folded && !alerts.includes('menu')) alerts.push('menu');
    hud.menuAlert.value = alerts.join(' ');
  });
  /** The tamer's companion frames (a class without companions shows none). */
  const pets = new Pets(content);
  /** The story companion of every other class (nothing before its quest). */
  const companion = new Companion();

  // The debug kit (docs/debug-kit.md): `window.__debug` and the F9 overlay. The flag is a build-time literal, so a build
  // without `VITE_DEBUG_TOOLS=1` drops this branch and the module with it.
  if (import.meta.env.VITE_DEBUG_TOOLS === '1') {
    const { installDebugKit } = await import('../debug/debug-kit');
    installDebugKit({
      zone: () => zoneHandle,
      zoneWarming: () => zoneWarming,
      economy: () => economy.value,
      social: () => social.value,
      endgame: () => endgame.value,
      zoneKey: () => zoneKey,
      zoneName: () => zoneName,
      reconnects: () => reconnect.count,
      link: () => ({ ...link.value, gaveUp: reconnect.gaveUp }),
      reconnectTries: (n) => (reconnect.max = n > 0 ? n : RECONNECT_TRIES),
      character: () =>
        activeCharacter
          ? {
              id: activeCharacter.id,
              name: activeCharacter.name,
              class: activeCharacter.class,
              realm: activeCharacter.realm,
            }
          : null,
      view: () => view,
      frameRate: (fps) => {
        if (fps === 30 || fps === 60 || fps === 0) settings.value = { ...settings.peek(), frameRate: fps };
        return fpsCap.peek();
      },
      darkNights: (on) => {
        settings.value = { ...settings.peek(), darkNights: on };
        return outdoors.peek() && !on;
      },
      menu: menuOpen,
      map: mapOpen,
      settings: settingsOpen,
    });
  }

  const titlePlayer = makeEntity('player', 'humanoid');
  titlePlayer.x = 3.5;
  titlePlayer.z = 6.5;
  titlePlayer.y = view.world.surface(3.5, 6.5);
  const titleFigures: PencilEntity[] = [];
  const titleScene: PencilScene = {
    entities: titleFigures,
    player: titlePlayer,
    target: null,
    hour: PENCIL_GAME.START_HOUR,
    time: 0,
    hurt: 0,
    fade: 1,
    paused: true,
  };
  // The hero on the character screens stands in this scene (one canvas, one WebGL context).
  const heroPreview = heroStage(view, titleFigures, (f) => {
    titleScene.focus = f;
  });
  /**
   * D3D11, under the loading screen: warm-ups sent at once. A figure's first draw compiles on the GPU process' main
   * thread, which also paints the page, long after the page sent it: so one at a time while the GPU takes long over them
   * (a cold shader cache), doubling up to 8 while it runs them at once (a return visit).
   */
  let burst = 1;
  /** The fence behind the warm-ups last sent there, until the GPU ran them; and when they were sent. */
  let warmFence: (() => boolean) | null = null;
  let warmSent = 0;
  /** True once the GPU has run every warm-up sent under the loading screen (issue 429). */
  const warmsRun = (): boolean => {
    if (!warmFence) return true;
    const took = performance.now() - warmSent;
    if (!warmFence() && took < LOAD_WARM_WAIT_MS) return false;
    warmFence = null;
    burst = took > WARM_QUICK_MS ? 1 : Math.min(8, burst * 2);
    return true;
  };
  // The world is ready at its second frame. The programs linked are 30 % of the loader's step and the props' file 10 %, the
  // first frame the rest:
  // on ANGLE D3D11 it builds the world and figure programs for their outputs, the longer wait (docs/performance.md,
  // issue 119). There the step also holds every program's first draw (warmFirst): the links 10 %, the first frame 15 %
  // and the warm-up 75 %, about their shares of a cold first visit's wait (docs/performance.md, issue 168).
  const watchGfx = (): void => {
    const warmed = warmFirst ? view.warmProgress() : 1;
    // On D3D11 also once the GPU has run the last warm-ups: left behind, it would compile them after the loading screen,
    // with the page frozen for as long (issue 429).
    if (view.framesDrawn >= 2 && warmed >= 1 && warmsRun()) {
      bootLoader.progress('gfx', 1);
      if (warmFirst) localStorage.setItem(GFX_WARMED, '1');
      firstLoadMs ??= performance.now();
      view.loadingScreenGone();
      gfxReady.value = true;
      return;
    }
    const linked = view.compileProgress();
    bootLoader.progress(
      'gfx',
      warmFirst
        ? view.framesDrawn >= 1
          ? 0.25 + 0.75 * warmed
          : linked * 0.1
        : view.framesDrawn >= 1
          ? 0.9
          : linked * 0.3 + propsLoad.share * 0.1,
    );
    requestAnimationFrame(watchGfx);
  };
  requestAnimationFrame(watchGfx);
  let last = performance.now();
  let lastWarm = 0;
  /** The longest step between title frames since the last warm-up: the stall it caused. */
  let warmStall = 0;
  const titleFrame = (now: number): void => {
    if (hud.screen.value !== 'title') return;
    titleRaf = requestAnimationFrame(titleFrame);
    // A hidden page draws nothing, though a browser may still run rAF for it.
    if (document.hidden || !titlePacer.due(now)) return;
    if (now - last > warmStall) warmStall = now - last;
    const dt = Math.min(0.1, Math.max(0, (now - last) / 1000));
    last = now;
    titleScene.time += dt;
    if (!heroPreview.frame(dt)) view.camera.goal.yaw += dt * 0.06;
    try {
      view.render(titleScene, dt);
    } catch (err) {
      cancelAnimationFrame(titleRaf);
      const e = err instanceof Error ? err : new Error(String(err));
      showFatal({ kind: 'renderer', message: e.message, stack: e.stack });
      return;
    }
    // The figures' programs are built for their first draw ahead of time, so that a creature or a story object does not
    // stall the zone when it first shows (issues 119, 168). On D3D11 under the loading screen, which waits for them all
    // (watchGfx), no more of them sent while the GPU is behind; elsewhere on the title (a first visit signs up there),
    // one at a time, each at least twice the stall the one before caused, so that the page paints between them.
    if (warmFirst && !gfxReady.peek()) {
      // The title's own pacing starts afresh once the loading screen is gone.
      warmStall = 0;
      lastWarm = now;
      if (!warmsRun()) return;
      let sent = 0;
      while (sent < burst && view.warmNext()) sent++;
      if (sent === 0) return;
      warmSent = performance.now();
      warmFence = view.gpuFence();
    } else if (gfxReady.peek() && now - lastWarm > Math.max(400, 2 * warmStall)) {
      lastWarm = now;
      warmStall = 0;
      view.warmNext();
    }
  };
  const startTitleLoop = (): void => {
    cancelAnimationFrame(titleRaf);
    last = performance.now();
    titlePacer.reset();
    titleRaf = requestAnimationFrame(titleFrame);
  };
  const titleObserver = new ResizeObserver(() =>
    view.resize(canvas.clientWidth, canvas.clientHeight, devicePixelRatio),
  );
  titleObserver.observe(canvas);
  view.resize(canvas.clientWidth, canvas.clientHeight, devicePixelRatio);
  startTitleLoop();

  const initApis = (): void => {
    const renew = (): Promise<string> => auth.refreshSession();
    api = new MmoApi(base, auth.token, renew);
    zoneApi = new ZoneApi(base, auth.token, renew);
  };

  const loadHeroes = async (): Promise<void> => {
    if (!api) return;
    busy.value = true;
    error.value = '';
    try {
      characters.value = await api.listCharacters();
      // Between seasons, or an older server: the season card stays locked.
      season.value = await api.currentSeason().catch(() => null);
    } catch (e) {
      error.value = errorLine(e);
      if ((e as { status?: number })?.status === 401) {
        auth.clear();
        api = null;
        zoneApi = null;
        step.value = 'signin';
      }
    } finally {
      busy.value = false;
    }
  };

  /** Resolves once the GPU has run what was sent so far: a warm-up's draws no longer hold the page. */
  const gpuDone = async (): Promise<void> => {
    const done = view.gpuFence();
    const t0 = performance.now();
    do await nextFrame();
    while (!done() && performance.now() - t0 < GPU_WAIT_MS);
  };

  /**
   * D3D11: builds and draws once each figure the zone shows (zone-figures.ts) before it starts, one a frame while each
   * stalls the page, up to 8 a frame while they come from the browser's cache, and waits for the GPU to have run them.
   * With anything to build, a zone change's overlay goes on the screen first (`ZoneLoading.show`; the hero list's entry
   * has none) and its bar follows. A lost context stops it.
   */
  const warmZone = async (zoneKey: string, heroClass: string): Promise<void> => {
    view.wantFigures(zoneFigures(zoneKey, heroClass));
    zoneWarming = true;
    // The zone's figure meshes on their way: behind the overlay, they get a moment to come and join the warm-up.
    if (!view.meshFiguresSettled()) {
      await zoneLoading.show();
      await settleMeshFigures();
    }
    const from = view.warmProgress();
    if (from < 1) await zoneLoading.show();
    let burst = 1;
    let last = performance.now();
    while (view.warmProgress() < 1 && gfxEnd.peek() === null) {
      await nextFrame();
      const now = performance.now();
      burst = now - last > 60 ? 1 : Math.min(8, burst * 2);
      last = now;
      let drawn = 0;
      while (drawn < burst && view.warmNext()) drawn++;
      if (drawn > 0) await gpuDone();
      const done = (view.warmProgress() - from) / Math.max(1e-6, 1 - from);
      zoneLoading.progress(LOAD_TICKET + (LOAD_WARMED - LOAD_TICKET) * done);
    }
    // Their programs drawn above: the zone's figure meshes go on now, the hero's too, before the zone is in view.
    view.warmMeshFigures();
    zoneWarming = false;
  };

  /** Waits a moment (FIGURE_WAIT_MS at most) for the figure meshes a zone asked for, while nothing is in view. */
  const settleMeshFigures = async (): Promise<void> => {
    const t0 = performance.now();
    while (!view.meshFiguresSettled() && performance.now() - t0 < FIGURE_WAIT_MS && gfxEnd.peek() === null)
      await nextFrame();
  };

  /**
   * Takes a zone change's overlay down once the new zone is on the screen (`onScreen`, two frames running), building its
   * ground faster until then.
   */
  const finishLoading = async (zone: MmoZoneHandle): Promise<void> => {
    const load = zoneLoading.load;
    view.groundBudget = GROUND_BUDGET_LOADING;
    const t0 = performance.now();
    let settled = 0;
    while (settled < 2 && performance.now() - t0 < LOAD_GIVE_UP_MS) {
      await nextFrame();
      // Left meanwhile: whatever came next has the overlay.
      if (zoneHandle !== zone || zoneLoading.load !== load) return;
      if (zone.inView()) zoneLoading.holdBack();
      settled = zone.onScreen() ? settled + 1 : 0;
    }
    view.groundBudget = GROUND_BUDGET;
    performance.mark('zone-change:ready');
    zoneLoading.end();
  };

  /** Runs `show` at once, or after the loading screen; never when the hero left meanwhile. */
  const whenSeen = (show: () => void): void => {
    const log = quests.peek();
    const look = (): void => {
      if (quests.peek() !== log) return;
      if (zoneLoading.state.peek() || !zoneHandle?.onScreen()) window.setTimeout(look, 300);
      else show();
    };
    look();
  };

  /** No zone is loading any more, however that came about. */
  const dropLoading = (): void => {
    view.groundBudget = GROUND_BUDGET;
    zoneLoading.end();
  };

  const launchTicket = async (c: CharacterSummary, ticket: ZoneTicket): Promise<void> => {
    cancelAnimationFrame(titleRaf);
    // A program not drawn yet gets its first draw now, as the zone loads, never once it runs (issue 168): on D3D11 the
    // zone's own figures, behind the paper the last zone faded to (or the hero list); elsewhere whatever the title
    // has not warmed yet (a quick player can be here first).
    view.wantMeshFigures(zoneFigures(ticket.zone.key, c.class));
    if (warmFirst) await warmZone(ticket.zone.key, c.class);
    else {
      if (view.sparing) view.wantFigures(zoneFigures(ticket.zone.key, c.class));
      await settleMeshFigures();
      // On a phone one a frame: each first draw builds a pipeline.
      while (view.warmNext()) if (view.sparing) await nextFrame();
      view.warmMeshFigures();
    }
    performance.mark('zone-change:warmed');
    zoneLoading.progress(LOAD_WARMED);
    // Graphics 'auto' settles again for the new zone (issue 170): its scale may move in the zone's first seconds, then
    // holds through play.
    view.settle(true);
    document.body.classList.remove('titled');
    hud.screen.value = 'game';
    menuOpen.value = false;
    dead.value = false;
    const plateRoot = document.getElementById('plates');
    const floatRoot = document.getElementById('floaters');
    if (!plateRoot || !floatRoot) throw new Error('pencil HUD did not mount');
    plateRoot.replaceChildren();
    // Each zone makes its own `Plates` with a pool of 32 floaters: the last zone's go (the soak found 32 divs left
    // behind per zone entry, docs/performance.md "Heat").
    floatRoot.replaceChildren();
    if (!api) throw new Error('not signed in');
    if (social.value?.characterId !== c.id) {
      dropSocial();
      const socialApi = new SocialApi(api);
      social.value = new Social(socialApi, c.id, c.name);
      social.value.contentText = () => content;
      social.value.newsToasts = () => settings.peek().newsToasts;
      // A shared location's chip (issue 305): the map opens on it. In this zone the walk pin goes there; in another
      // zone the map draws only this one, so the way there is shown (a guide walk, gate by gate) and the map opens
      // on the route.
      social.value.onShareMap = (loc, label) => {
        const here = loc.key === zoneKey;
        if (here) walk.dropPin(loc.x, loc.z);
        else social.value?.onShareWalk?.(loc, label, 'guide');
        mapFocus = here ? { x: loc.x, z: loc.z } : null;
        mapOpen.value = true;
      };
      if (ONLINE_LIST) {
        const o = new Online(socialApi, social.value, walk, () => content);
        online.value = o;
        social.value.onGoToMember = (name) => void o.goToName(name);
        social.value.onWalkToName = (name) => void o.walkToName(name);
      }
      economy.value = new Economy(new EconomyApi(api, () => c.realm), c.id, c.name, c.class);
      quests.value = new Quests(content, c.id, c.name);
      quests.value.whenSeen = whenSeen;
      // The smith's recipe gates (chapter done, house and reputation) read the journal and the house.
      const s = social.value;
      economy.value.storyDone = quests.value.done;
      // Away from a sage: the map opens on the nearest one (a pin here, else the way to its zone as for a shared place).
      const eco = economy.value;
      eco.onFindSage = () => {
        const loc = nearestSage(zoneKey, social.value?.heroAt?.() ?? null);
        if (!loc) {
          showToast(t('sage.way.none'), '', 4);
          return;
        }
        eco.close();
        if (loc.key !== zoneKey) showToast(t('sage.way.town', { name: zoneLabel(content, loc.key, loc.key) }), '', 5);
        social.value?.onShareMap?.(loc, t('sage.title'));
      };
      // One System line a level before respecs start to cost gold, once per hero.
      effect(() => {
        const level = eco.level.value;
        if (level === RESPEC.freeBelow - 1 && markRespecHint(c.id))
          social.value?.announce(t('sage.hint.free', { n: RESPEC.freeBelow }));
      });
      economy.value.myHouse = s.myHouse;
      economy.value.onSmith = () => void s.loadHouse();
      endgame.value = new Endgame(economy.value, api, () => c.realm, c.id);
    }
    if (economy.value) economy.value.worldTier.value = c.worldTier;
    const plates = new Plates(view, plateRoot, floatRoot);
    outdoors.value = zonePrefix(ticket.zone.key) === 'ow';
    perf.skipNext();
    hitches.skipNext();
    hitches.zoneStarts();
    zoneHandle = await startMmoZone({
      canvas,
      view,
      plates,
      plateRoot,
      social: social.value as Social,
      economy: economy.value as Economy,
      endgame: endgame.value as Endgame,
      quests: quests.value as Quests,
      walk,
      pets,
      companion,
      content,
      ticket,
      heroName: c.name,
      heroClass: c.class,
      frameRate: fpsCap.peek(),
      healthBars: settings.peek().healthBars,
      impactMotion: settings.peek().impactMotion,
      hideScraperTaunts: settings.peek().hideScraperTaunts,
      ownBar: touchMode.peek() && touchSettings.peek().hideFrame,
      onDeadChange: (d) => {
        dead.value = d;
      },
      onTransfer: (tr) => {
        performance.mark('zone-change:start');
        preload.stop();
        zoneLoading.begin(enteringLine(tr.zoneKey));
        // The next zone's figures start compiling while the zone fades out and the ticket comes (D3D11).
        if (warmFirst || view.sparing) view.wantFigures(zoneFigures(tr.zoneKey, c.class));
        view.wantMeshFigures(zoneFigures(tr.zoneKey, c.class));
        reconnect.cancel();
        link.value = { kind: 'up' };
        void handleTransfer(tr);
      },
      onLost: (final, version) => {
        dropLoading();
        // A release in progress is told from a dropped network by the versions (client.md §9.8).
        const hero = activeCharacter;
        if (!final) {
          // The modal stays up until the player picks: its stale world does not try by itself.
          if (link.value.kind !== 'lost') reconnect.lost();
        } else {
          reconnect.cancel();
          leaveToTitle('heroes');
          error.value = t('mmo.zone.disconnected');
        }
        void releaseCheck(hero, version, true);
      },
      onBack: () => {
        performance.mark('zone-change:running');
        reconnect.running();
      },
      onToggleMenu: () => {
        if (settingsOpen.value) settingsOpen.value = false;
        else menuOpen.value = !menuOpen.value;
      },
      onToggleMap: () => {
        mapOpen.value = !mapOpen.value;
      },
      onCloseMap: () => {
        if (!mapOpen.value) return false;
        mapOpen.value = false;
        return true;
      },
      onFatal: showFatal,
      onFrameTime: recordFrame,
      hitches,
    });
    performance.mark('zone-change:engine');
    zoneLoading.progress(LOAD_ENGINE);
    const entered = zoneHandle;
    void finishLoading(entered);
    // The debug kit can turn the compiles ahead off, to measure with and without them (flows/zone-change.mjs).
    const noPreload = import.meta.env.VITE_DEBUG_TOOLS === '1' && localStorage.getItem('debug.noPreload') === '1';
    if (warmFirst && !noPreload) {
      preload.start(() => {
        const at = entered.where();
        return neighbourFigures(ticket.zone.key, c.class, at.x, at.z);
      });
    }
    zoneKey = ticket.zone.key;
    zoneName = ticket.zone.name;
    mapOpen.value = false;
    showToast(zoneLabel(content, ticket.zone.key, ticket.zone.name), '', 2.5);
    requestAnimationFrame(() => zoneHandle?.layout());
  };

  /** Bumped by each transfer, its watchdog and a return to the title: a ticket that comes after is dropped. */
  let travelRun = 0;

  const handleTransfer = async (tr: ZoneTransferInfo): Promise<void> => {
    if (!zoneApi || !activeCharacter) return;
    const run = ++travelRun;
    const lines = travelLines();
    showToast(lines.going, zoneLabel(content, tr.zoneKey), 3);
    gameAudio.play('travel');
    // Never a silent wait on a slow or stuck API: a ticket not here in TRAVEL_MS goes the reconnect way (mmo.md §7.2).
    const slow = setTimeout(() => {
      if (run !== travelRun) return;
      travelRun++;
      zoneHandle?.dispose();
      zoneHandle = null;
      // The overlay would cover the reconnect badge.
      dropLoading();
      showToast(lines.slow, zoneLabel(content, tr.zoneKey), 4);
      reconnect.lost();
    }, TRAVEL_MS);
    try {
      const res = await zoneApi.travel(activeCharacter.id, tr, region);
      clearTimeout(slow);
      if (run !== travelRun) return;
      performance.mark('zone-change:ticket');
      zoneLoading.title(enteringLine(res.ticket.zone.key));
      zoneLoading.progress(LOAD_TICKET);
      zoneHandle?.dispose();
      zoneHandle = null;
      await launchTicket(activeCharacter, res.ticket);
      // A dungeon or lair opens with a rumble, a rift with its own rush; the open air with a bell.
      const prefix = zonePrefix(res.ticket.zone.key);
      gameAudio.play(prefix === 'ow' ? 'travel:arrive' : prefix === 'rf' ? 'rift:enter' : 'zone:enter');
      if (res.via === 'enter') showToast(lines.back, zoneLabel(content, res.ticket.zone.key, res.ticket.zone.name), 3);
    } catch (e) {
      clearTimeout(slow);
      if (run !== travelRun) return;
      dropLoading();
      showToast(errorLine(e), '', 4);
      const hero = activeCharacter;
      zoneHandle?.dispose();
      zoneHandle = null;
      dropSocial();
      document.body.classList.add('titled');
      hud.screen.value = 'title';
      step.value = 'heroes';
      startTitleLoop();
      void releaseCheck(hero, false, false);
    }
  };

  // The network came back after a drop (mmo.md §9.5): a fresh ticket, the same zone if it is still there.
  const reconnect = new ZoneReconnect({
    enter: () => {
      if (!zoneApi || !activeCharacter) return Promise.reject(new Error('not in the world'));
      return zoneApi.enter(activeCharacter.id, region ? { region } : {});
    },
    resume: (ticket) => zoneHandle?.reconnect(ticket) ?? false,
    relaunch: async (ticket) => {
      if (!activeCharacter) return;
      preload.stop();
      zoneLoading.begin(enteringLine(ticket.zone.key));
      zoneHandle?.dispose();
      zoneHandle = null;
      // A failed try leaves the badge and what it says in view.
      await launchTicket(activeCharacter, ticket).catch((e: unknown) => {
        dropLoading();
        throw e;
      });
    },
    trying: (tries, max) => {
      link.value = { kind: 'trying', tries, max };
    },
    back: () => {
      link.value = { kind: 'up' };
      showToast(zoneLabel(content, zoneKey, zoneName), '', 2);
    },
    giveUp: (e) => {
      dropLoading();
      if (!e) {
        // The tries ran out: the stale world stays drawn under a modal that asks (Reconnect, Reload).
        link.value = { kind: 'lost' };
        return;
      }
      // The session or the hero is gone: no ticket will come, so back to where the player can act, saying why.
      const signedOut = e instanceof ApiError && e.status === 401;
      if (signedOut) {
        auth.clear();
        api = null;
        zoneApi = null;
      }
      leaveToTitle(signedOut ? 'signin' : 'heroes');
      error.value = `${t(signedOut ? 'mmo.lost.signedOut' : 'mmo.lost.heroGone')} ${errorLine(e)}`;
    },
  });

  /**
   * After a failed entry or a zone drop: the versions say a release is on (the notice shows, the entry is tried again
   * once they match) or nothing (the error stays as it is). `leave`: the zone is still up and goes back to the heroes.
   */
  const releaseCheck = async (hero: CharacterSummary | null, rejected: boolean, leave: boolean): Promise<void> => {
    if (!(await release.check(rejected))) return;
    retryHero = hero;
    error.value = '';
    if (leave && hud.screen.value === 'game') leaveToTitle('heroes');
  };

  const enterCharacter = async (c: CharacterSummary): Promise<void> => {
    if (!zoneApi || busy.value) return;
    busy.value = true;
    error.value = '';
    try {
      activeCharacter = c;
      performance.mark('zone-change:start');
      const ticket = await zoneApi.enter(c.id, region ? { region } : {});
      performance.mark('zone-change:ticket');
      await launchTicket(c, ticket);
    } catch (e) {
      activeCharacter = null;
      error.value = errorLine(e);
      document.body.classList.add('titled');
      hud.screen.value = 'title';
      void releaseCheck(c, false, false);
    } finally {
      busy.value = false;
    }
  };

  const leaveToTitle = (nextStep: MmoTitleStep): void => {
    travelRun++;
    reconnect.cancel();
    preload.stop();
    dropLoading();
    link.value = { kind: 'up' };
    zoneHandle?.dispose();
    zoneHandle = null;
    activeCharacter = null;
    dropSocial();
    menuOpen.value = false;
    dead.value = false;
    document.body.classList.add('titled');
    hud.screen.value = 'title';
    step.value = nextStep;
    startTitleLoop();
  };

  const doSignOut = async (): Promise<void> => {
    await auth.signOut();
    release.cancel();
    retryHero = null;
    accountOpen.value = false;
    api = null;
    zoneApi = null;
    characters.value = [];
    error.value = '';
    leaveToTitle('signin');
  };

  // The one way into each sheet from the HUD.
  const act: HudActions = {
    begin: () => {},
    useSlot: (i) => zoneHandle?.useSlot(i),
    // Touch mode: the six skill slots have a card; the tonics have nothing to swap.
    holdSlot: (i) => {
      if (touchMode.value && i < 6) heldSlot.value = i;
    },
    targetMenu: () => social.value?.openMenu(),
    clearTarget: () => zoneHandle?.clearTarget(),
    frame: () => {
      if (touchMode.peek()) act.menu('character');
    },
    menu: (id) => {
      if (id === 'menu') menuOpen.value = !menuOpen.value;
      else if (id === 'map') mapOpen.value = !mapOpen.value;
      else if (id === 'character' || id === 'skills' || id === 'journal' || id === 'inventory') {
        quests.value?.closeTalk();
        economy.value?.toggle(id === 'inventory' ? 'bag' : id);
      }
    },
  };

  /** Alone, so that the bar's steps do not draw the whole shell again. */
  function ZoneEntering() {
    const s = zoneLoading.state.value;
    return s && <LoadingOverlay title={s.title} share={s.share} testId="zone-loading" />;
  }

  function MmoShell() {
    const s = social.value;
    const o = online.value;
    const eco = economy.value;
    const end = endgame.value;
    const log = quests.value;
    const panel = hud.screen.value === 'game' ? (eco?.panel.value ?? '') : '';
    const touch = touchMode.value;
    /** The tracker's and the quest sheet's "walk there": the map's auto-walk to the quest's mark. */
    const walkQuest = (quest: number): void => {
      const m = log?.targetOf(quest);
      if (m && !dead.value) walk.goMark(m);
    };
    return (
      <>
        <App
          act={act}
          showTitle={false}
          extras={
            s
              ? {
                  left: (
                    <>
                      <EmberPlate />
                      <DebtsOnMe />
                      <CorrectionsOnMe />
                      <PartyFrame s={s} content={content} />
                      <PetFrames p={pets} />
                      {eco && <CompanionFrame p={companion} e={eco} c={content} />}
                      <SocialLeft
                        s={s}
                        content={content}
                        online={o && <OnlineButton o={o} id="online-chat-button" />}
                      />
                    </>
                  ),
                  center: (
                    <>
                      <SocialCentre s={s} />
                      {hud.screen.value === 'game' && link.value.kind !== 'trying' && <AutoWalkBadge walk={walk} />}
                      {hud.screen.value === 'game' && link.value.kind !== 'trying' && (
                        <AutoHuntBadge onSettings={() => (settingsOpen.value = true)} />
                      )}
                      {/* Touch mode: the first-steps cue is a banner in the top slot with the others (§9.5). */}
                      {touch && log && <GuidePlate q={log} />}
                    </>
                  ),
                  compass: end && hud.screen.value === 'game' && <GoldenHourSign g={end.golden} />,
                  right: (
                    <>
                      {log && <Tracker q={log} onWalk={walkQuest} />}
                      <SocialRight s={s} />
                      {eco && <EconomyBar e={eco} />}
                    </>
                  ),
                  dock: log && (
                    <>
                      {!touch && <GuidePlate q={log} />}
                      <Prompt q={log} onUse={() => zoneHandle?.interact()} />
                    </>
                  ),
                  bar: touchMode.value && <TouchButtons zone={() => zoneHandle} q={log ?? null} act={act} />,
                  skipSlot: touchMode.value
                    ? activeBigSlot(touchSettings.value.bigButton, touchSettings.value.skillButtons)
                    : undefined,
                  under: touchMode.value && hud.screen.value === 'game' && (
                    <TouchStick zone={() => zoneHandle} hitches={hitches} />
                  ),
                }
              : undefined
          }
        />
        {touch && hud.screen.value === 'game' && log && (
          <QuestSheet q={log} onWalk={walkQuest} onJournal={() => act.menu('journal')} />
        )}
        {mapOpen.value && zoneHandle && (
          <ZoneMap
            zoneKey={zoneKey}
            view={view}
            frame={zoneHandle.mapFrame}
            quests={log ?? null}
            walk={walk}
            economy={eco}
            onTravel={(zx, zz) => zoneHandle?.travel(zx, zz)}
            focus={takeMapFocus()}
            onShare={social.value ? () => social.value && shareFromMap(social.value) : undefined}
            content={content}
            onClose={() => (mapOpen.value = false)}
          />
        )}
        {hud.screen.value === 'game' && log && eco && (
          <div id="panels">
            {panel === 'journal' && <JournalPanel q={log} e={eco} />}
            {panel === 'book' && <BookPanel q={log} e={eco} />}
            {panel === 'character' && <CharacterSheetPanel e={eco} c={content} golden={end?.golden} />}
            {panel === 'skills' && <SkillsPanel e={eco} c={content} />}
            <DialogueWindow q={log} e={eco} />
          </div>
        )}
        {hud.screen.value === 'game' && log && <CutsceneOverlay q={log} />}
        {s && <SocialOverlays s={s} content={content} online={o && <OnlineButton o={o} id="online-button" />} />}
        {s && o && <OnlinePanel s={s} o={o} walk={walk} content={content} />}
        {s && <PersonCard s={s} o={o} walk={walk} content={content} />}
        {eco && <EconomyOverlays e={eco} content={content} />}
        {s && eco && <TradeOverlays s={s} e={eco} content={content} />}
        {hud.screen.value === 'game' && eco && panel === 'sage' && <SagePanel e={eco} c={content} />}
        {hud.screen.value === 'game' && eco && <SlotCard e={eco} c={content} />}
        {hud.screen.value === 'game' && eco && panel === 'companion' && (
          <CompanionPanel p={companion} e={eco} c={content} />
        )}
        {eco && end && <EndgameOverlays g={end} e={eco} content={content} />}
        {hud.screen.value === 'title' && (
          <MmoTitle
            step={step.value}
            content={content}
            email={otpEmail.value}
            selectedRealm={selectedRealm.value}
            characters={characters.value}
            busy={busy.value}
            error={error.value}
            cyborgUnlocked={cyborgUnlocked}
            season={season.value}
            journey={journey.value}
            journeyHero={journeyHero.value}
            auth={auth}
            heroStage={heroPreview}
            onSignedIn={async (me) => {
              error.value = '';
              settings.value = loadSettings(me.id);
              initApis();
              await loadHeroes();
              if (api) step.value = 'realm';
              // Right after sign-in: a release already on shows before the player clicks Enter.
              void release.check(false);
            }}
            onSelectRealm={(realm) => {
              selectedRealm.value = realm;
              error.value = '';
              const hasAny = characters.value.some((c) => c.realm === realm);
              step.value = hasAny ? 'heroes' : 'create';
            }}
            onChangeRealm={() => {
              error.value = '';
              step.value = 'realm';
            }}
            onSelectHero={(c) => void enterCharacter(c)}
            onDeleteHero={async (c) => {
              if (!api || !window.confirm(t('mmo.heroes.confirmDelete', { name: c.name }))) return;
              busy.value = true;
              error.value = '';
              try {
                await api.deleteCharacter(c.id);
                await loadHeroes();
              } catch (e) {
                error.value = errorLine(e);
              } finally {
                busy.value = false;
              }
            }}
            onOpenJourney={async (c) => {
              if (!api) return;
              journeyHero.value = c;
              journey.value = null;
              error.value = '';
              step.value = 'journey';
              busy.value = true;
              try {
                journey.value = await api.characterSeason(c.id);
              } catch (e) {
                error.value = errorLine(e);
              } finally {
                busy.value = false;
              }
            }}
            onClaimGoal={async (goal) => {
              const c = journeyHero.value;
              if (!api || !c) return;
              busy.value = true;
              error.value = '';
              try {
                journey.value = await api.claimSeasonGoal(c.id, goal);
              } catch (e) {
                error.value = errorLine(e);
              } finally {
                busy.value = false;
              }
            }}
            onGoCreate={() => {
              error.value = '';
              step.value = 'create';
            }}
            onBackToHeroes={() => {
              error.value = '';
              step.value = 'heroes';
            }}
            onSignOut={() => void doSignOut()}
            onOpenSettings={() => {
              settingsOpen.value = true;
            }}
            onClearError={() => {
              error.value = '';
            }}
            onCreateHero={async (rawName, cls, look) => {
              if (!api) return;
              const trimmed = rawName.trim();
              if (trimmed.length < 3 || trimmed.length > 16) {
                error.value = t('mmo.create.nameInvalid');
                return;
              }
              busy.value = true;
              error.value = '';
              try {
                const avail = await api.checkName(trimmed);
                if (!avail.available) {
                  error.value = t('mmo.create.nameTaken');
                  busy.value = false;
                  return;
                }
                const created = await api.createCharacter({
                  name: avail.name,
                  class: cls,
                  look,
                  seasonal: selectedRealm.value > 0,
                });
                characters.value = [...characters.value, created];
                // enterCharacter() returns at once while busy (the hero row's double-enter guard, PR 104).
                busy.value = false;
                await enterCharacter(created);
              } catch (e) {
                error.value = errorLine(e);
                busy.value = false;
              }
            }}
          />
        )}
        {hud.screen.value === 'game' && menuOpen.value && (
          <div class="scrim" role="dialog" aria-modal="true" aria-label={t('hud.menu.menu')}>
            <div class="plate overlay menu">
              <h2>{t('hud.menu.menu')}</h2>
              <button type="button" class="btn primary" onClick={() => (menuOpen.value = false)}>
                {t('mmo.menu.resume')}
              </button>
              {touchMode.value && touchSettings.value.compactHud && (
                <TouchHudRows
                  menu={act.menu}
                  points={economy.value?.points.value ?? 0}
                  skills={hud.menuAlert.value.split(' ').includes('skills')}
                  close={() => (menuOpen.value = false)}
                />
              )}
              {touchMode.value && social.value && (
                <TouchMenuRows
                  s={social.value}
                  ladders={economy.value ? () => economy.value?.toggle('ladder') : undefined}
                  close={() => (menuOpen.value = false)}
                />
              )}
              {economy.value && (
                <button
                  type="button"
                  class="btn"
                  data-testid="menu-book"
                  onClick={() => {
                    menuOpen.value = false;
                    quests.value?.closeTalk();
                    economy.value?.toggle('book');
                  }}
                >
                  {t('book.title')}
                </button>
              )}
              <button
                type="button"
                class="btn"
                onClick={() => {
                  menuOpen.value = false;
                  settingsOpen.value = true;
                }}
              >
                {t('mmo.settings.title')}
              </button>
              <a
                class="btn"
                href={FACEBOOK_GROUP_URL}
                target="_blank"
                rel="noopener noreferrer"
                data-testid="menu-community"
              >
                {t('community.menu')}
              </a>
              {touchMode.value && !installed() && (
                <button
                  type="button"
                  class="btn"
                  data-testid="menu-install"
                  onClick={() => {
                    menuOpen.value = false;
                    openInstallGuide();
                  }}
                >
                  {t('install.open')}
                </button>
              )}
              <button type="button" class="btn" onClick={() => leaveToTitle('heroes')}>
                {t('mmo.menu.switchHero')}
              </button>
              <button type="button" class="btn danger" onClick={() => void doSignOut()}>
                {t('mmo.menu.signOut')}
              </button>
              {!touchMode.value && (
                <>
                  <h3>{t('keys.title')}</h3>
                  <KeyList />
                </>
              )}
            </div>
          </div>
        )}
        {hud.screen.value === 'game' && dead.value && (
          <div class="mmo-death" role="dialog" aria-modal="true">
            <div class="plate mmo-death-card">
              <h2>{t('mmo.death.title')}</h2>
              <p>{t('mmo.death.sub')}</p>
              <button type="button" class="btn primary" onClick={() => zoneHandle?.respawn()}>
                {t('mmo.death.respawn')}
              </button>
            </div>
          </div>
        )}
        {settingsOpen.value && (
          <SettingsPanel
            settings={settings.value}
            onlyLow={onlyLow.value}
            heroStyles={meshes}
            onChange={(next) => {
              settings.value = next;
              saveSettings(next, auth.currentUserId || undefined);
            }}
            onChangeLang={async (nextLang) => {
              if (auth.token) {
                try {
                  await auth.updateLocale(nextLang);
                } catch {
                  // Still save per-device and reload
                }
              }
              chooseLang(nextLang);
            }}
            onOpenAccount={
              auth.token
                ? () => {
                    settingsOpen.value = false;
                    accountOpen.value = true;
                  }
                : undefined
            }
            onClose={() => {
              settingsOpen.value = false;
            }}
          />
        )}
        {accountOpen.value && <AccountPanel auth={auth} onClose={() => (accountOpen.value = false)} />}
        <ZoneEntering />
        <VersionBanner state={releaseState.value} onRetry={() => release.retry()} />
        {hud.screen.value === 'game' && link.value.kind === 'trying' && <ReconnectBadge state={link.value} />}
        {hud.screen.value === 'game' && link.value.kind === 'lost' && (
          <LinkLostModal onReconnect={() => reconnect.retry()} onReload={() => location.reload()} />
        )}
        <InstallGuide />
        {gfxEnd.value && <GraphicsLost why={gfxEnd.value} />}
      </>
    );
  }

  render(<MmoShell />, hudRoot);

  // Auto sign-in via stored refresh token / access token. The loader waits for it, so the sign-in card does not flash
  // before the realm card.
  if (auth.token || auth.hasRefresh) {
    busy.value = true;
    bootLoader.progress('account', 0.1);
    const me = await auth.restoreSession();
    busy.value = false;
    if (me) {
      bootLoader.progress('account', 0.5);
      settings.value = loadSettings(me.id);
      initApis();
      await loadHeroes();
      step.value = 'realm';
      void release.check(false);
    }
  }
  bootLoader.progress('account', 1);
  sessionChecked.value = true;
}
