//! PvP and PK (`docs/specs/mmo.md` §15): PK modes and their switch timers, [`can_damage`],
//! aggressor flags, PK points and their decay, name colours, area policy, death penalties, town
//! guards, the jail, duels and vendettas. Every check runs on the server; the client only shows
//! colours. Heap-free after [`PvpState::new`].
//!
//! PK points live in the quest log (`QuestLog::pk_points`, the penance quests change them too);
//! this module is the only other writer.

use crate::zone::systems::economy::{self, GoldReason};
use rb_sim_content::combat::BranchPvp;
use rb_sim_content::common::{Element, NpcRole, PvpPolicy, SkillTag};
use rb_sim_content::world::AreaKind;
use rb_sim_math::{len2, sqrt};

use crate::rpg::damage::{AttackerView, DefenderView, HitSpec, resolve_hit};
use crate::rpg::inventory::EquipSlot;
use crate::rpg::stats::xp_to_next;
use crate::zone::state::NONE;
use crate::zone::systems::loot::{self, DropPayload};
use crate::zone::systems::{
    arena, book, combat, minions, news, openings, pets, progression, quests, riders, scrapers,
    soak, tally, tether, zones,
};
use crate::zone::terrain::SiteNpcRole;
use crate::zone::world::{ZoneEvent, ZoneEventKind, ZoneKind, ZoneWorld, event_flags, miss};

/// Below this level a character cannot enter a combat mode and players cannot hurt it (§15.2).
pub const MIN_LEVEL: u8 = 20;
/// Seconds of the Peace → combat channel.
pub const CHANNEL_S: f32 = 10.0;
/// Seconds without a PvP action (and no aggressor flag) before a combat mode may go back to
/// Peace.
pub const PEACE_IDLE_S: f32 = 60.0;
/// Seconds between two switches among the combat modes.
pub const COOLDOWN_S: f32 = 10.0;
/// Seconds of respawn protection (cancelled by attacking).
pub const PROTECT_S: f32 = 5.0;
/// Seconds of the aggressor flag.
pub const AGGRESSOR_S: f32 = 60.0;
/// Online seconds per point of decay outside jail.
pub const DECAY_S: u32 = 2 * 3600;
/// Online seconds per point of decay in jail.
pub const JAIL_DECAY_S: u32 = 600;
/// From these points on: refused by waystones, town vendors and the market clerk; guards attack.
pub const OUTLAW: i16 = 3;
/// From these points on the name is dark red: bigger death penalties and jail by a guard.
pub const DARK_RED: i16 = 5;
/// A lawful kill of a target this many levels lower gives no rewards (outside war zones).
pub const LEVEL_GAP: u8 = 20;
/// Vendettas a character holds at once, and declares per day.
pub const VENDETTAS: usize = 3;
pub const VENDETTA_LEVEL: u8 = 30;
pub const VENDETTA_GOLD: u32 = 500;
pub const VENDETTA_MS: u64 = 30 * 60 * 1000;
/// Duels: invite range, countdown, ring radius, how long an invite stands.
pub const DUEL_RANGE: f32 = 10.0;
pub const DUEL_COUNTDOWN_S: f32 = 3.0;
pub const DUEL_RING: f32 = 20.0;
pub const DUEL_INVITE_S: f32 = 30.0;
/// Guards see red names this close, strike after [`GUARD_NOTICE_S`] in sight, then every
/// [`GUARD_EVERY_S`] for [`GUARD_HIT`] of the maximum life.
pub const GUARD_RANGE: f32 = 14.0;
pub const GUARD_NOTICE_S: f32 = 2.0;
pub const GUARD_EVERY_S: f32 = 1.0;
pub const GUARD_HIT: f32 = 0.2;
/// Seconds a wanderer may hit back at the player that hurt it last (§11.7).
pub const STRIKE_BACK_S: f32 = 10.0;
/// Kills one tick can record (the room saves them as `pk_kills` rows).
pub const MAX_KILLS: usize = 32;
const DAY_MS: u64 = 86_400_000;

/// The PK modes (§15.1); the saved `pk_mode` is the index.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum PkMode {
    #[default]
    Peace = 0,
    Party = 1,
    Guild = 2,
    Faction = 3,
    FreeKill = 4,
}

impl PkMode {
    pub const ALL: [PkMode; 5] = [
        Self::Peace,
        Self::Party,
        Self::Guild,
        Self::Faction,
        Self::FreeKill,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Peace),
            1 => Some(Self::Party),
            2 => Some(Self::Guild),
            3 => Some(Self::Faction),
            4 => Some(Self::FreeKill),
            _ => None,
        }
    }

    /// The web locale key of the mode's name (`apps/web/src/shared/i18n/locales`).
    pub const fn text_key(self) -> &'static str {
        match self {
            Self::Peace => "pk.mode.peace",
            Self::Party => "pk.mode.party",
            Self::Guild => "pk.mode.guild",
            Self::Faction => "pk.mode.faction",
            Self::FreeKill => "pk.mode.freeKill",
        }
    }
}

/// The name colour others see (§15.3). On the wire: `RED_NAME` red, `AGGRESSOR` orange, both
/// dark red.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NameColour {
    White,
    Orange,
    Red,
    DarkRed,
}

/// Why a PvP operation was refused (`flags` of [`ZoneEventKind::PvpRefused`]).
pub mod refused {
    /// Below [`super::MIN_LEVEL`]: no combat mode yet (duels have no floor).
    pub const LEVEL: u8 = 0;
    /// Back to Peace needs a minute without PvP and no aggressor flag.
    pub const ENGAGED: u8 = 1;
    /// The 10 s cooldown between combat modes.
    pub const COOLDOWN: u8 = 2;
    /// Faction mode without a house.
    pub const NO_HOUSE: u8 = 3;
    /// The target is not here, too far, in a safe area or busy.
    pub const TARGET: u8 = 4;
    /// Not enough gold.
    pub const GOLD: u8 = 5;
    /// Three vendettas a day, three at once.
    pub const LIMIT: u8 = 6;
    /// A safe place no other code names (a running event's safe area).
    pub const SAFE: u8 = 7;
    /// A zone that is safe everywhere (Hearthmere): duel at its duel ground, or in the next zones.
    pub const SAFE_ZONE: u8 = 8;
    /// A town or a waystone ring of a zone that fights outside it.
    pub const TOWN: u8 = 9;
    /// A dungeon (or a raid): monsters only.
    pub const DUNGEON: u8 = 10;
    /// The jail.
    pub const JAIL: u8 = 11;
    /// A duel ground holds both duellists or neither: one stands inside, the other outside.
    pub const GROUND: u8 = 12;
    /// Below [`super::VENDETTA_LEVEL`] for a vendetta.
    pub const VENDETTA_LEVEL: u8 = 13;
}

/// What a [`ZoneEventKind::Duel`] event says (`value`).
pub mod duel_code {
    /// `actor` invited `other`.
    pub const INVITED: u32 = 0;
    /// `other` turned it down (or it ran out).
    pub const DECLINED: u32 = 1;
    /// The countdown began; the ring's centre is `x, z`.
    pub const COUNTDOWN: u32 = 2;
    pub const FIGHT: u32 = 3;
    /// `actor` won against `other`.
    pub const WON: u32 = 4;
}

/// What a [`ZoneEventKind::Vendetta`] event says (`value`).
pub mod vendetta_code {
    /// `actor` declared a vendetta on `other`: the room saves it.
    pub const DECLARED: u32 = 0;
    /// `actor` killed its target `other`.
    pub const DONE: u32 = 1;
}

/// Why a kill was lawful ([`PkKill::reason`], the `pk_kills.reason` column).
pub mod kill_reason {
    pub const UNLAWFUL: u8 = 0;
    /// The victim was hostile to the killer under its own mode.
    pub const HOSTILE: u8 = 1;
    pub const AGGRESSOR: u8 = 2;
    pub const VENDETTA: u8 = 3;
    pub const WAR: u8 = 4;
    pub const ARENA: u8 = 5;
}

/// A PvP operation of one avatar (`ZoneCommandKind::Pvp`), run by the next tick's PvP step.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PvpOp {
    Mode(PkMode),
    /// Invite avatar `target` (a slot) to a duel.
    Duel {
        target: u16,
    },
    /// Answer the duel invite of avatar `from`.
    DuelAnswer {
        from: u16,
        accept: bool,
    },
    /// Declare a vendetta on avatar `target`.
    Vendetta {
        target: u16,
    },
}

/// One vendetta: `target` is the [`PvpSlot::key`] of the hunted character.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Vendetta {
    pub target: u64,
    pub until_ms: u64,
}

impl Vendetta {
    pub const EMPTY: Self = Self {
        target: 0,
        until_ms: 0,
    };

    #[inline]
    pub const fn live(&self, now_ms: u64) -> bool {
        self.target != 0 && self.until_ms > now_ms
    }
}

/// Duel state of one avatar.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Duel {
    /// The other duellist (or the invited avatar), or [`NONE`].
    pub with: u16,
    pub phase: DuelPhase,
    /// Seconds left of the invite or the countdown.
    pub t: f32,
    /// The ring's centre.
    pub x: f32,
    pub z: f32,
    /// Accepted inside a duel ground: stepping out of it loses, like leaving the ring.
    pub ground: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DuelPhase {
    None,
    /// This avatar invited `with`.
    Invited,
    Countdown,
    Fight,
}

impl Duel {
    pub const NONE: Self = Self {
        with: NONE,
        phase: DuelPhase::None,
        t: 0.0,
        x: 0.0,
        z: 0.0,
        ground: false,
    };
}

/// What the save gives back to a joined avatar (§15.9). The room sets it with
/// `ZoneWorld::set_pvp`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct PvpRestore {
    /// The saved `pk_mode` (bad values are Peace).
    pub mode: u8,
    /// The saved `pk_decay_s`: online seconds toward the next point of decay.
    pub decay_s: u32,
    /// A stable non-zero number for the character (vendettas name it).
    pub key: u64,
    /// The guild (a stable non-zero number), or 0.
    pub guild: u32,
    /// The guild's house, or [`NONE`].
    pub guild_house: u16,
    pub vendettas: [Vendetta; VENDETTAS],
    /// Played by the wanderers service (issue 116, §11.7): hurt by a player in Free-kill only, whom
    /// it hits back, and in a duel it took; no vendetta or trade either way.
    pub wanderer: bool,
    /// A Scraper (§11.9): a wanderer of the hostile faction. Set only with `wanderer`.
    pub scraper: bool,
}

/// PvP state of one avatar.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PvpSlot {
    pub mode: PkMode,
    /// A Peace → combat switch on its channel.
    pub pending: Option<PkMode>,
    pub channel: f32,
    pub cooldown: f32,
    /// Seconds since the last PvP action (dealt or taken).
    pub idle: f32,
    pub aggressor: f32,
    /// Respawn protection left.
    pub protect: f32,
    /// Seconds until a player's root or stun can take it again (`riders`).
    pub hold_cd: f32,
    /// Ticks toward the next point of decay.
    pub decay_ticks: u32,
    pub key: u64,
    pub guild: u32,
    pub guild_house: u16,
    pub vendettas: [Vendetta; VENDETTAS],
    /// Vendettas declared on `vendetta_day` (unix day).
    pub vendetta_day: u32,
    pub vendetta_count: u8,
    pub duel: Duel,
    /// Seconds a guard has seen it, and until the guard's next blow.
    pub guard_seen: f32,
    pub guard_cd: f32,
    /// Killed by a guard at dark red: goes to the jail once it is back on its feet.
    pub jail: bool,
    /// [`PvpRestore::wanderer`].
    pub wanderer: bool,
    /// [`PvpRestore::scraper`].
    pub scraper: bool,
    /// A wanderer: the player that hurt it last (or [`NONE`]), and the seconds it may still hit back.
    pub struck_by: u16,
    pub struck: f32,
    op: Option<PvpOp>,
}

impl PvpSlot {
    pub const EMPTY: Self = Self {
        mode: PkMode::Peace,
        pending: None,
        channel: 0.0,
        cooldown: 0.0,
        idle: PEACE_IDLE_S,
        aggressor: 0.0,
        protect: 0.0,
        hold_cd: 0.0,
        decay_ticks: 0,
        key: 0,
        guild: 0,
        guild_house: NONE,
        vendettas: [Vendetta::EMPTY; VENDETTAS],
        vendetta_day: 0,
        vendetta_count: 0,
        duel: Duel::NONE,
        guard_seen: 0.0,
        guard_cd: 0.0,
        jail: false,
        wanderer: false,
        scraper: false,
        struck_by: NONE,
        struck: 0.0,
        op: None,
    };
}

/// A player kill of the last tick (§15.9): the room turns it into a `pk_kills` row.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PkKill {
    pub killer: u16,
    pub victim: u16,
    pub lawful: bool,
    pub reason: u8,
    /// Points the killer gained.
    pub points: i16,
}

#[derive(Clone, Debug)]
pub struct PvpState {
    pub(super) per: Vec<PvpSlot>,
    kills: Vec<PkKill>,
}

impl PvpState {
    /// The character key of avatar `a` (0: none): stable over a relog.
    #[inline]
    pub(crate) fn key_of(&self, a: usize) -> u64 {
        self.per.get(a).map_or(0, |s| s.key)
    }

    /// Drops respawn protection (tests strike a fallen and revived avatar again).
    #[cfg(test)]
    pub(crate) fn clear_protection(&mut self, a: usize) {
        self.per[a].protect = 0.0;
    }

    pub(crate) fn new(avatars: usize) -> Self {
        Self {
            per: vec![PvpSlot::EMPTY; avatars],
            kills: Vec::with_capacity(MAX_KILLS),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Joins, saves and reads

pub(crate) fn reset(w: &mut ZoneWorld, a: usize) {
    if let Some(s) = w.pvp.per.get_mut(a) {
        *s = PvpSlot::EMPTY;
    }
}

/// Forgets avatar `a` (it left): duels and invites with it end, and what it put on others.
pub(crate) fn forget(w: &mut ZoneWorld, a: usize) {
    for b in 0..w.pvp.per.len() {
        // Before its slot goes to somebody else, who would get the credit.
        riders::lift(w, a, b);
        if b != a && w.pvp.per[b].duel.with == a as u16 {
            w.pvp.per[b].duel = Duel::NONE;
        }
        if w.pvp.per[b].struck_by == a as u16 {
            w.pvp.per[b].struck_by = NONE;
        }
    }
    reset(w, a);
}

pub(crate) fn restore(w: &mut ZoneWorld, slot: u16, r: &PvpRestore) {
    let a = slot as usize;
    if !w.avatars.used.get(a).copied().unwrap_or(false) {
        return;
    }
    let hz = u32::from(w.cfg.tick_hz);
    let level = w.avatars.sheet[a].level;
    let s = &mut w.pvp.per[a];
    s.mode = PkMode::from_u8(r.mode)
        .filter(|_| level >= MIN_LEVEL)
        .unwrap_or(PkMode::Peace);
    s.decay_ticks = r.decay_s.min(DECAY_S).saturating_mul(hz);
    s.key = r.key;
    s.guild = r.guild;
    s.guild_house = r.guild_house;
    s.vendettas = r.vendettas;
    s.wanderer = r.wanderer;
    s.scraper = r.scraper && r.wanderer;
}

/// Avatar `a` is played by the wanderers service (issue 116).
pub(crate) fn wanderer(w: &ZoneWorld, a: usize) -> bool {
    w.pvp.per.get(a).is_some_and(|s| s.wanderer)
}

pub(crate) fn slot(w: &ZoneWorld, slot: u16) -> Option<&PvpSlot> {
    let a = slot as usize;
    if !w.avatars.used.get(a).copied().unwrap_or(false) {
        return None;
    }
    w.pvp.per.get(a)
}

/// The saved `pk_decay_s` of avatar `a`.
pub(crate) fn decay_s(w: &ZoneWorld, a: usize) -> u32 {
    w.pvp.per.get(a).map_or(0, |s| s.decay_ticks) / u32::from(w.cfg.tick_hz).max(1)
}

pub(crate) fn kills(w: &ZoneWorld) -> &[PkKill] {
    &w.pvp.kills
}

pub(crate) fn latch(w: &mut ZoneWorld, a: usize, op: PvpOp) {
    if let Some(s) = w.pvp.per.get_mut(a) {
        s.op = Some(op);
    }
}

#[inline]
pub(crate) fn points(w: &ZoneWorld, a: usize) -> i16 {
    w.quests.logs.get(a).map_or(0, |l| l.pk_points)
}

/// Red name of [`OUTLAW`] points or more.
#[inline]
pub(crate) fn outlaw(w: &ZoneWorld, a: usize) -> bool {
    points(w, a) >= OUTLAW
}

pub fn name_colour(w: &ZoneWorld, slot: u16) -> NameColour {
    let a = slot as usize;
    let p = points(w, a);
    if p >= DARK_RED {
        NameColour::DarkRed
    } else if p >= 1 {
        NameColour::Red
    } else if w
        .pvp
        .per
        .get(a)
        .is_some_and(|s| s.aggressor > 0.0 || s.mode == PkMode::FreeKill)
    {
        NameColour::Orange
    } else {
        NameColour::White
    }
}

/// Avatar `a` is flagged for PvP: an aggressor, in free-kill mode or fighting a duel. A
/// flagged avatar does not ride (`mmo.md` §13.3).
#[inline]
pub(crate) fn flagged(w: &ZoneWorld, a: usize) -> bool {
    w.pvp.per.get(a).is_some_and(|s| {
        s.aggressor > 0.0 || s.mode == PkMode::FreeKill || s.duel.phase == DuelPhase::Fight
    })
}

/// Avatar `a` is in a fight with players: no free heal from a gear swap (the P5 recompile rule).
#[inline]
pub(crate) fn engaged(w: &ZoneWorld, a: usize) -> bool {
    w.pvp.per.get(a).is_some_and(|s| {
        s.aggressor > 0.0 || s.idle < PEACE_IDLE_S || s.duel.phase == DuelPhase::Fight
    })
}

/// The share of a heal avatar `a` gets: half in a fight with players, once `pvp.json` says so.
#[inline]
pub(crate) fn heal_share(w: &ZoneWorld, a: usize) -> f32 {
    if w.db.pvp.halve_healing && engaged(w, a) {
        0.5
    } else {
        1.0
    }
}

/// No player's root or stun takes avatar `b` now.
#[inline]
pub(crate) fn hold_immune(w: &ZoneWorld, b: usize) -> bool {
    w.pvp.per[b].hold_cd > 0.0
}

/// A player's root or stun took avatar `b`: none does again for `seconds`.
pub(crate) fn held(w: &mut ZoneWorld, b: usize, seconds: f32) {
    w.pvp.per[b].hold_cd = seconds;
}

// ---------------------------------------------------------------------------------------------
// Rules

/// The PvP policy where avatar `a` stands (§15.4): dungeons and raids are `pve`, safe spots
/// (towns, waystone rings) `safe`, then a running event's, an area's or the zone's policy.
pub fn policy(w: &ZoneWorld, a: usize) -> PvpPolicy {
    // An arena match, and an arena event's instance (the Rub-Out, P23): a dungeon that fights
    // while its run is on.
    if w.cfg.arena || quests::arena_instance(w) {
        return PvpPolicy::Arena;
    }
    if w.cfg.kind == ZoneKind::Dungeon || w.cfg.jail {
        return PvpPolicy::Pve;
    }
    if w.avatars.life[a].safe {
        return PvpPolicy::Safe;
    }
    // A house war (§15.7): its members fight under `war` across the whole territory.
    if quests::war_fighting(w, a) {
        return PvpPolicy::War;
    }
    let mv = &w.avatars.mv[a];
    quests::pvp_policy(w, mv.x, mv.z).unwrap_or(PvpPolicy::Normal)
}

#[inline]
fn house(w: &ZoneWorld, a: usize) -> u16 {
    w.quests.logs.get(a).map_or(NONE, |l| l.house)
}

#[inline]
fn same_party(w: &ZoneWorld, a: usize, b: usize) -> bool {
    let p = w.avatars.party[a];
    p != 0 && p == w.avatars.party[b]
}

/// The mode table (§15.1): `a`'s mode lets it hurt `b`.
fn mode_allows(w: &ZoneWorld, a: usize, b: usize) -> bool {
    let (sa, sb) = (&w.pvp.per[a], &w.pvp.per[b]);
    let peace = sb.mode == PkMode::Peace;
    match sa.mode {
        PkMode::Peace => false,
        PkMode::Party => !peace && !same_party(w, a, b),
        PkMode::Guild => {
            !peace
                && !(sa.guild != 0 && sa.guild == sb.guild)
                && !(sa.guild_house != NONE && house(w, b) == sa.guild_house)
        }
        PkMode::Faction => {
            let (ha, hb) = (house(w, a), house(w, b));
            !peace && ha != NONE && hb != NONE && ha != hb
        }
        PkMode::FreeKill => !same_party(w, a, b),
    }
}

/// `a` holds a live vendetta on `b`.
fn hunts(w: &ZoneWorld, a: usize, b: usize) -> bool {
    let key = w.pvp.per[b].key;
    let now = quests::now_ms(w);
    key != 0
        && w.pvp.per[a]
            .vendettas
            .iter()
            .any(|v| v.target == key && v.live(now))
}

fn dueling(w: &ZoneWorld, a: usize, b: usize) -> bool {
    let (da, db) = (&w.pvp.per[a].duel, &w.pvp.per[b].duel);
    da.phase == DuelPhase::Fight
        && db.phase == DuelPhase::Fight
        && da.with == b as u16
        && db.with == a as u16
}

/// War: houses are always hostile (and never earn points); arena: other parties.
fn context(w: &ZoneWorld, a: usize, b: usize) -> Option<u8> {
    match (policy(w, a), policy(w, b)) {
        (PvpPolicy::War, PvpPolicy::War) => {
            let (ha, hb) = (house(w, a), house(w, b));
            (ha != NONE && hb != NONE && ha != hb).then_some(kill_reason::WAR)
        }
        (PvpPolicy::Arena, PvpPolicy::Arena) => {
            (!same_party(w, a, b)).then_some(kill_reason::ARENA)
        }
        _ => None,
    }
}

/// Avatar `a` may hurt avatar `b` (§15.1): area policy, level protection, duel, vendetta, the
/// mode table, then the aggressor flag on `b`. The same check gates every area skill.
pub fn can_damage(w: &ZoneWorld, a: usize, b: usize) -> bool {
    if a == b
        || !w.avatars.used.get(a).copied().unwrap_or(false)
        || !w.avatars.used.get(b).copied().unwrap_or(false)
        || w.avatars.life[a].dead
        || w.avatars.life[b].dead
        || zones::leaving(w, a)
        || zones::leaving(w, b)
        || w.pvp.per[b].protect > 0.0
    {
        return false;
    }
    // A Scraper and the player it is engaged with fight (§11.9), and nobody else with a Scraper.
    if scrapers::involved(w, a, b) {
        return scrapers::may_hurt(w, a, b);
    }
    let bot = w.pvp.per[a].wanderer || w.pvp.per[b].wanderer;
    if bot && (w.pvp.per[a].wanderer == w.pvp.per[b].wanderer || w.cfg.arena) {
        return false;
    }
    // An arena match: only the other side, only while the fight is on.
    if w.cfg.arena {
        return arena::opponents(w, a, b);
    }
    let (pa, pb) = (policy(w, a), policy(w, b));
    if matches!(pa, PvpPolicy::Safe | PvpPolicy::Pve)
        || matches!(pb, PvpPolicy::Safe | PvpPolicy::Pve)
    {
        return false;
    }
    // A duel ground: only the two of an accepted duel, both inside. No open PK, vendetta or
    // aggressor flag reaches in or out, and an area skill spares everyone else.
    if pa == PvpPolicy::Duel || pb == PvpPolicy::Duel {
        return pa == pb && dueling(w, a, b);
    }
    if dueling(w, a, b) {
        return true;
    }
    if pa == PvpPolicy::Arena || pb == PvpPolicy::Arena {
        return !bot && context(w, a, b).is_some();
    }
    if w.avatars.sheet[a].level < MIN_LEVEL || w.avatars.sheet[b].level < MIN_LEVEL {
        return false;
    }
    // A wanderer is hurt as a player in Peace, by Free-kill alone, and hits back for a while (§11.7).
    if bot {
        return if w.pvp.per[a].wanderer {
            let s = &w.pvp.per[a];
            s.struck > 0.0 && s.struck_by == b as u16 && !same_party(w, a, b)
        } else {
            w.pvp.per[a].mode == PkMode::FreeKill && mode_allows(w, a, b)
        };
    }
    if context(w, a, b).is_some() || hunts(w, a, b) || mode_allows(w, a, b) {
        return true;
    }
    w.pvp.per[a].mode != PkMode::Peace && w.pvp.per[b].aggressor > 0.0
}

/// Why hurting (or killing) `b` is lawful for `a`, or `None` (§15.3).
fn lawful(w: &ZoneWorld, a: usize, b: usize) -> Option<u8> {
    if let Some(c) = context(w, a, b) {
        return Some(c);
    }
    if mode_allows(w, b, a) {
        return Some(kill_reason::HOSTILE);
    }
    if w.pvp.per[b].aggressor > 0.0 {
        return Some(kill_reason::AGGRESSOR);
    }
    if hunts(w, a, b) {
        return Some(kill_reason::VENDETTA);
    }
    None
}

// ---------------------------------------------------------------------------------------------
// Hits

/// One hit of avatar `a` on avatar `b` (a skill's arc, missile, blast or area): resolved like a
/// hero hit on a player defender, without statuses or knock (`riders` has those). Returns what it
/// dealt, `None` when it did not land.
#[allow(clippy::too_many_arguments)]
pub(crate) fn hit_avatar(
    w: &mut ZoneWorld,
    a: usize,
    b: usize,
    base: f32,
    element: Element,
    tags: &[SkillTag],
    more: f32,
    crit_bonus: f32,
) -> Option<u32> {
    hit_avatar_up_to(
        w,
        a,
        b,
        base,
        element,
        tags,
        more,
        crit_bonus,
        0.0,
        u32::MAX,
    )
}

/// What the main branch of avatar `a` does in a fight with players (`pvp` of `branches.json`),
/// nothing without one. Monsters never see it.
#[inline]
pub(crate) fn tuning(w: &ZoneWorld, a: usize) -> BranchPvp {
    w.avatars.sheet[a]
        .branches
        .main
        .and_then(|b| w.db.branches.get(b.index()))
        .map_or_else(BranchPvp::default, |d| d.pvp)
}

/// [`hit_avatar`] of a blow that deals `most` at most (`riders::blow_max`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn hit_avatar_up_to(
    w: &mut ZoneWorld,
    a: usize,
    b: usize,
    base: f32,
    element: Element,
    tags: &[SkillTag],
    more: f32,
    crit_bonus: f32,
    crit_more: f32,
    most: u32,
) -> Option<u32> {
    if base <= 0.0 || !can_damage(w, a, b) {
        return None;
    }
    if w.avatars.life[b].invuln > 0.0 {
        combat::miss_avatar(w, b, miss::UNTOUCHED);
        openings::missed_by_avatar(w, b, a);
        return None;
    }
    let (ma, mb) = (w.avatars.mv[a], w.avatars.mv[b]);
    let distance = sqrt(len2(mb.x - ma.x, mb.z - ma.z));
    let res = {
        let ba = &w.avatars.build[a];
        let la = &w.avatars.life[a];
        let att = AttackerView {
            level: w.avatars.sheet[a].level,
            totals: Some(&ba.totals),
            main_mult: ba.derived.main_mult,
            crit_chance: ba.derived.crit_chance,
            crit_mult: ba.derived.crit_mult * (1.0 + crit_more),
            hp_frac: frac(la.hp, la.max_hp),
            is_player: true,
        };
        let d = &w.avatars.build[b].derived;
        let lb = &w.avatars.life[b];
        let dv = DefenderView {
            level: w.avatars.sheet[b].level,
            armor: d.armor,
            resist: d.resist,
            taken: d.taken,
            dodge: d.dodge,
            block: d.block,
            statuses: w.avatars.statuses[b].as_slice(),
            hp_frac: frac(lb.hp, lb.max_hp),
            elite: false,
            is_player: true,
            distance,
        };
        let spec = HitSpec {
            crit_bonus,
            more,
            ..HitSpec::new(base * tuning(w, a).dealt, element, tags, true)
        };
        resolve_hit(w.db, &att, &dv, &spec, &mut w.rng_combat)
    };
    if res.dodged {
        combat::miss_avatar(w, b, miss::DODGED);
        return None;
    }
    pets::note_foe(w, a, b as u16);
    pets::note_foe(w, b, a as u16);
    let mut flags = event_flags::FROM_AVATAR;
    if res.crit {
        flags |= event_flags::CRIT;
    }
    if res.blocked {
        flags |= event_flags::BLOCKED;
    }
    let amount = soak::guard(w, b, (ma.x, ma.z), res.amount, false).min(most);
    land(w, a, b, amount, element, flags);
    tally::touch(w, a, tally::Debtor::Avatar(b as u16));
    Some(amount)
}

/// What every damage of a player on a player ends in: avatar `b` takes `amount` from avatar `a`
/// (the caller asked [`can_damage`]), a duel stops at 1 life, and `a` acted.
pub(crate) fn land(
    w: &mut ZoneWorld,
    a: usize,
    b: usize,
    amount: u32,
    element: Element,
    flags: u8,
) {
    let duel = dueling(w, a, b);
    let amount = scrapers::blow(w, a, b, amount);
    // A shared line (`tether`) takes its part of a blow first.
    let mut amount = if flags & event_flags::DOT == 0 {
        tether::share_avatar(w, b, amount, a as u16, element, flags)
    } else {
        amount
    };
    // What `b`'s branch takes of it, after the cap on a blow.
    let taken = tuning(w, b).taken;
    if amount > 0 && taken < 1.0 {
        amount = ((amount as f32 * taken).round() as u32).max(1);
    }
    // A duel stops at 1 life: a blow that would take the rest ends it (life may be fractional,
    // so `hp <= 1` alone can miss the end).
    let mut finished = false;
    if duel {
        let l = &w.avatars.life[b];
        let room = (l.hp + l.barrier - 1.0).max(0.0);
        finished = amount as f32 >= room;
        amount = amount.min(room as u32);
    }
    acted(w, a, b);
    // A blow dealt is combat too (§13.3); `damage_avatar` marks only the one hurt.
    progression::mark_combat(w, a);
    combat::damage_avatar(w, b, amount, a as u16, element, flags);
    if duel && (finished || w.avatars.life[b].hp <= 1.0) {
        end_duel(w, a, b);
    }
}

/// One hit of a companion of avatar `a` on avatar `b` (`pets`): the same gate as every PvP hit
/// ([`can_damage`]: area policy, safe spots, level floor, duel, PK modes), the owner takes the
/// aggressor flag and the kill, and a duel stops at 1 hp. `base` is already scaled for PvP; the hit
/// is the shared minion hit ([`minions::attacker`]), and takes `cap` at most. True when it landed.
#[allow(clippy::too_many_arguments)]
pub(crate) fn pet_hit_avatar(
    w: &mut ZoneWorld,
    a: usize,
    b: usize,
    base: f32,
    element: Element,
    x: f32,
    z: f32,
    hp_frac: f32,
    cap: u32,
) -> bool {
    if base <= 0.0 || !can_damage(w, a, b) {
        return false;
    }
    if w.avatars.life[b].invuln > 0.0 {
        combat::miss_avatar(w, b, miss::UNTOUCHED);
        return false;
    }
    let mb = w.avatars.mv[b];
    let distance = sqrt(len2(mb.x - x, mb.z - z));
    let res = {
        let att = minions::attacker(&w.avatars, a, hp_frac);
        let d = &w.avatars.build[b].derived;
        let lb = &w.avatars.life[b];
        let dv = DefenderView {
            level: w.avatars.sheet[b].level,
            armor: d.armor,
            resist: d.resist,
            taken: d.taken,
            dodge: d.dodge,
            block: d.block,
            statuses: w.avatars.statuses[b].as_slice(),
            hp_frac: frac(lb.hp, lb.max_hp),
            elite: false,
            is_player: true,
            distance,
        };
        let spec = HitSpec::new(base * tuning(w, a).dealt, element, &minions::TAGS, true);
        resolve_hit(w.db, &att, &dv, &spec, &mut w.rng_combat)
    };
    if res.dodged {
        combat::miss_avatar(w, b, miss::DODGED);
        return false;
    }
    pets::note_foe(w, b, a as u16);
    let mut flags = event_flags::FROM_AVATAR;
    if res.blocked {
        flags |= event_flags::BLOCKED;
    }
    let amount = soak::guard(w, b, (x, z), res.amount.min(cap), false);
    land(w, a, b, amount, element, flags);
    true
}

#[inline]
fn frac(hp: f32, max: f32) -> f32 {
    if max > 0.0 { hp / max } else { 0.0 }
}

/// `a` hit `b`: both are in a PvP fight, `a` loses its respawn protection and, when `b` was not
/// a lawful target, is flagged. With a Scraper it is no PvP fight: only the protection goes.
pub(crate) fn acted(w: &mut ZoneWorld, a: usize, b: usize) {
    if scrapers::struck(w, a, b) {
        w.pvp.per[a].protect = 0.0;
        return;
    }
    let duel = dueling(w, a, b);
    let aggress = !duel && lawful(w, a, b).is_none();
    if !duel && w.pvp.per[b].wanderer {
        w.pvp.per[b].struck_by = a as u16;
        w.pvp.per[b].struck = STRIKE_BACK_S;
    }
    let s = &mut w.pvp.per[a];
    s.idle = 0.0;
    s.protect = 0.0;
    if aggress {
        s.aggressor = AGGRESSOR_S;
    }
    w.pvp.per[b].idle = 0.0;
}

/// Avatar `a` took damage from anything: a Peace → combat channel breaks.
pub(crate) fn hurt(w: &mut ZoneWorld, a: usize) {
    let Some(s) = w.pvp.per.get_mut(a) else {
        return;
    };
    if let Some(m) = s.pending.take() {
        s.channel = 0.0;
        mode_event(w, a, m, 2);
    }
}

/// Avatar `b` fell to avatar `a` (`damage_avatar`, before `fall`): lawfulness, points, the
/// victim's penalties, vendettas and the quest event. A kill with a Scraper in it is none of that
/// (`scrapers::fell`). One with a wanderer in it costs its points and pays nothing: no record, no
/// quest event (§11.7).
pub(crate) fn on_kill(w: &mut ZoneWorld, a: usize, b: usize) {
    if a >= w.avatars.used.len() || !w.avatars.used[a] || scrapers::involved(w, a, b) {
        return;
    }
    let why = lawful(w, a, b);
    let war = matches!(why, Some(kill_reason::WAR | kill_reason::ARENA));
    let mut gained = 0;
    if why.is_none() {
        let massacre = w.pvp.per[a].mode == PkMode::FreeKill && w.pvp.per[b].mode == PkMode::Peace;
        gained = if massacre { 2 } else { 1 };
        add_points(w, a, gained);
    }
    let bot = wanderer(w, a) || wanderer(w, b);
    if !bot && w.pvp.kills.len() < MAX_KILLS {
        w.pvp.kills.push(PkKill {
            killer: a as u16,
            victim: b as u16,
            lawful: why.is_some(),
            reason: why.unwrap_or(kill_reason::UNLAWFUL),
            points: gained,
        });
    }
    let mv = w.avatars.mv[b];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::PkKill, a as u16, b as u16)
            .at(mv.x, mv.z)
            .value(gained as u16 as u32)
            .flags(why.unwrap_or(kill_reason::UNLAWFUL)),
    );
    // A vendetta ends with the kill.
    let key = w.pvp.per[b].key;
    let mut done = false;
    for v in &mut w.pvp.per[a].vendettas {
        if key != 0 && v.target == key {
            *v = Vendetta::EMPTY;
            done = true;
        }
    }
    if done {
        w.events.push(
            ZoneEvent::new(ZoneEventKind::Vendetta, a as u16, b as u16).value(vendetta_code::DONE),
        );
    }
    let gap =
        !war && w.avatars.sheet[a].level >= w.avatars.sheet[b].level.saturating_add(LEVEL_GAP);
    if why.is_some() && !gap && !bot {
        let (ha, hb) = (house(w, a), house(w, b));
        let mut e = quests::QuestEvent::new(quests::Ev::PvpKill, a as u16, b as u16);
        e.b = u16::from(ha != NONE && hb != NONE && ha != hb);
        e.x = mv.x;
        e.z = mv.z;
        quests::external(w, e);
    }
    if !war {
        // A wanderer takes no player's items: what it makes one drop is everybody's at once.
        let killer = if wanderer(w, a) { NONE } else { a as u16 };
        penalise(w, b, killer);
    }
}

/// Avatar `a` fell to a guard: the red penalties, and jail at dark red.
pub(crate) fn on_guard_kill(w: &mut ZoneWorld, a: usize) {
    penalise(w, a, NONE);
    if points(w, a) >= DARK_RED && !w.cfg.jail {
        w.pvp.per[a].jail = true;
    }
}

/// The death penalties of a red name (§15.5): `points %` of the level's xp, and a
/// `10 % × points` chance per equipped item that is not bound to drop as loot: `killer`'s for
/// [`loot::PK_PRIORITY`] seconds, then public ([`NONE`] for a guard: public at once).
fn penalise(w: &mut ZoneWorld, b: usize, killer: u16) {
    let p = points(w, b);
    if p <= 0 {
        return;
    }
    let level = w.avatars.sheet[b].level;
    let lose = (u64::from(xp_to_next(level)) * p as u64 / 100) as u32;
    let pr = &mut w.avatars.progress[b];
    pr.xp = pr.xp.saturating_sub(lose);
    let (cap, max_items) = if p >= DARK_RED { (0.5, 4) } else { (1.0, 2) };
    let chance = (0.1 * f32::from(p)).min(cap);
    let mv = w.avatars.mv[b];
    let mut dropped = 0;
    for slot in EquipSlot::ALL {
        if dropped >= max_items {
            break;
        }
        let Some(item) = w.avatars.sheet[b].inventory.equipment.get(slot).copied() else {
            continue;
        };
        if item.bound || w.rng_loot.next_f32() >= chance {
            continue;
        }
        w.avatars.sheet[b].inventory.equipment.take(slot);
        loot::scatter_pk(w, DropPayload::Item(item), b as u16, killer, mv.x, mv.z);
        dropped += 1;
    }
    if dropped > 0 {
        w.avatars.dirty[b] = true;
    }
}

pub(crate) fn add_points(w: &mut ZoneWorld, a: usize, d: i16) {
    quests::add_pk_points(w, a, d);
}

/// Avatar `a` respawned: players cannot touch it for [`PROTECT_S`].
pub(crate) fn revived(w: &mut ZoneWorld, a: usize) {
    if let Some(s) = w.pvp.per.get_mut(a) {
        s.protect = PROTECT_S;
    }
}

// ---------------------------------------------------------------------------------------------
// The step

/// Forgets the kills of the tick before. A tick starts with it: blows and statuses kill before
/// [`run`], and the room reads [`kills`] once the tick is over.
pub(crate) fn begin(w: &mut ZoneWorld) {
    w.pvp.kills.clear();
    news::begin(w);
    book::begin(w);
}

/// Operations, timers, decay, duels, guards and jail transfers, after the status step.
pub fn run(w: &mut ZoneWorld) {
    let dt = w.dt;
    let hz = u32::from(w.cfg.tick_hz).max(1);
    let per_point = if w.cfg.jail { JAIL_DECAY_S } else { DECAY_S } * hz;
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        if let Some(op) = w.pvp.per[a].op.take()
            && !w.avatars.life[a].dead
            && !zones::leaving(w, a)
        {
            run_op(w, a, op);
        }
        let dead = w.avatars.life[a].dead;
        let s = &mut w.pvp.per[a];
        s.cooldown = (s.cooldown - dt).max(0.0);
        s.aggressor = (s.aggressor - dt).max(0.0);
        s.idle = (s.idle + dt).min(PEACE_IDLE_S);
        if !dead {
            s.protect = (s.protect - dt).max(0.0);
        }
        s.guard_cd = (s.guard_cd - dt).max(0.0);
        s.hold_cd = (s.hold_cd - dt).max(0.0);
        s.struck = (s.struck - dt).max(0.0);
        if let Some(m) = s.pending {
            s.channel -= dt;
            if s.channel <= 0.0 {
                s.pending = None;
                s.channel = 0.0;
                s.mode = m;
                s.cooldown = COOLDOWN_S;
                mode_event(w, a, m, 0);
            }
        }
        // Decay: online time with points.
        if points(w, a) > 0 {
            let s = &mut w.pvp.per[a];
            s.decay_ticks += 1;
            if s.decay_ticks >= per_point {
                s.decay_ticks = 0;
                add_points(w, a, -1);
            }
        } else {
            w.pvp.per[a].decay_ticks = 0;
        }
        step_duel(w, a);
        if !dead {
            guard(w, a, dt);
        }
        if w.pvp.per[a].jail && !w.avatars.life[a].dead && !zones::leaving(w, a) {
            w.pvp.per[a].jail = false;
            zones::send_to_jail(w, a);
        }
    }
}

fn mode_event(w: &mut ZoneWorld, a: usize, m: PkMode, code: u8) {
    let mv = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::PkMode, a as u16, NONE)
            .at(mv.x, mv.z)
            .value(m as u32)
            .flags(code),
    );
}

fn refuse(w: &mut ZoneWorld, a: usize, why: u8) {
    let mv = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::PvpRefused, a as u16, NONE)
            .at(mv.x, mv.z)
            .flags(why),
    );
}

fn run_op(w: &mut ZoneWorld, a: usize, op: PvpOp) {
    match op {
        PvpOp::Mode(m) => switch(w, a, m),
        PvpOp::Duel { target } => invite(w, a, target as usize),
        PvpOp::DuelAnswer { from, accept } => answer(w, a, from as usize, accept),
        PvpOp::Vendetta { target } => declare(w, a, target as usize),
    }
}

/// A mode switch (§15.1): Peace → combat after a 10 s channel, combat → Peace after a quiet
/// minute without the flag, 10 s between combat modes; a safe area or a duel ground skips the
/// channel and the cooldown.
fn switch(w: &mut ZoneWorld, a: usize, m: PkMode) {
    let safe = matches!(policy(w, a), PvpPolicy::Safe | PvpPolicy::Duel);
    let s = w.pvp.per[a];
    if m == s.mode {
        if let Some(p) = s.pending {
            w.pvp.per[a].pending = None;
            mode_event(w, a, p, 2);
        }
        return;
    }
    if m != PkMode::Peace && w.avatars.sheet[a].level < MIN_LEVEL {
        return refuse(w, a, refused::LEVEL);
    }
    if m == PkMode::Faction && house(w, a) == NONE {
        return refuse(w, a, refused::NO_HOUSE);
    }
    if m == PkMode::Peace {
        if s.aggressor > 0.0 || s.idle < PEACE_IDLE_S {
            return refuse(w, a, refused::ENGAGED);
        }
        let st = &mut w.pvp.per[a];
        st.mode = m;
        st.pending = None;
        return mode_event(w, a, m, 0);
    }
    if s.mode == PkMode::Peace && !safe {
        let st = &mut w.pvp.per[a];
        st.pending = Some(m);
        st.channel = CHANNEL_S;
        return mode_event(w, a, m, 1);
    }
    if s.mode != PkMode::Peace && s.cooldown > 0.0 && !safe {
        return refuse(w, a, refused::COOLDOWN);
    }
    let st = &mut w.pvp.per[a];
    st.mode = m;
    st.pending = None;
    st.cooldown = COOLDOWN_S;
    mode_event(w, a, m, 0);
}

fn in_reach(w: &ZoneWorld, a: usize, b: usize, r: f32) -> bool {
    let (ma, mb) = (&w.avatars.mv[a], &w.avatars.mv[b]);
    len2(ma.x - mb.x, ma.z - mb.z) <= r * r
}

fn available(w: &ZoneWorld, b: usize) -> bool {
    w.avatars.used.get(b).copied().unwrap_or(false)
        && !w.avatars.life[b].dead
        && !zones::leaving(w, b)
}

/// Why a duel between `a` (who asks or answers) and `b` cannot start where they stand, or `None`.
/// `a`'s own place speaks first, then a duel ground that holds only one of them, then `b`'s place.
fn duel_refusal(w: &ZoneWorld, a: usize, b: usize) -> Option<u8> {
    let (pa, pb) = (policy(w, a), policy(w, b));
    if matches!(pa, PvpPolicy::Safe | PvpPolicy::Pve) {
        return Some(place_refusal(w, a));
    }
    if (pa == PvpPolicy::Duel) != (pb == PvpPolicy::Duel) {
        return Some(refused::GROUND);
    }
    if matches!(pb, PvpPolicy::Safe | PvpPolicy::Pve) {
        return Some(place_refusal(w, b));
    }
    None
}

/// Why nobody fights where avatar `a` stands (its policy is `safe` or `pve`): the refusal that
/// tells the player where to go instead.
pub(crate) fn place_refusal(w: &ZoneWorld, a: usize) -> u8 {
    if w.cfg.jail {
        return refused::JAIL;
    }
    if w.cfg.kind == ZoneKind::Dungeon {
        return refused::DUNGEON;
    }
    if quests::zone_pvp(w) == Some(PvpPolicy::Safe) {
        return refused::SAFE_ZONE;
    }
    if w.avatars.life[a].safe {
        return refused::TOWN;
    }
    let mv = &w.avatars.mv[a];
    match quests::pvp_area_kind(w, mv.x, mv.z) {
        Some(AreaKind::Town | AreaKind::Market | AreaKind::Waystone) => refused::TOWN,
        Some(AreaKind::Dungeon) => refused::DUNGEON,
        _ => refused::SAFE,
    }
}

fn invite(w: &mut ZoneWorld, a: usize, b: usize) {
    // A wanderer never asks; asking one goes through (§11.7), and a Scraper never accepts.
    if a == b || wanderer(w, a) || !available(w, b) || !in_reach(w, a, b, DUEL_RANGE) {
        return refuse(w, a, refused::TARGET);
    }
    if w.pvp.per[a].duel.phase != DuelPhase::None && w.pvp.per[a].duel.phase != DuelPhase::Invited
        || matches!(
            w.pvp.per[b].duel.phase,
            DuelPhase::Countdown | DuelPhase::Fight
        )
    {
        return refuse(w, a, refused::TARGET);
    }
    if let Some(why) = duel_refusal(w, a, b) {
        return refuse(w, a, why);
    }
    w.pvp.per[a].duel = Duel {
        with: b as u16,
        phase: DuelPhase::Invited,
        t: DUEL_INVITE_S,
        ..Duel::NONE
    };
    w.events
        .push(ZoneEvent::new(ZoneEventKind::Duel, a as u16, b as u16).value(duel_code::INVITED));
}

fn answer(w: &mut ZoneWorld, b: usize, a: usize, accept: bool) {
    let invited = available(w, a)
        && w.pvp.per[a].duel.phase == DuelPhase::Invited
        && w.pvp.per[a].duel.with == b as u16;
    if !invited || accept && (wanderer(w, a) || scrapers::is(w, b)) {
        return refuse(w, b, refused::TARGET);
    }
    if !accept {
        w.pvp.per[a].duel = Duel::NONE;
        w.events.push(
            ZoneEvent::new(ZoneEventKind::Duel, b as u16, a as u16).value(duel_code::DECLINED),
        );
        return;
    }
    if !in_reach(w, a, b, DUEL_RANGE)
        || matches!(
            w.pvp.per[b].duel.phase,
            DuelPhase::Countdown | DuelPhase::Fight
        )
    {
        return refuse(w, b, refused::TARGET);
    }
    // Where both stand now, not where they stood at the invite: the invite stays open.
    if let Some(why) = duel_refusal(w, b, a) {
        return refuse(w, b, why);
    }
    let ground = policy(w, b) == PvpPolicy::Duel;
    let (ma, mb) = (w.avatars.mv[a], w.avatars.mv[b]);
    let (x, z) = ((ma.x + mb.x) * 0.5, (ma.z + mb.z) * 0.5);
    let duel = |with: usize| Duel {
        with: with as u16,
        phase: DuelPhase::Countdown,
        t: DUEL_COUNTDOWN_S,
        x,
        z,
        ground,
    };
    w.pvp.per[a].duel = duel(b);
    w.pvp.per[b].duel = duel(a);
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Duel, a as u16, b as u16)
            .at(x, z)
            .value(duel_code::COUNTDOWN),
    );
}

/// Countdown, the ring, a partner gone; the lower slot of a pair speaks for both.
fn step_duel(w: &mut ZoneWorld, a: usize) {
    let dt = w.dt;
    let d = w.pvp.per[a].duel;
    match d.phase {
        DuelPhase::None => {}
        DuelPhase::Invited => {
            let t = d.t - dt;
            if t <= 0.0 || !available(w, d.with as usize) {
                w.pvp.per[a].duel = Duel::NONE;
                w.events.push(
                    ZoneEvent::new(ZoneEventKind::Duel, d.with, a as u16)
                        .value(duel_code::DECLINED),
                );
            } else {
                w.pvp.per[a].duel.t = t;
            }
        }
        DuelPhase::Countdown | DuelPhase::Fight => {
            let b = d.with as usize;
            if !available(w, b) || w.avatars.life[a].dead {
                // The other left or a monster got one of them: no winner.
                w.pvp.per[a].duel = Duel::NONE;
                if let Some(o) = w.pvp.per.get_mut(b)
                    && o.duel.with == a as u16
                {
                    o.duel = Duel::NONE;
                }
                return;
            }
            let mv = w.avatars.mv[a];
            if len2(mv.x - d.x, mv.z - d.z) > DUEL_RING * DUEL_RING
                || d.ground && policy(w, a) != PvpPolicy::Duel
            {
                return end_duel(w, b, a);
            }
            if d.phase == DuelPhase::Countdown {
                let t = d.t - dt;
                w.pvp.per[a].duel.t = t;
                if t <= 0.0 {
                    w.pvp.per[a].duel.phase = DuelPhase::Fight;
                    if a < b {
                        w.events.push(
                            ZoneEvent::new(ZoneEventKind::Duel, a as u16, b as u16)
                                .at(d.x, d.z)
                                .value(duel_code::FIGHT),
                        );
                    }
                }
            }
        }
    }
}

/// `winner` beat `loser` (1 hp, out of the ring or out of the duel ground): no death, no penalty, no points.
fn end_duel(w: &mut ZoneWorld, winner: usize, loser: usize) {
    w.pvp.per[winner].duel = Duel::NONE;
    w.pvp.per[loser].duel = Duel::NONE;
    // What they put on each other goes with the duel.
    riders::lift(w, winner, loser);
    riders::lift(w, loser, winner);
    news::duel_won(w, winner, loser);
    book::on_duel(w, winner, loser);
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Duel, winner as u16, loser as u16).value(duel_code::WON),
    );
}

fn declare(w: &mut ZoneWorld, a: usize, b: usize) {
    if w.avatars.sheet[a].level < VENDETTA_LEVEL {
        return refuse(w, a, refused::VENDETTA_LEVEL);
    }
    if a == b || !available(w, b) || w.pvp.per[b].key == 0 || wanderer(w, a) || wanderer(w, b) {
        return refuse(w, a, refused::TARGET);
    }
    let now = quests::now_ms(w);
    let day = (now / DAY_MS) as u32;
    let s = &mut w.pvp.per[a];
    if s.vendetta_day != day {
        s.vendetta_day = day;
        s.vendetta_count = 0;
    }
    let key = w.pvp.per[b].key;
    let s = &w.pvp.per[a];
    let free = s.vendettas.iter().position(|v| !v.live(now));
    let already = s.vendettas.iter().any(|v| v.target == key && v.live(now));
    let (Some(free), false) = (free, already) else {
        return refuse(w, a, refused::LIMIT);
    };
    if usize::from(s.vendetta_count) >= VENDETTAS {
        return refuse(w, a, refused::LIMIT);
    }
    if w.goods[a].gold < VENDETTA_GOLD {
        return refuse(w, a, refused::GOLD);
    }
    w.goods[a].gold -= VENDETTA_GOLD;
    economy::note(w, a, GoldReason::Vendetta, -i64::from(VENDETTA_GOLD));
    let until_ms = now + VENDETTA_MS;
    let s = &mut w.pvp.per[a];
    s.vendetta_count += 1;
    s.vendettas[free] = Vendetta {
        target: key,
        until_ms,
    };
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Vendetta, a as u16, b as u16)
            .value(vendetta_code::DECLARED)
            .ab((until_ms / 1000) as f32, 0.0),
    );
}

/// Town guards (content `guard` NPCs and site wardens) strike red names of [`OUTLAW`] points
/// in safe areas.
fn guard(w: &mut ZoneWorld, a: usize, dt: f32) {
    let s = w.pvp.per[a];
    let watched = outlaw(w, a)
        && w.avatars.life[a].safe
        && s.protect <= 0.0
        && w.avatars.life[a].invuln <= 0.0
        && !zones::leaving(w, a)
        && guard_near(w, a);
    if !watched {
        w.pvp.per[a].guard_seen = 0.0;
        return;
    }
    let st = &mut w.pvp.per[a];
    st.guard_seen += dt;
    if st.guard_seen < GUARD_NOTICE_S || st.guard_cd > 0.0 {
        return;
    }
    st.guard_cd = GUARD_EVERY_S;
    let amount = (w.avatars.life[a].max_hp * GUARD_HIT).ceil().max(1.0) as u32;
    combat::damage_avatar(
        w,
        a,
        amount,
        NONE,
        Element::Physical,
        event_flags::FROM_GUARD,
    );
}

fn guard_near(w: &ZoneWorld, a: usize) -> bool {
    let mv = &w.avatars.mv[a];
    w.npcs.list.iter().any(|n| {
        let is_guard = match n.npc.and_then(|id| w.db.npcs.get(id.index())) {
            Some(def) => def.role == NpcRole::Guard,
            None => n.role == SiteNpcRole::Warden as u8,
        };
        is_guard && len2(n.x - mv.x, n.z - mv.z) < GUARD_RANGE * GUARD_RANGE
    })
}

pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        let s = &w.pvp.per[a];
        h.u32(s.mode as u32 | s.pending.map_or(0xFF, |m| m as u32) << 8);
        h.f32(s.channel);
        h.f32(s.aggressor);
        h.f32(s.protect);
        h.f32(s.hold_cd);
        if s.struck > 0.0 {
            h.u32(u32::from(s.struck_by));
            h.f32(s.struck);
        }
        h.u32(s.decay_ticks);
        h.u32(
            u32::from(s.duel.with) | (s.duel.phase as u32) << 16 | u32::from(s.duel.ground) << 24,
        );
        h.f32(s.duel.t);
    }
    h.u32(w.pvp.kills.len() as u32);
}

#[cfg(test)]
mod tests;
