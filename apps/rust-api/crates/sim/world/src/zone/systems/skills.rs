// Ported from Brushwild (MIT) src/game/systems/skills.ts, controls.ts (`useSlot`) and player.ts
// (`drink`) — see THIRD_PARTY_NOTICES.md
//! Skills (`docs/specs/mmo.md` §8.3 steps 2 and 5): latched cast, evade and tonic actions, the
//! cast itself (cost, cooldown, cast bonuses, aim), the input buffer, the queued skill of a
//! pursued target and the build's triggers. The behaviours, the pending-action queue's actions
//! and the missiles and areas are in [`behaviors`]; the written words are in [`glyphs`].
//!
//! [`Skills`] holds all of it, sized once in `ZoneWorld::new`.

use rb_sim_content::ContentDb;
use rb_sim_content::combat::{Anim, Behavior, SkillDef, Target, TriggerOn, When};
use rb_sim_content::common::{Element, SkillCategory, SkillTag};
use rb_sim_content::ids::{ParamId, SkillId, StatusId};
use rb_sim_math::{len2, sin_cos, sqrt};

use crate::StateHasher;
use crate::rpg::build::{CompiledParams, MAX_TRIGGER_RULES, TriggerRule};
use crate::rpg::items::ResolvedTriggerAction;
use crate::rpg::rng_chance;
use crate::rpg::tree::BAR_SIZE;
use crate::zone::state::{AvatarAct, Cast, MonsterRef, NONE, Statuses};
use crate::zone::systems::ally_effects;
use crate::zone::systems::behaviors::DashMove;
use crate::zone::systems::behaviors::{self, Area, Blast, Dash, Partner, Pending, Shot, Trap};
use crate::zone::systems::ember;
use crate::zone::systems::footwork::{self, Foot};
use crate::zone::systems::glyphs::{self, Glyph, MAX_GLYPHS, Pen, Word};
use crate::zone::systems::laid::Laid;
use crate::zone::systems::movement::{AVATAR_RADIUS, AvatarMove, yaw_from_dir};
use crate::zone::systems::openings::{self, Openings};
use crate::zone::systems::placed::{self, Marks};
use crate::zone::systems::rods::{self, Crossings};
use crate::zone::systems::shell::Shells;
use crate::zone::systems::soak::{self, Brace};
use crate::zone::systems::stride::Strides;
use crate::zone::systems::switches::{self, SwitchState};
use crate::zone::systems::tally::{self, Tally};
use crate::zone::systems::tether::{self, Tethers};
use crate::zone::systems::wave::Waves;
use crate::zone::systems::{
    combat, monster_ref_live, mounts, pets, pvp, resource, run_cast, scrapers, status,
};
use crate::zone::world::{NO_PARAM, ZoneError, ZoneEvent, ZoneEventKind, ZoneWorld};

/// Cooldown entries per avatar, indexed by the skill's position among its class's skills.
pub const SKILL_SLOTS: usize = 24;
/// The pending-action queue (§8.1).
pub const MAX_PENDING: usize = 2048;
/// Avatar missiles, delayed blasts, lingering areas and traps: 1 024 together (§8.2).
pub const MAX_SHOTS: usize = 512;
pub const MAX_BLASTS: usize = 256;
pub const MAX_AREAS: usize = 128;
pub const MAX_TRAPS: usize = 128;
/// Kills near which a foe may still show through as a soldier, waiting one tick.
pub(crate) const MAX_SHOWN: usize = 32;
/// A cast pressed during a wind-up is kept this long (`BUFFER`).
pub const INPUT_BUFFER: f32 = 0.3;
/// `EVADE`.
pub const EVADE_DISTANCE: f32 = 4.2;
pub const EVADE_SPEED: f32 = 22.0;
pub const EVADE_INVULN: f32 = 0.32;
pub const EVADE_COOLDOWN: f32 = 4.0;
/// The server takes an evade this much before its cooldown ends: the client counts the same
/// cooldown, and a press it already shows as a roll is not refused for a few ticks of network
/// delay. What was left is added to the next cooldown ([`evade_cooldown`]), so the average rate
/// cannot rise.
pub const EVADE_GRACE: f32 = 0.15;
/// An evade pressed this long before it may start waits and starts on the first tick it may.
/// The time does not run during a dash, which the evade then follows.
pub const EVADE_BUFFER: f32 = 0.25;
/// Seconds between two tonics: long enough that chugging cannot outheal a fight.
pub const TONIC_COOLDOWN: f32 = 2.0;
/// Extra tonic strength per potion tier (tier 4 is x1.4).
pub const TONIC_TIER_STEP: f32 = 0.10;
/// The healing tonic's instant heal, a fraction of max life (x `potion_power` x tier).
pub const TONIC_HEAL: f32 = 0.35;
/// The healing tonic's `mending` over [`TONIC_MEND_SECONDS`], a fraction of max life (x `potion_power` x tier).
pub const TONIC_MEND: f32 = 0.15;
pub const TONIC_MEND_SECONDS: f32 = 3.0;
/// The resource tonic restores this fraction of the max resource at once (x `potion_power` x tier): the healing
/// tonic's whole worth, since it has no mend.
pub const TONIC_RESOURCE: f32 = TONIC_HEAL + TONIC_MEND;
/// The reference's default `aimAssist` setting: how much the facing weighs against distance.
pub const AIM_ASSIST: f32 = 0.6;
/// A cast command may name a target this far away at most (§16.3).
pub const MAX_TARGET_RANGE: f32 = 40.0;
/// A cast command's point must be this close to the origin on both axes; far larger than any
/// zone, and small enough that distances cannot overflow.
const MAX_COORDINATE: f32 = 1.0e6;

/// A cast with no target in [`Cast::target`].
const NO_TARGET: MonsterRef = MonsterRef {
    slot: NONE,
    generation: 0,
};

/// The two tonics of the hotbar (R and F). Both draw from the saved tonic count.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Tonic {
    /// Heals at once and mends for 3 seconds (the reference's tonic).
    Healing = 0,
    /// Restores the class resource.
    Resource = 1,
}

/// "Cast bar slot `slot`" with what the client pointed at.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CastRequest {
    pub slot: u8,
    pub target: Option<MonsterRef>,
    /// The ground point under the cursor.
    pub point: Option<(f32, f32)>,
}

/// An evade toward `(x, z)` that has not started: dropped once `left` more ticks refused it. The
/// server keeps one per avatar, and the client one for the own avatar.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct EvadeWish {
    pub x: f32,
    pub z: f32,
    pub left: u16,
}

impl EvadeWish {
    pub fn new(x: f32, z: f32, dt: f32) -> Self {
        Self {
            x,
            z,
            left: whole_ticks(EVADE_BUFFER, dt),
        }
    }

    /// The wish after a tick that refused it.
    #[inline]
    pub fn wait(mut self, dashing: bool) -> Option<Self> {
        if !dashing {
            self.left = self.left.checked_sub(1)?;
        }
        Some(self)
    }
}

/// Whether an evade may start: the server's rule, with a `grace` of [`EVADE_GRACE`], and the
/// client's, with none. `cooldown` is the ticks left before this tick.
#[inline]
pub const fn evade_ready(cooldown: u32, grace: u32, dashing: bool, stopped: bool) -> bool {
    cooldown <= grace && !dashing && !stopped
}

/// The cooldown in ticks an evade starts, with `left` ticks of the last one still to run.
#[inline]
pub fn evade_cooldown(left: u16, dt: f32) -> u16 {
    whole_ticks(EVADE_COOLDOWN, dt).saturating_add(left)
}

/// Starts an evade toward `(x, z)`, both 0 the way `mv` faces: turns `mv` and ends the slow walk
/// and the fixed facing of the cast it cancels. None when the direction is none. The server and
/// the client's own-avatar prediction both run it.
#[inline]
pub fn evade_start(mv: &mut AvatarMove, x: f32, z: f32) -> Option<DashMove> {
    let (mut dx, mut dz) = (x, z);
    if dx == 0.0 && dz == 0.0 {
        (dx, dz) = dir_from_yaw(mv.yaw);
    }
    let l = sqrt(len2(dx, dz));
    if l <= 0.0 || !l.is_finite() {
        return None;
    }
    dx /= l;
    dz /= l;
    mv.yaw = yaw_from_dir(dx, dz);
    mv.slow = 1.0;
    mv.lock_yaw = false;
    Some(DashMove {
        dir_x: dx,
        dir_z: dz,
        speed: EVADE_SPEED,
        left: EVADE_DISTANCE / EVADE_SPEED,
    })
}

/// Actions latched by `apply`, run at the start of the next tick. An evade that may not start yet
/// stays for a moment ([`EvadeWish`]).
#[derive(Clone, Copy, Default, Debug)]
struct Wanted {
    cast: Option<CastRequest>,
    evade: Option<EvadeWish>,
    tonic: Option<Tonic>,
}

/// Where a cast points (`Aim`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Aim {
    pub x: f32,
    pub z: f32,
    pub dir_x: f32,
    pub dir_z: f32,
    pub target: Option<MonsterRef>,
}

/// One cast, copied into everything it leaves behind (`CastCtx`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct CastCtx {
    pub owner: u16,
    pub skill: SkillId,
    /// The element it deals: the skill's, or the one the build converts it to.
    pub element: Element,
    /// The compiled skill parameters at the time of the cast.
    pub params: CompiledParams,
    pub aim: Aim,
    /// Bonuses from consumed cast-bonus statuses (and, for `crit`, the resource rules).
    pub more: f32,
    pub crit: f32,
    /// How much harder its crits hit (a cast made Steady with Precision).
    pub crit_more: f32,
    /// Foes more its missiles go through.
    pub pierce: u8,
    /// Whom a `swap` trades places with, found when it was cast.
    pub partner: Partner,
    /// The part of `more` the resource this cast read bought (Scholiast).
    pub ink: f32,
    /// The number of the caster's cast, which its blows on one foe share an opening by; 0: none.
    pub serial: u32,
}

impl CastCtx {
    /// `P.key ?? or`.
    #[inline]
    pub(crate) fn or(&self, key: ParamId, or: f32) -> f32 {
        self.params.get(key).unwrap_or(or)
    }

    /// `P.key`, where 0 means absent.
    #[inline]
    pub(crate) fn val(&self, key: ParamId) -> f32 {
        self.params.get(key).unwrap_or(0.0)
    }
}

macro_rules! skill_keys {
    ($($field:ident => $name:literal),+ $(,)?) => {
        /// The parameters the skill code reads, resolved once.
        #[derive(Clone, Copy, Debug)]
        pub(crate) struct SkillKeys {
            $(pub $field: ParamId,)+
        }

        impl SkillKeys {
            fn resolve(db: &ContentDb) -> Self {
                Self {
                    $($field: db.params.find($name).map_or(NO_PARAM, |i| ParamId(i as u16)),)+
                }
            }
        }
    };
}

skill_keys! {
    air => "air", arc => "arc", arm => "arm", barrier_dur => "barrierDur",
    barrier_pct => "barrierPct", cast_time => "castTime", chain => "chain", coef => "coef",
    consume => "consume", cooldown => "cooldown", cost => "cost", count => "count",
    delay => "delay", fill => "fill", min_unit => "minUnit", per_unit => "perUnit", vent => "vent",
    distance => "distance", drones => "drones", duration => "duration", echo => "echo",
    explode => "explode", explode_coef => "explodeCoef", falloff => "falloff",
    follow => "follow", gap => "gap", generate => "generate", haste_dur => "hasteDur",
    haste_self => "hasteSelf", heads => "heads", hit_at => "hitAt", hits => "hits",
    implode => "implode", implode_coef => "implodeCoef", invuln => "invuln",
    jump_range => "jumpRange", jumps => "jumps", laser => "laser", length => "length",
    life => "life", order => "order", revive => "revive", solo => "solo",
    pct => "pct", pierce => "pierce", potency => "potency", radius => "radius",
    scatter => "scatter", speed => "speed", spread => "spread",
    stagger => "stagger", targets => "targets", tick => "tick", ticks => "ticks",
    volley => "volley", width => "width", zone_coef => "zoneCoef", zone_dur => "zoneDur",
    zone_fire => "zoneFire", zone_slow => "zoneSlow",
    allies => "allies", carry => "carry", cleanse => "cleanse", drop_threat => "dropThreat",
    pct_per_foe => "pctPerFoe", recall => "recall", reflect => "reflect", rewind => "rewind",
    shelter => "shelter", trail => "trail", trail_coef => "trailCoef", trail_dur => "trailDur",
    trail_slow => "trailSlow",
    bank => "bank", barrier_per_unit => "barrierPerUnit", freeze_per_unit => "freezePerUnit",
    no_burn => "noBurn", over_echo => "overEcho", overheat => "overheat",
    trail_haste => "trailHaste", trail_length => "trailLength",
    nock => "nock", refill => "refill", steady => "steady",
    charges => "charges", swap_range => "range", swap_with => "with",
    // Sketch soldiers (#189).
    escorts => "escorts", ink_burst => "inkBurst", outside => "outside",
    pet_range => "petRange", threat => "threat", toughness => "toughness",
    drain => "drain", spend_barrier => "spendBarrier", keep_barrier => "keepBarrier",
    undying => "undying", undying_heal => "undyingHeal", line => "line",
    consume_dot => "consumeDot", gen_per_taunted => "genPerTaunted", ally_heal => "allyHeal",
    drum => "drum", ward => "ward", reflect_radius => "reflectRadius",
    // The Emberwright kit (#261).
    barrier_per_foe => "barrierPerFoe", column => "column", eye => "eye", eye_more => "eyeMore",
    explode_burning => "explodeBurning", explode_chilled => "explodeChilled",
    freeze_at => "freezeAt", freeze_for => "freezeFor", last_stun => "lastStun",
    on_foes => "onFoes", reflect_chill => "reflectChill", rime => "rime", split => "split",
    split_at => "splitAt", strike_vent => "strikeVent", units_per_count => "unitsPerCount",
    // The Glossator's words (#264).
    glyphs => "glyphs", glyph_life => "glyphLife", word => "word", step => "step",
    coef_word => "coefWord", night_slow => "nightSlow", night_vuln => "nightVuln",
    fire_burn => "fireBurn", iron_stun => "ironStun", speak => "speak", reads => "reads",
    run_on => "runOn", linger => "linger", extra_word => "extraWord",
    word_freeze => "wordFreeze", marked_ink => "markedInk", annotate => "annotate",
    jump_ink => "jumpInk", extra_jumps => "extraJumps", kill_refill => "killRefill",
    blot_at => "blotAt", blot => "blot", coef_blot => "coefBlot",
    blot_radius => "blotRadius", blot_dur => "blotDur", ditto_at => "dittoAt",
    twice => "twice", leave_ink => "leaveInk", dog_ear => "dogEar",
    coef_read => "coefRead",
    // P10: Blank Page ally effects (#403).
    word_mend => "wordMend", word_strike => "wordStrike",
    word_cycle => "wordCycle", least_life => "leastLife",
    deepen_reach => "deepenReach", deepen_more => "deepenMore", deepen_max => "deepenMax",
    warm_read => "warmRead", mend_per_foe => "mendPerFoe", mend_per_foe_max => "mendPerFoeMax",
    mend_reach => "mendReach", echo_reach => "echoReach", echo_share => "echoShare",
    no_write => "noWrite", read_reach => "readReach", read_step => "readStep",
    word_cleanse => "wordCleanse",
    // The Strider kit (#262).
    always_steady => "alwaysSteady", at_feet => "atFeet",
    consume_marked_poison => "consumeMarkedPoison",
    crit_refill => "critRefill", explode_poisoned => "explodePoisoned",
    mark => "mark", mark_dur => "markDur",
    mark_jump => "markJump", mark_move => "markMove", mark_refund => "markRefund",
    quick_all => "quickAll", quick_at => "quickAt", reel => "reel", snare => "snare",
    steady_crit => "steadyCrit",
    // The Tamer kit (#263).
    point => "point", per_out => "perOut", pounce_stun => "pounceStun",
    pet_more => "petMore", blind => "blind", pet_strike => "petStrike",
    pet_follow => "petFollow", pile_on => "pileOn", gen_per_pet => "genPerPet",
    share => "share",
    // The Cyborg kit (#265).
    rollback => "rollback",
    // Companion orders (#403, `pets::orders`).
    call_in => "callIn", close_more => "closeMore", fan_less => "fanLess",
    fan_foes => "fanFoes", fan_radius => "fanRadius", chase_radius => "chaseRadius",
    chase_free => "chaseFree", stop_first => "stopFirst", ready_swap => "readySwap",
    sketch_button => "sketchButton", great_size => "greatSize",
    // Class branches (#403): the owned tally (`tally`).
    tally => "tally", tally_kind => "tallyKind", tally_max => "tallyMax",
    tally_life => "tallyLife", tally_grow => "tallyGrow", tally_every => "tallyEvery",
    tally_new => "tallyNew", tally_spill => "tallySpill", tally_back => "tallyBack",
    tally_copy => "tallyCopy", tally_range => "tallyRange",
    cash => "cash", cash_mul => "cashMul", coef_cash => "coefCash", cash_gen => "cashGen",
    cash_gen_max => "cashGenMax", cash_back => "cashBack", cash_back_share => "cashBackShare",
    cash_back_every => "cashBackEvery", cash_haste => "cashHaste",
    cash_haste_dur => "cashHasteDur", write_mul => "writeMul", write_dur => "writeDur",
    // The placed marks (`placed`) and the waves (`wave`).
    line_dur => "lineDur", line_max => "lineMax", line_width => "lineWidth",
    line_hold => "lineHold", across => "across", coef_cross => "coefCross",
    cross_every => "crossEvery", cross_gen => "crossGen", cross_gen_max => "crossGenMax",
    pick_up => "pickUp", on_lines => "onLines", haul => "haul",
    wave => "wave", wave_width => "waveWidth", coef_wave => "coefWave", wave_on => "waveOn",
    wave_size => "waveSize", wave_keep => "waveKeep", wave_reach => "waveReach",
    wave_stun => "waveStun", wave_vs_burning => "waveVsBurning",
    // The soak memory and the brace (`soak`).
    less => "less", free => "free", free_gen => "freeGen", heavy_at => "heavyAt",
    soak_back => "soakBack", soak_max => "soakMax", soak_more => "soakMore",
    soak_window => "soakWindow", barrier_left => "barrierLeft", guard_heal => "guardHeal",
    slow_every => "slowEvery",
    // Soldier formations and erase (`formations`, P8).
    formation => "formation", wall_tough => "wallTough", wall_anchor => "wallAnchor",
    wall_taunt => "wallTaunt", wall_taunt_dur => "wallTauntDur",
    wall_taunt_every => "wallTauntEvery", wall_break => "wallBreak",
    volley_every => "volleyEvery", volley_focus => "volleyFocus", volley_cost => "volleyCost",
    volley_min => "volleyMin",
    formation_haste => "formationHaste",
    erase => "erase", erase_gen => "eraseGen", erase_sketch => "eraseSketch",
    erase_sketch_cap => "eraseSketchCap", erase_heal => "eraseHeal",
    // Rods (`rods`), cords, what is laid again, waiting doses (`laid`) and the bursting Barrier
    // (`shell`).
    rod => "rod", at_target => "atTarget", rod_jump => "rodJump", to_rod => "toRod",
    rod_snap => "rodSnap", rod_strikes => "rodStrikes", coef_triangle => "coefTriangle",
    rod_crit => "rodCrit", rod_crit_reach => "rodCritReach", heat_at => "heatAt",
    heat_more => "heatMore", still_rod => "stillRod",
    // The Kiln and Frost-Ink (`ember`, `shell`, a blast, a Barrier).
    consume_chill => "consumeChill", consume_freeze => "consumeFreeze",
    more_vs_slowed => "moreVsSlowed", heal_per_eat => "healPerEat", thaw_ready => "thawReady",
    frozen_split => "frozenSplit", hot_tick => "hotTick", hot_around => "hotAround",
    on_aim => "onAim", repeat_mult => "repeatMult", barrier_per_held => "barrierPerHeld",
    barrier_at => "barrierAt", barrier_at_more => "barrierAtMore", break_expire => "breakExpire",
    break_refund_at => "breakRefundAt", break_refund => "breakRefund",
    spend_barrier_max => "spendBarrierMax",
    triangle_width => "triangleWidth", own_cross => "ownCross", cord => "cord",
    cross_max => "crossMax", lay_again => "layAgain", lay_again_max => "layAgainMax",
    coef_step => "coefStep", tally_held => "tallyHeld", laid => "laid",
    coef_break => "coefBreak", break_radius => "breakRadius",
    // Resource switches (`switches`, P9).
    per_hot_cast => "perHotCast", hot_cast_max => "hotCastMax",
    hot_cast_min => "hotCastMin", open_hot => "openHot", open_left => "openLeft",
    no_beat => "noBeat", same_element_less => "sameElementLess", alt_cd => "altCd",
    // Their upgrade forks.
    as_beam => "asBeam", snap_freeze => "snapFreeze", snap_radius => "snapRadius",
    crossbar => "crossbar", strike_lines => "strikeLines", strike_reach => "strikeReach",
    rod_uses => "rodUses", rod_restrike => "rodRestrike", bare_jumps => "bareJumps",
    rod_bounce => "rodBounce", bounce_mult => "bounceMult", bounce_max => "bounceMax",
    each_rod => "eachRod", each_laid => "eachLaid", each_radius => "eachRadius",
    each_max => "eachMax", as_trap => "asTrap", rod_link => "rodLink",
    coef_link => "coefLink", rod_fork => "rodFork", fork_mult => "forkMult",
    rod_swap => "rodSwap", rod_bring => "rodBring", held_cut => "heldCut",
    tally_split => "tallySplit", tally_split_max => "tallySplitMax",
    cross_stay => "crossStay", snag_pull => "snagPull", splash => "splash",
    splash_at => "splashAt", splash_to => "splashTo", splash_max => "splashMax",
    splash_range => "splashRange", springs => "springs", lay_under => "layUnder",
    lay_doses => "layDoses", lay_dose_range => "layDoseRange",
    // The Breath a laid thing holds back (`switches`, `reserve_trap`).
    cross_back => "crossBack", spring_held => "springHeld",
    // The Red-Pen's corrections: the tally's kind bits (`tally`).
    kind_gen => "kindGen", kind_gen_max => "kindGenMax", kind_missing => "kindMissing",
    kind_first_less => "kindFirstLess", kind_ready => "kindReady", kind_trim => "kindTrim",
    kind_stay => "kindStay", kind_stays => "kindStays", kind_at => "kindAt",
    kind_mul1 => "kindMul1", kind_mul2 => "kindMul2", kind_mul3 => "kindMul3",
    kind_clear => "kindClear", kind_twice => "kindTwice", kind_keep => "kindKeep",
    set_haste => "setHaste", set_haste_dur => "setHasteDur", tally_pull => "tallyPull",
    pull_none => "pullNone", tally_shed => "tallyShed", stroke_jump => "strokeJump",
    self_ring => "selfRing", finals => "finals", final_reach => "finalReach",
    coef_final => "coefFinal", final_one => "finalOne", final_heal => "finalHeal",
    line_stand => "lineStand",
    // Footwork (`footwork`), the returning missile and openings (`openings`).
    still_for => "stillFor", still_more => "stillMore", load_run => "loadRun",
    return_after => "returnAfter", open_gen => "openGen", open_focus => "openFocus",
    open_only => "openOnly", open_crit_damage => "openCritDamage", through => "through",
    open_more => "openMore", open_leave => "openLeave",
    slip => "slip",
    // What forks hang on them (`returning`, `openings::forks`).
    still_less => "stillLess", coef_open => "coefOpen", focus_cuts => "focusCuts",
    focus_next => "focusNext", veil_dur => "veilDur", open_next => "openNext",
    open_ready => "openReady", open_ready_every => "openReadyEvery",
    open_ready_max => "openReadyMax", open_back => "openBack",
    open_back_safe => "openBackSafe", slip_foes => "slipFoes", slip_ready => "slipReady",
    slip_open => "slipOpen", slip_idle => "slipIdle", returns => "returns",
    return_still => "returnStill", return_per_s => "returnPerS", return_max => "returnMax",
    // The tethers (`tether`).
    tether => "tether", tether_break => "tetherBreak", tether_pvp_break => "tetherPvpBreak",
    tether_slack => "tetherSlack", tether_pull => "tetherPull", tether_count => "tetherCount",
    tether_less => "tetherLess", tether_slow => "tetherSlow", tether_near => "tetherNear",
    tether_share => "tetherShare", tether_leap => "tetherLeap", on_tether => "onTether",
    set_on => "setOn", set_on_every => "setOnEvery", set_on_blow => "setOnBlow",
    tether_ally => "tetherAlly", tether_splash => "tetherSplash",
    tether_splash_range => "tetherSplashRange", tether_splash_foes => "tetherSplashFoes",
    // What upgrade forks change of the tethers.
    tether_reach => "tetherReach", tether_one_way => "tetherOneWay", tether_hit => "tetherHit",
    tether_hit_max => "tetherHitMax", tether_tangle => "tetherTangle",
    tether_turn => "tetherTurn", tether_over => "tetherOver", tether_pass => "tetherPass",
    tether_gather => "tetherGather", tether_gather_max => "tetherGatherMax",
    tether_keep_turn => "tetherKeepTurn", set_on_pack => "setOnPack",
    set_on_pack_range => "setOnPackRange", set_on_snap => "setOnSnap",
    set_on_blow_mul => "setOnBlowMul", tether_gen => "tetherGen",
}

/// Ticks of positions the path remembers: 3.2 s at 20 Hz.
pub(crate) const PATH_TICKS: usize = 64;
/// A rollback this short, in metres, runs ahead as aimed instead: the caster never left.
pub(crate) const ROLLBACK_MIN: f32 = 0.5;

/// Where an avatar stood in its last [`PATH_TICKS`] ticks, one bucket per tick. A dash with
/// `rollback` runs back to the bucket `rollback` seconds old.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Path {
    at: [(u64, f32, f32); PATH_TICKS],
}

impl Path {
    const EMPTY: Self = Self {
        at: [(u64::MAX, 0.0, 0.0); PATH_TICKS],
    };

    pub(crate) fn record(&mut self, tick: u64, x: f32, z: f32) {
        self.at[(tick % PATH_TICKS as u64) as usize] = (tick, x, z);
    }

    /// Where the avatar stood `window` ticks before `now`; `None` when it was not recorded then
    /// (not in the zone, dead, or longer ago than the ring holds).
    pub(crate) fn back(&self, now: u64, window: u64) -> Option<(f32, f32)> {
        let then = now.checked_sub(window)?;
        let (tick, x, z) = self.at[(then % PATH_TICKS as u64) as usize];
        (tick == then).then_some((x, z))
    }
}

/// Ticks of damage the rewind ring remembers: 3.2 s at 20 Hz.
pub(crate) const REWIND_TICKS: usize = 64;

/// The life an avatar lost in its last [`REWIND_TICKS`] ticks, one bucket per tick; also what its
/// Barrier and brace soaked ([`soak`]) and what its marks gave it ([`placed`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rewind {
    lost: [(u64, f32); REWIND_TICKS],
}

impl Rewind {
    pub(crate) const EMPTY: Self = Self {
        lost: [(0, 0.0); REWIND_TICKS],
    };

    pub(crate) fn record(&mut self, tick: u64, amount: f32) {
        let bucket = &mut self.lost[(tick % REWIND_TICKS as u64) as usize];
        if bucket.0 != tick {
            *bucket = (tick, 0.0);
        }
        bucket.1 += amount;
    }

    /// What was recorded in the last `window` ticks up to `now`.
    pub(crate) fn sum(&self, now: u64, window: u64) -> f32 {
        let window = window.min(REWIND_TICKS as u64);
        self.lost
            .iter()
            .filter(|(tick, _)| tick + window > now)
            .map(|(_, amount)| amount)
            .sum()
    }

    /// [`Self::sum`]; the ring is then empty, so no loss comes back twice.
    pub(crate) fn take(&mut self, now: u64, window: u64) -> f32 {
        let sum = self.sum(now, window);
        *self = Self::EMPTY;
        sum
    }
}

/// The barrier that sends part of what it soaks back (`reflect`).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Reflect {
    /// Share of the soaked damage that returns.
    pub share: f32,
    /// Seconds a monster struck by it is taunted.
    pub taunt: f32,
    /// The first tick it no longer holds.
    pub until: u64,
    /// With a radius, the share also strikes every monster this near (Rebounding).
    pub radius: f32,
    /// What comes back: this element (none: physical), which Chills by `chill` (Glaze).
    pub element: Option<Element>,
    pub chill: f32,
}

/// Cannot fall (`undying`): life stops at 1 and a share of what the floor held back is healed
/// when it ends.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Undying {
    /// The tick it ends and heals; 0 when it does not hold.
    pub until: u64,
    /// Damage the floor of 1 life kept off.
    pub held: f32,
    /// The share of `held` healed at the end.
    pub heal: f32,
}

/// One avatar's skill state.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AvatarSkills {
    /// Ticks left, by the skill's class ordinal.
    pub(crate) cooldowns: [u16; SKILL_SLOTS],
    evade_cd: u16,
    tonic_cd: u16,
    potions: u16,
    potion_tier: u8,
    /// The bar slot a pursued target gets next; 0 is the basic attack.
    queued: u8,
    buffered: Option<(CastRequest, u16)>,
    wanted: Wanted,
    /// The cast that fires at its hit point.
    pub(crate) winding: Option<CastCtx>,
    pub(crate) dash: Option<Dash>,
    pub(crate) reflect: Reflect,
    pub(crate) undying: Undying,
    /// The first tick a Barrier is kept through `spendBarrier` again (`keepBarrier`).
    keep_ready: u64,
    /// The ink of the last basic attack: what `inscribe` writes.
    pub(crate) last_word: Word,
    /// The ink the next Word of a cycle takes (`wordCycle`): basics do not turn it back.
    pub(crate) cycle_word: Word,
    pub(crate) pen: Option<Pen>,
    /// The resource the last `markRefund` cast consumed, until a kill of the Mark pays it back.
    pub(crate) owed: f32,
    pub(crate) brace: Option<Brace>,
    pub(crate) run: run_cast::Winding,
    pub(crate) strides: Strides,
    pub(crate) waves: Waves,
    /// The resource the cast in progress got for what it collected (`cashGenMax`).
    pub(crate) cashed: f32,
    /// What the cast in progress got for the corrections it wrote.
    pub(crate) corrected: tally::KindCast,
    /// Casts of a skill with `slowEvery`.
    beats: u32,
    /// Words that mended this avatar in recent readings (`WORD_MEND_CAP`).
    pub(crate) mend_reads: ally_effects::MendReads,
    /// The tick each trigger rule is ready again.
    icd: [u64; MAX_TRIGGER_RULES],
}

impl AvatarSkills {
    const fn new() -> Self {
        Self {
            cooldowns: [0; SKILL_SLOTS],
            evade_cd: 0,
            tonic_cd: 0,
            potions: 0,
            potion_tier: 0,
            queued: 0,
            buffered: None,
            wanted: Wanted {
                cast: None,
                evade: None,
                tonic: None,
            },
            winding: None,
            dash: None,
            reflect: Reflect {
                share: 0.0,
                taunt: 0.0,
                until: 0,
                radius: 0.0,
                element: None,
                chill: 0.0,
            },
            undying: Undying {
                until: 0,
                held: 0.0,
                heal: 0.0,
            },
            keep_ready: 0,
            last_word: Word::Night,
            cycle_word: Word::Night,
            pen: None,
            owed: 0.0,
            brace: None,
            run: run_cast::Winding::NONE,
            strides: Strides::NONE,
            waves: Waves {
                until: 0,
                loads: 0,
                size: 0.0,
                keep: 0,
            },
            cashed: 0.0,
            corrected: tally::KindCast::NONE,
            beats: 0,
            mend_reads: ally_effects::MendReads::EMPTY,
            icd: [0; MAX_TRIGGER_RULES],
        }
    }

    /// Drops what a death ends. Cooldowns, tonics and trigger timers stay.
    fn interrupt(&mut self) {
        self.queued = 0;
        self.buffered = None;
        self.wanted = Wanted::default();
        self.winding = None;
        self.dash = None;
        self.reflect = Reflect::default();
        self.undying = Undying::default();
        self.pen = None;
        self.owed = 0.0;
        self.brace = None;
        self.run = run_cast::Winding::NONE;
        self.strides = Strides::NONE;
        self.waves = Waves::default();
    }

    #[inline]
    pub(crate) fn last_word(&self) -> Word {
        self.last_word
    }
}

/// Read-only view of an avatar's movement-related skill state ([`ZoneWorld::avatar_motion`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AvatarMotion {
    pub dash: Option<DashMove>,
    pub winding: bool,
    pub evade_cd: u16,
    pub tonic_cd: u16,
}

/// The skill state of a zone: per avatar, the pending-action queue and the missiles and areas.
#[derive(Clone, Debug)]
pub struct Skills {
    pub(crate) keys: SkillKeys,
    pub(crate) haste: StatusId,
    pub(crate) marked: StatusId,
    /// The next missile goes through more foes (`nock`).
    pub(crate) nocked: StatusId,
    /// The party buff of a `drum` cast (War Drum).
    pub(crate) wardrum: StatusId,
    /// A Word on a foe with it goes off twice.
    pub(crate) annotated: StatusId,
    /// The skill a dash looses free (`quickAt`, `quickAll`).
    pub(crate) quickshot: SkillId,
    /// Position of each skill among its class's skills, by skill id.
    pub(crate) ordinal: Vec<u8>,
    pub(crate) avatars: Vec<AvatarSkills>,
    /// Per avatar, apart from [`AvatarSkills`] for its size: the life it lost, and where it stood.
    pub(crate) rewind: Vec<Rewind>,
    pub(crate) paths: Vec<Path>,
    /// What each avatar's Barrier and brace soaked.
    pub(crate) soaked: Vec<Rewind>,
    pub(crate) footwork: Vec<Foot>,
    pub(crate) openings: Openings,
    /// What each avatar wrote on its foes.
    pub(crate) tallies: Vec<Tally>,
    /// The avatars somebody wrote on, by slot bit (set by `tally::run`).
    pub(crate) owing: u128,
    /// Segments and points laid on the ground.
    pub(crate) marks: Marks,
    /// Per-avatar resource switch state (P9).
    pub(crate) switches: Vec<SwitchState>,
    pub(crate) crossings: Crossings,
    /// What is laid again, and the doses that wait for a step.
    pub(crate) laid: Laid,
    /// The Barriers that burst.
    pub(crate) shells: Shells,
    /// Lines from avatars to foes and companions.
    pub(crate) tethers: Tethers,
    pub(crate) pending: Vec<Pending>,
    /// Scratch for the actions due this tick.
    pub(crate) due: Vec<Pending>,
    pub(crate) shots: Vec<Shot>,
    pub(crate) blasts: Vec<Blast>,
    /// Scratch for the blasts landing this tick.
    pub(crate) landing: Vec<Blast>,
    pub(crate) areas: Vec<Area>,
    pub(crate) traps: Vec<Trap>,
    /// Words written on the ground.
    pub(crate) glyphs: Vec<Glyph>,
    /// Sequence number for `speak` readings (`WORD_MEND_CAP`).
    pub(crate) read_seq: u32,
    /// `(owner, x, z)` of kills a soldier may be drawn from next tick (Pentimento).
    pub(crate) shown: Vec<(u16, f32, f32)>,
    /// Actions, missiles and areas lost to a full pool.
    pub(crate) dropped: u32,
}

impl Skills {
    pub(crate) fn new(db: &ContentDb, max_avatars: usize) -> Result<Self, ZoneError> {
        let status = |key: &'static str| {
            db.statuses
                .find(key)
                .map(|i| StatusId(i as u16))
                .ok_or(ZoneError::Content(key))
        };
        let mut ordinal = Vec::with_capacity(db.skills.len());
        for (i, def) in db.skills.rows().iter().enumerate() {
            let n = db.skills.rows()[..i]
                .iter()
                .filter(|d| d.class == def.class)
                .count();
            if n >= SKILL_SLOTS {
                return Err(ZoneError::Content("at most 24 skills per class"));
            }
            ordinal.push(n as u8);
        }
        Ok(Self {
            keys: SkillKeys::resolve(db),
            haste: status("haste")?,
            marked: status("marked")?,
            nocked: status("nocked")?,
            wardrum: status("wardrum")?,
            annotated: status("annotated")?,
            quickshot: db
                .skills
                .find("quickshot")
                .map(|i| SkillId(i as u16))
                .ok_or(ZoneError::Content("quickshot"))?,
            ordinal,
            avatars: vec![AvatarSkills::new(); max_avatars],
            rewind: vec![Rewind::EMPTY; max_avatars],
            paths: vec![Path::EMPTY; max_avatars],
            soaked: vec![Rewind::EMPTY; max_avatars],
            footwork: vec![Foot::EMPTY; max_avatars],
            openings: Openings::new(max_avatars),
            tallies: vec![Tally::EMPTY; max_avatars],
            owing: 0,
            marks: Marks::new(max_avatars),
            switches: vec![SwitchState::default(); max_avatars],
            crossings: Crossings::new(max_avatars),
            laid: Laid::new(max_avatars),
            shells: Shells::new(max_avatars),
            tethers: Tethers::new(max_avatars),
            pending: Vec::with_capacity(MAX_PENDING),
            due: Vec::with_capacity(MAX_PENDING),
            shots: Vec::with_capacity(MAX_SHOTS),
            blasts: Vec::with_capacity(MAX_BLASTS),
            landing: Vec::with_capacity(MAX_BLASTS),
            areas: Vec::with_capacity(MAX_AREAS),
            traps: Vec::with_capacity(MAX_TRAPS),
            glyphs: Vec::with_capacity(MAX_GLYPHS),
            read_seq: 0,
            shown: Vec::with_capacity(MAX_SHOWN),
            dropped: 0,
        })
    }

    /// Avatar missiles in flight.
    #[inline]
    pub fn shots(&self) -> &[Shot] {
        &self.shots
    }

    /// Delayed blasts on their way down.
    #[inline]
    pub fn blasts(&self) -> &[Blast] {
        &self.blasts
    }

    /// Lingering areas (rain, storms, fire left behind).
    #[inline]
    pub fn areas(&self) -> &[Area] {
        &self.areas
    }

    #[inline]
    pub fn traps(&self) -> &[Trap] {
        &self.traps
    }

    /// Words written on the ground.
    #[inline]
    pub fn glyphs(&self) -> &[Glyph] {
        &self.glyphs
    }

    /// Actions waiting in the pending queue.
    #[inline]
    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }

    #[inline]
    pub fn dropped(&self) -> u32 {
        self.dropped
    }

    pub(crate) fn hash(&self, h: &mut StateHasher, used: &[bool]) {
        for (i, (s, used)) in self.avatars.iter().zip(used).enumerate() {
            if !used {
                continue;
            }
            self.switches[i].hash(h);
            for c in s.cooldowns {
                h.u32(u32::from(c));
            }
            h.u32(u32::from(s.evade_cd));
            let wish = s.wanted.evade.unwrap_or_default();
            h.f32(wish.x);
            h.f32(wish.z);
            h.u32(u32::from(wish.left));
            h.u32(u32::from(s.tonic_cd));
            h.u32(u32::from(s.potions));
            h.u32(u32::from(s.potion_tier));
            h.u32(u32::from(s.queued));
            h.u32(u32::from(s.dash.is_some()));
            h.f32(s.reflect.share);
            h.u64(s.reflect.until);
            h.u64(s.undying.until);
            h.f32(s.undying.held);
            h.u64(s.keep_ready);
            h.u32(s.last_word as u32);
            h.u32(u32::from(s.pen.is_some()));
            h.f32(s.owed);
            if let Some(b) = &s.brace {
                b.hash(h);
            }
            s.run.hash(h);
            s.strides.hash(h);
            if s.waves != Waves::default() {
                h.u32(u32::from(s.waves.loads));
                h.u64(s.waves.until);
                h.u64(s.waves.keep);
            }
        }
        for t in &self.tallies {
            t.hash(h);
        }
        self.marks.hash(h);
        self.laid.hash(h);
        self.shells.hash(h);
        for (f, used) in self.footwork.iter().zip(used) {
            if *used {
                f.hash(h);
            }
        }
        self.openings.hash(h);
        self.tethers.hash(h);
        h.u32(self.pending.len() as u32);
        for p in &self.pending {
            h.u64(p.due);
        }
        for s in &self.shots {
            h.f32(s.x);
            h.f32(s.z);
            h.f32(s.left);
            h.f32(s.back.turn);
        }
        for b in &self.blasts {
            h.f32(b.x);
            h.f32(b.z);
            h.f32(b.t);
        }
        for a in &self.areas {
            h.f32(a.x);
            h.f32(a.z);
            h.f32(a.left);
        }
        for t in &self.traps {
            h.f32(t.x);
            h.f32(t.z);
            h.f32(t.left);
        }
        for g in &self.glyphs {
            h.f32(g.x);
            h.f32(g.z);
            h.f32(g.left);
            h.u32(g.word as u32);
            h.u32(u32::from(g.spoken));
        }
        h.u32(self.shown.len() as u32);
    }
}

/// Whole ticks that cover `seconds`.
#[inline]
pub(crate) fn ticks(w: &ZoneWorld, seconds: f32) -> u64 {
    (seconds / w.dt - 1.0e-3).ceil().max(0.0) as u64
}

/// Whole ticks of `dt` that cover `seconds` (the cast of `f32` to `u16` saturates).
#[inline]
pub fn whole_ticks(seconds: f32, dt: f32) -> u16 {
    (seconds / dt - 1.0e-3).ceil().max(0.0) as u16
}

#[inline]
pub(crate) fn short_ticks(w: &ZoneWorld, seconds: f32) -> u16 {
    whole_ticks(seconds, w.dt)
}

/// The cooldown that may still run while a skill with `charges` has one left.
fn spare_ticks(w: &ZoneWorld, params: &CompiledParams) -> u16 {
    let k = &w.skills.keys;
    let extra = (params.get(k.charges).unwrap_or(1.0).round() - 1.0).clamp(0.0, 8.0) as u16;
    let one = short_ticks(w, params.get(k.cooldown).unwrap_or(0.0));
    one.saturating_mul(extra)
}

/// `dirFromYaw`.
#[inline]
pub(crate) fn dir_from_yaw(yaw: f32) -> (f32, f32) {
    let (s, c) = sin_cos(yaw);
    (-s, c)
}

// ---------------------------------------------------------------------------------------------
// World API

impl ZoneWorld {
    /// The skill state: missiles, areas and traps.
    #[inline]
    pub fn skills(&self) -> &Skills {
        &self.skills
    }

    /// Seconds until avatar `slot` may cast `skill` again.
    pub fn cooldown_left(&self, slot: u16, skill: SkillId) -> f32 {
        f32::from(self.cooldown_ticks(slot, skill)) * self.dt
    }

    /// What the wire and the client's prediction need of avatar `slot`'s skill state: the dash in
    /// progress, whether a cast is winding up, and the evade and tonic cooldowns in ticks.
    pub fn avatar_motion(&self, slot: u16) -> AvatarMotion {
        self.skills
            .avatars
            .get(slot as usize)
            .map_or(AvatarMotion::default(), |s| AvatarMotion {
                dash: s.dash.map(|d| d.motion),
                winding: s.winding.is_some(),
                evade_cd: s.evade_cd,
                tonic_cd: s.tonic_cd,
            })
    }

    /// Ticks until `skill` is ready again. With `charges`, the ticks until the next one is
    /// back: 0 while one is left.
    pub fn cooldown_ticks(&self, slot: u16, skill: SkillId) -> u16 {
        match (
            self.skills.avatars.get(slot as usize),
            self.skills.ordinal.get(skill.index()),
        ) {
            (Some(s), Some(&o)) => {
                let spare = self
                    .avatars
                    .build
                    .get(slot as usize)
                    .and_then(|b| b.skill(skill))
                    .map_or(0, |c| spare_ticks(self, &c.params));
                s.cooldowns[o as usize].saturating_sub(spare)
            }
            _ => 0,
        }
    }

    /// Tonics carried by avatar `slot`.
    pub fn potions(&self, slot: u16) -> u16 {
        self.skills
            .avatars
            .get(slot as usize)
            .map_or(0, |s| s.potions)
    }

    /// The tonic tier of avatar `slot` (0 = the starter tonic).
    pub fn potion_tier(&self, slot: u16) -> u8 {
        self.skills
            .avatars
            .get(slot as usize)
            .map_or(0, |s| s.potion_tier)
    }

    /// Sets the carried tonics and the tonic tier (a loaded save, a vendor).
    pub fn set_potions(&mut self, slot: u16, potions: u16, tier: u8) {
        if let Some(s) = self.skills.avatars.get_mut(slot as usize) {
            s.potions = potions;
            s.potion_tier = tier;
        }
    }

    /// Picks up one tonic; false when the avatar carries its full count.
    pub fn add_potion(&mut self, slot: u16) -> bool {
        let i = slot as usize;
        if !self.avatars.used.get(i).copied().unwrap_or(false) {
            return false;
        }
        let full = self.avatars.build[i].derived.potion_charges.max(0) as u16;
        let s = &mut self.skills.avatars[i];
        if s.potions >= full {
            return false;
        }
        s.potions += 1;
        true
    }

    /// Sets hit points, resource and barrier of a living avatar (a loaded save), clamped.
    pub fn set_vitals(&mut self, slot: u16, hp: f32, resource: f32) {
        let i = slot as usize;
        if !self.avatars.used.get(i).copied().unwrap_or(false) || self.avatars.life[i].dead {
            return;
        }
        let max = self.avatars.build[i].derived.max_resource as f32;
        let l = &mut self.avatars.life[i];
        l.hp = hp.clamp(1.0, l.max_hp.max(1.0));
        l.resource = resource.clamp(0.0, max);
    }
}

// ---------------------------------------------------------------------------------------------
// Hooks

/// A fresh avatar in slot `a`: no cooldowns and a full set of tonics.
pub(crate) fn join(w: &mut ZoneWorld, a: usize) {
    let mut s = AvatarSkills::new();
    s.potions = w.avatars.build[a].derived.potion_charges.max(0) as u16;
    w.skills.avatars[a] = s;
    w.skills.rewind[a] = Rewind::EMPTY;
    w.skills.paths[a] = Path::EMPTY;
    w.skills.soaked[a] = Rewind::EMPTY;
    w.skills.tallies[a] = Tally::EMPTY;
    footwork::reset(w, a);
    openings::clear(w, a);
    w.skills.switches[a] = SwitchState::default();
    branch_reset(w, a);
    placed::put(w, a);
}

/// Avatar `a` left: everything it cast leaves with it, so a reused slot owns nothing.
pub(crate) fn leave(w: &mut ZoneWorld, a: u16) {
    w.skills.avatars[a as usize] = AvatarSkills::new();
    w.skills.rewind[a as usize] = Rewind::EMPTY;
    w.skills.paths[a as usize] = Path::EMPTY;
    w.skills.soaked[a as usize] = Rewind::EMPTY;
    w.skills.switches[a as usize] = SwitchState::default();
    tally::leave(w, a);
    openings::clear(w, usize::from(a));
    placed::leave(w, a as usize);
    branch_reset(w, a as usize);
    tether::leave(w, a as usize);
    w.skills.pending.retain(|p| p.ctx.owner != a);
    w.skills.shots.retain(|s| s.ctx.owner != a);
    w.skills.blasts.retain(|b| b.ctx.owner != a);
    w.skills.areas.retain(|z| z.ctx.owner != a);
    w.skills.traps.retain(|t| t.ctx.owner != a);
    w.skills.glyphs.retain(|g| g.ctx.owner != a);
    w.skills.shown.retain(|&(owner, ..)| owner != a);
}

/// Debug kit: every skill, evade and tonic cooldown of avatar `a` is over, and the tonics are full.
#[cfg(feature = "debug-tools")]
pub(crate) fn debug_clear_cooldowns(w: &mut ZoneWorld, a: usize) {
    let potions = w.avatars.build[a].derived.potion_charges.max(0) as u16;
    let s = &mut w.skills.avatars[a];
    s.cooldowns = [0; SKILL_SLOTS];
    s.evade_cd = 0;
    s.tonic_cd = 0;
    s.potions = potions;
}

/// Avatar `a` fell.
pub(crate) fn interrupt(w: &mut ZoneWorld, a: usize) {
    w.skills.avatars[a].interrupt();
    w.skills.rewind[a] = Rewind::EMPTY;
    w.skills.paths[a] = Path::EMPTY;
    w.skills.soaked[a] = Rewind::EMPTY;
    tally::on_fall(w, a);
    footwork::reset(w, a);
    openings::fell(w, a);
    branch_reset(w, a);
    placed::put(w, a);
    tether::interrupt(w, a);
}

/// What rods, laid things and a bursting Barrier keep of avatar `a` is over.
fn branch_reset(w: &mut ZoneWorld, a: usize) {
    w.skills.laid.reset(a);
    w.skills.shells.disarm(a);
    if let Some(last) = w.skills.crossings.last.get_mut(a) {
        *last = None;
    }
}

/// A waystone gives free tonics up to half the carried count (§13.5).
pub(crate) fn waystone_refill(w: &mut ZoneWorld, a: usize) {
    let half = (w.avatars.build[a].derived.potion_charges.max(0) as u16).div_ceil(2);
    let s = &mut w.skills.avatars[a];
    s.potions = s.potions.max(half);
}

/// A new target, a cleared one or a stop: the queued skill falls back to the basic attack and a cast buffered
/// during a wind-up is dropped. The same target sent again keeps both (`ZoneWorld::apply`).
pub(crate) fn clear_queue(w: &mut ZoneWorld, a: usize) {
    let s = &mut w.skills.avatars[a];
    s.queued = 0;
    s.buffered = None;
}

// ---------------------------------------------------------------------------------------------
// Latched actions

pub(crate) fn want_cast(w: &mut ZoneWorld, a: usize, mut req: CastRequest) {
    if usize::from(req.slot) >= BAR_SIZE {
        return;
    }
    if req
        .point
        .is_some_and(|(x, z)| !(x.abs() < MAX_COORDINATE && z.abs() < MAX_COORDINATE))
    {
        req.point = None;
    }
    w.skills.avatars[a].wanted.cast = Some(req);
}

pub(crate) fn want_evade(w: &mut ZoneWorld, a: usize, dir_x: f32, dir_z: f32) {
    let (x, z) = if dir_x.is_finite() && dir_z.is_finite() {
        (dir_x, dir_z)
    } else {
        (0.0, 0.0)
    };
    w.skills.avatars[a].wanted.evade = Some(EvadeWish::new(x, z, w.dt));
}

pub(crate) fn want_tonic(w: &mut ZoneWorld, a: usize, tonic: Tonic) {
    w.skills.avatars[a].wanted.tonic = Some(tonic);
}

/// Runs the latched actions, before movement.
pub fn run_actions(w: &mut ZoneWorld) {
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] || w.avatars.life[a].dead {
            continue;
        }
        let wanted = core::mem::take(&mut w.skills.avatars[a].wanted);
        if let Some(t) = wanted.tonic {
            drink(w, a, t);
        }
        if let Some(wish) = wanted.evade
            && !evade(w, a, wish.x, wish.z)
        {
            let s = &mut w.skills.avatars[a];
            s.wanted.evade = wish.wait(s.dash.is_some());
        }
        if let Some(req) = wanted.cast {
            request(w, a, req);
        }
    }
}

/// A monster avatar `a` may hit: alive and not another avatar's quest spawn.
#[inline]
pub(crate) fn foe(w: &ZoneWorld, a: u16, m: usize) -> bool {
    w.monsters.used[m]
        && !w.monsters.life[m].dead
        && crate::zone::systems::may_engage(w, m, a as usize)
}

fn distance_to(w: &ZoneWorld, a: usize, m: usize) -> f32 {
    let v = &w.avatars.mv[a];
    let p = &w.monsters.pos[m];
    sqrt(len2(p.x - v.x, p.z - v.z))
}

/// `t` is a live foe close enough to name.
fn valid_target(w: &ZoneWorld, a: usize, t: MonsterRef) -> bool {
    monster_ref_live(w, t)
        && foe(w, a as u16, t.slot as usize)
        && distance_to(w, a, t.slot as usize) <= MAX_TARGET_RANGE
}

/// The skill in bar slot `slot` with its compiled parameters. Slot 0 is the basic attack, which
/// always works; any other skill must be learned.
pub(crate) fn skill_in_slot(
    w: &ZoneWorld,
    a: usize,
    slot: u8,
) -> Option<(SkillId, &'static SkillDef, CompiledParams)> {
    let db = w.db;
    let (id, def) = if slot == 0 {
        combat::basic_skill(w, a)?
    } else {
        let id = (*w.avatars.sheet[a].bar.get(usize::from(slot))?)?;
        (id, db.skills.get(id.index())?)
    };
    let params = match w.avatars.build[a].skill(id) {
        Some(s) => s.params,
        None if slot == 0 => CompiledParams::from_params(&def.params),
        None => return None,
    };
    Some((id, def, params))
}

/// The range of the skill a pursued target gets next, without the radius.
pub(crate) fn engage_range(w: &ZoneWorld, a: usize) -> f32 {
    let slot = w.skills.avatars[a].queued;
    let range = if slot == 0 {
        None
    } else {
        w.avatars.sheet[a]
            .bar
            .get(usize::from(slot))
            .copied()
            .flatten()
            .and_then(|id| {
                let more = w.avatars.build[a].skill(id);
                let more = more.map_or(0.0, |s| tether::longer(w, &s.params));
                w.db.skills.get(id.index()).map(|d| d.range + more)
            })
    };
    range
        .or_else(|| combat::basic_skill(w, a).map(|(_, d)| d.range))
        .map_or(1.6, |r| r.max(1.4))
}

/// A cast command (`controls.useSlot`): an enemy skill out of range walks in first, a cast
/// during a wind-up waits in the buffer.
fn request(w: &mut ZoneWorld, a: usize, req: CastRequest) {
    let Some((_, def, params)) = skill_in_slot(w, a, req.slot) else {
        return;
    };
    let range = def.range + tether::longer(w, &params);
    // A Scraper, or for one its foe: aimed at by where it stands, for it is no monster.
    let rival = scrapers::cast_at(w, a, &req, def);
    if let Some(b) = rival
        && def.targeting == rb_sim_content::combat::Targeting::Enemy
        && scrapers::apart(w, a, b) > range + AVATAR_RADIUS + 0.3
    {
        w.avatars.act[a].pursue = true;
        w.skills.avatars[a].queued = req.slot;
        return;
    }
    let target = req
        .target
        .filter(|&t| valid_target(w, a, t))
        .or_else(|| w.avatars.act[a].target.filter(|&t| valid_target(w, a, t)))
        .filter(|_| rival.is_none());
    if def.targeting == rb_sim_content::combat::Targeting::Enemy
        && let Some(t) = target
        && distance_to(w, a, t.slot as usize)
            > range + w.monsters.info[t.slot as usize].radius + 0.3
    {
        let act = &mut w.avatars.act[a];
        act.target = Some(t);
        act.pursue = true;
        w.skills.avatars[a].queued = req.slot;
        return;
    }
    if w.avatars.act[a].cast.is_some_and(|c| c.t < c.hit_at) {
        let left = short_ticks(w, INPUT_BUFFER);
        w.skills.avatars[a].buffered = Some((req, left));
        return;
    }
    let at = rival.map(|b| (w.avatars.mv[b].x, w.avatars.mv[b].z));
    cast(w, a, req.slot, target, at.or(req.point));
}

// ---------------------------------------------------------------------------------------------
// The cast

/// `aim`: the named target, else the current one, else the point, else the best foe in front.
/// A `swap` takes the point first: it picks its partner by where the player points.
pub(crate) fn aim(
    w: &ZoneWorld,
    a: usize,
    def: &SkillDef,
    asked: Option<MonsterRef>,
    point: Option<(f32, f32)>,
) -> Aim {
    let live = |t: &MonsterRef| monster_ref_live(w, *t) && foe(w, a as u16, t.slot as usize);
    let pointed = def.behavior == Behavior::Swap && point.is_some();
    let mut target = asked
        .filter(live)
        .or_else(|| w.avatars.act[a].target.filter(live))
        .filter(|_| !pointed);
    let mv = w.avatars.mv[a];
    let mut at = None;
    if let Some(t) = target {
        let p = &w.monsters.pos[t.slot as usize];
        at = Some((p.x, p.z));
    } else if point.is_some() {
        at = point;
    } else if let Some(t) = assist_target(
        w,
        a,
        if def.range > 0.0 {
            def.range.max(8.0)
        } else {
            11.0
        },
    ) {
        target = Some(t);
        let p = &w.monsters.pos[t.slot as usize];
        at = Some((p.x, p.z));
    }
    let (mut x, mut z) = at.unwrap_or((mv.x, mv.z));
    let (mut dx, mut dz) = (x - mv.x, z - mv.z);
    let mut d = sqrt(len2(dx, dz));
    if d < 0.2 {
        (dx, dz) = dir_from_yaw(mv.yaw);
        d = 1.0;
        x = mv.x + dx * 3.0;
        z = mv.z + dz * 3.0;
    }
    if def.targeting == rb_sim_content::combat::Targeting::Ground
        && def.range > 0.0
        && d > def.range
    {
        x = mv.x + dx / d * def.range;
        z = mv.z + dz / d * def.range;
    }
    Aim {
        x,
        z,
        dir_x: dx / d,
        dir_z: dz / d,
        target,
    }
}

/// `assistTarget`: near foes first, weighted toward the stick or the facing.
fn assist_target(w: &ZoneWorld, a: usize, range: f32) -> Option<MonsterRef> {
    let mv = w.avatars.mv[a];
    let input = w.avatars.act[a].input;
    let (fx, fz) = if input.move_x != 0.0 || input.move_z != 0.0 {
        let l = sqrt(len2(input.move_x, input.move_z));
        (input.move_x / l, input.move_z / l)
    } else {
        dir_from_yaw(mv.yaw)
    };
    let mut best = None;
    let mut best_score = -1.0e9;
    for m in 0..w.monsters.used.len() {
        if !foe(w, a as u16, m) {
            continue;
        }
        let p = &w.monsters.pos[m];
        let (dx, dz) = (p.x - mv.x, p.z - mv.z);
        let d = sqrt(len2(dx, dz));
        if d > range {
            continue;
        }
        let facing = if d > 0.01 {
            (dx * fx + dz * fz) / d
        } else {
            1.0
        };
        let score = -d / range + facing * AIM_ASSIST;
        if score > best_score {
            best_score = score;
            best = Some(m);
        }
    }
    best.and_then(|m| w.monster_ref(m as u16))
}

/// The `more`, crit and pierce bonus of the statuses this cast consumes (`castBonus`).
fn cast_bonus(w: &mut ZoneWorld, a: usize, skill: SkillId, def: &SkillDef) -> (f32, f32, u8) {
    let db = w.db;
    let (mut more, mut crit, mut pierce) = (0.0, 0.0, 0);
    for st in w.avatars.statuses[a].as_mut_slice() {
        let Some(bonus) = db
            .statuses
            .get(st.id.index())
            .and_then(|d| d.cast_bonus.as_ref())
        else {
            continue;
        };
        if st.left <= 0.0 || st.stacks == 0 {
            continue;
        }
        let fits = match bonus.tag {
            Some(tag) => def.tags.contains(&tag),
            None => def.tags.iter().any(|t| {
                matches!(
                    t,
                    SkillTag::Melee | SkillTag::Ranged | SkillTag::Area | SkillTag::Projectile
                )
            }),
        };
        if !fits
            || bonus.skill.is_some_and(|s| s != skill)
            || (bonus.pierce.is_some() && def.behavior != Behavior::Projectile)
        {
            continue;
        }
        // `stacks`: each stack adds, and the cast takes them all.
        let n = if bonus.stacks { st.stacks } else { 1 };
        more += bonus.more.unwrap_or(0.0) * f32::from(n);
        crit += bonus.crit.unwrap_or(0.0);
        pierce = pierce.max(bonus.pierce.unwrap_or(0));
        if bonus.consume {
            st.stacks -= n;
            if st.stacks == 0 {
                st.left = 0.0;
            }
        }
    }
    (more, crit, pierce)
}

/// The `flags` of a [`ZoneEventKind::SkillCast`]: the fork in bits 0–1, and the seconds from
/// the cast to its hit point in bits 2–7, in 10 ms steps up to 630 ms.
fn cast_flags(fork: u8, hit_at: f32) -> u8 {
    let steps = (hit_at * 100.0).round().clamp(0.0, 63.0) as u8;
    (fork & 3) | (steps << 2)
}

/// A skill gets `share` of the cooldown of its cast `ctx` back (`cashBack`).
pub(crate) fn give_back(w: &mut ZoneWorld, ctx: &CastCtx, share: f32) {
    let by = short_ticks(w, ctx.val(w.skills.keys.cooldown) * share.clamp(0.0, 1.0));
    let ord = usize::from(w.skills.ordinal[ctx.skill.index()]);
    let c = &mut w.skills.avatars[usize::from(ctx.owner)].cooldowns[ord];
    *c = c.saturating_sub(by);
}

/// Avatar `a`'s `skill` is ready at once, with `params` as its build has them: one cast of a
/// skill with charges.
pub(crate) fn ready(w: &mut ZoneWorld, a: usize, skill: SkillId, params: &CompiledParams) {
    let spare = spare_ticks(w, params);
    let ord = usize::from(w.skills.ordinal[skill.index()]);
    let c = &mut w.skills.avatars[a].cooldowns[ord];
    *c = (*c).min(spare);
}

/// `seconds` come off the cooldowns of the skills on avatar `a`'s bar that `which` picks.
pub(crate) fn cut_cooldowns(
    w: &mut ZoneWorld,
    a: usize,
    seconds: f32,
    which: impl Fn(&SkillDef, &CompiledParams) -> bool,
) {
    let by = short_ticks(w, seconds);
    for slot in 1..w.avatars.sheet[a].bar.len() {
        let Some((skill, def, params)) = skill_in_slot(w, a, slot as u8) else {
            continue;
        };
        if which(def, &params) {
            let ord = usize::from(w.skills.ordinal[skill.index()]);
            let c = &mut w.skills.avatars[a].cooldowns[ord];
            *c = c.saturating_sub(by);
        }
    }
}

/// `slowEvery`: only every that many casts of the skill slow (Pommel Check).
fn slow_beat(w: &mut ZoneWorld, a: usize, params: &mut CompiledParams) {
    let every = params.get(w.skills.keys.slow_every).unwrap_or(0.0).round() as u32;
    if every > 1 {
        let beats = &mut w.skills.avatars[a].beats;
        *beats = (*beats + 1) % every;
        if *beats != 0 {
            params.set(w.keys.p.slow, 0.0);
        }
    }
}

/// `spendBarrier`: the cast breaks the caster's Barrier and deals that much more for each
/// tenth of max life broken. With `keepBarrier` seconds, once in that long the Barrier stays; with
/// `barrierLeft` that share of it always does.
fn spend_barrier(w: &mut ZoneWorld, a: usize, params: &CompiledParams) -> f32 {
    let k = w.skills.keys;
    let per_tenth = params.get(k.spend_barrier).unwrap_or(0.0);
    let l = w.avatars.life[a];
    if per_tenth <= 0.0 || l.barrier <= 0.0 || l.max_hp <= 0.0 {
        return 0.0;
    }
    let mut more = per_tenth * l.barrier / (l.max_hp * 0.1);
    let most = params.get(k.spend_barrier_max).unwrap_or(0.0);
    if most > 0.0 {
        more = more.min(most);
    }
    let keep = params.get(k.keep_barrier).unwrap_or(0.0);
    if keep > 0.0 && w.tick >= w.skills.avatars[a].keep_ready {
        w.skills.avatars[a].keep_ready = w.tick + ticks(w, keep);
    } else {
        let left = params.get(k.barrier_left).unwrap_or(0.0);
        if left > 0.0 {
            w.avatars.life[a].barrier *= left.min(1.0);
        } else {
            combat::break_barrier(w, a);
        }
    }
    more
}

/// The context of a free cast of `skill` toward `aim` that the caller fires itself (the free
/// Quick Shot of a Tumble): no cost, cooldown or cast triggers. It reads the build and the
/// resource rules as a cast made now would, and uses up no cast bonus.
pub(crate) fn free_ctx(w: &ZoneWorld, a: u16, skill: SkillId, aim: Aim) -> Option<CastCtx> {
    let i = usize::from(a);
    let def = w.db.skills.get(skill.index())?;
    let (params, element) = w.avatars.build[i].skill(skill).map_or_else(
        || (CompiledParams::from_params(&def.params), def.element),
        |s| (s.params, s.element),
    );
    let before = resource::before(w, i, def, element);
    Some(CastCtx {
        owner: a,
        skill,
        element,
        params,
        aim,
        more: 0.0,
        crit: before.crit,
        crit_more: resource::crit_more(w, i, before),
        pierce: before.pierce,
        partner: Partner::None,
        ink: 0.0,
        serial: 0,
    })
}

/// Casts bar slot `slot`. False when it cannot be cast now.
fn cast(
    w: &mut ZoneWorld,
    a: usize,
    slot: u8,
    target: Option<MonsterRef>,
    point: Option<(f32, f32)>,
) -> bool {
    let Some((skill, def, mut params)) = skill_in_slot(w, a, slot) else {
        return false;
    };
    let k = w.skills.keys;
    let ord = usize::from(w.skills.ordinal[skill.index()]);
    // A second tap of a brace ends it.
    if soak::tap(w, a, skill) {
        return false;
    }
    let cleanse = params.get(k.cleanse).is_some_and(|v| v > 0.0);
    if w.avatars.life[a].dead
        || (!cleanse && status::stopped(&w.avatars.statuses[a], &w.keys))
        || w.skills.avatars[a].dash.is_some()
        || w.skills.avatars[a].cooldowns[ord] > spare_ticks(w, &params)
    {
        return false;
    }
    pets::thrift(w, a, &mut params, k.cost);
    resource::full_free(w, a, def, &mut params, &k);
    if !resource::affordable(w, a, &params, &k) {
        return false;
    }
    // A channel holds the weapon: no basic attack feeds the resource it drains. So does a brace.
    if def.category == SkillCategory::Basic && (behaviors::channeling(w, a) || soak::bracing(w, a))
    {
        return false;
    }
    let mut aim = aim(w, a, def, target, point);
    // A rollback runs back to where the caster stood, not toward the aim.
    if def.behavior == Behavior::Dash && params.get(k.rollback).is_some_and(|v| v > 0.0) {
        aim = behaviors::rollback_aim(w, a, &params, &k, aim);
    }
    // A dash to a rod with none within reach is not cast.
    if def.behavior == Behavior::Dash && params.get(k.to_rod).is_some_and(|v| v > 0.0) {
        let Some(to) = rods::dash_aim(w, a, def, &params, aim) else {
            return false;
        };
        aim = to;
    }
    // `rodBring`: the dash goes away from the aim.
    if def.behavior == Behavior::Dash && params.get(k.rod_bring).is_some_and(|v| v > 0.0) {
        aim = rods::away(w, a, &params, aim);
    }
    // A swap with nobody to trade with is not cast: it costs and cools down nothing.
    let mut partner = Partner::None;
    if def.behavior == Behavior::Swap {
        let Some(found) = behaviors::swap_partner(w, a, def, &params, &aim) else {
            return false;
        };
        (partner, aim) = found;
    }
    openings::through(w, a, def, &mut params, &mut aim);
    // A pounce with no foe or no companion to leap is not cast, nor an order with nothing to do.
    if pets::pounce_needs_target(w, a, def, &params, &aim)
        || pets::orders::refused(w, a, def, &params, &aim)
    {
        return false;
    }
    // Nor is a tether with nobody to hold, or a leap along no line; some casts aim along one.
    let Some(along) = tether::ready(w, a, def, &mut params, aim) else {
        return false;
    };
    aim = along;
    // A reading with nothing written is not cast either.
    if glyphs::only_reads(def, &params, &k)
        && !glyphs::has_glyphs_in(w, a, params.get(k.read_reach).unwrap_or(0.0))
    {
        return false;
    }
    if cleanse && params.get(k.least_life).unwrap_or(0.0) <= 0.0 {
        status::cleanse_avatar(w, a);
    }
    // Another skill ends a brace, with its shove.
    soak::release(w, a);
    w.skills.avatars[a].cashed = 0.0;
    w.skills.avatars[a].corrected = tally::KindCast::NONE;
    slow_beat(w, a, &mut params);
    // A fork may convert the skill; its element tag goes with it.
    let element = w.avatars.build[a]
        .skill(skill)
        .map_or(def.element, |s| s.element);
    // The throttle reads the resource before this cast pays.
    let slow = resource::cast_slow(w, a);
    let mut before = resource::before(w, a, def, element);
    footwork::fire(w, a, def, &params, &mut before);
    // A beam that vents over its ticks splits by what it is about to take.
    let beam_vent = if params.get(k.rime).unwrap_or(0.0) > 0.0 {
        resource::ventable(w, a, &params, &k)
    } else {
        0.0
    };
    // What the avatar holds decides the Blot and the second cast, before the cost.
    let held = w.avatars.life[a].resource;
    let reaches = |p: &CompiledParams, key| p.get(key).is_some_and(|v| v > 0.0 && held >= v);
    if reaches(&params, k.blot_at) {
        params.set(k.blot, 1.0);
    }
    if reaches(&params, k.ditto_at) {
        params.set(k.twice, 1.0);
    }
    // A `basic_run` branch feeds on its legs: its basics give nothing.
    if def.category == SkillCategory::Basic && resource::basic_run(w, a).is_some() {
        params.set(k.generate, 0.0);
    }
    let (per_unit, units) = resource::pay_cast(w, a, &params, element, &k);
    let leave = params.get(k.leave_ink).unwrap_or(0.0).min(held);
    if units > 0.0 && leave > w.avatars.life[a].resource {
        w.avatars.life[a].resource = leave;
    }
    if let Some(cd) = params.get(k.cooldown) {
        // A skill with charges owes one cooldown a cast; without them nothing is left to add to.
        let add = short_ticks(w, cd);
        let c = &mut w.skills.avatars[a].cooldowns[ord];
        *c = c.saturating_add(add);
    }
    let (more, crit, pierce) = cast_bonus(w, a, skill, def);
    let more = more
        + per_unit
        + soak::more(w, a, &params)
        + spend_barrier(w, a, &params)
        + switches::vent_boost(w, a, element)
        + switches::hot_cast_more(&params, before.hot, before.hot_casts, &k)
        - switches::same_element_less(w, a, element, &params, &k);
    let more = more + resource::heat_more(&params, before.held, &k);
    let more = more + footwork::still_more(w, a, &params);
    // Longdraw: what it consumed is what a kill of the Mark pays back (Quarry's End).
    if params.get(k.mark_refund).is_some_and(|v| v > 0.0) {
        w.skills.avatars[a].owed = units;
    }
    let bought = units + beam_vent;
    resource::scale(w, a, &mut params, def.behavior, element, bought, before, &k);
    switches::on_cast_element(w, a, element, &mut params, &k);
    let ctx = CastCtx {
        owner: a as u16,
        skill,
        element,
        params,
        aim,
        more,
        crit: crit + before.crit + resource::sure_crit(&params, before, &k),
        crit_more: resource::crit_more(w, a, before),
        pierce: pierce.max(before.pierce),
        partner,
        ink: per_unit,
        serial: openings::next_cast(w, a),
    };
    if def.category == SkillCategory::Basic
        && let Some(word) = Word::of_basic(def.element)
    {
        w.skills.avatars[a].last_word = word;
    }

    if def.targeting != rb_sim_content::combat::Targeting::Own || def.behavior == Behavior::Nova {
        w.avatars.mv[a].yaw = yaw_from_dir(aim.dir_x, aim.dir_z);
    }
    let d = &w.avatars.build[a].derived;
    let weapon = if def.category == SkillCategory::Basic {
        d.weapon.speed / 1.2
    } else {
        1.0
    };
    let dur = ctx.or(k.cast_time, 0.4) / (d.attack_speed * weapon).max(0.3) * slow;
    let hit_at = if behaviors::instant(def.behavior) {
        0.0
    } else {
        dur * ctx.or(k.hit_at, if def.anim == Anim::Shoot { 0.56 } else { 0.45 })
    };
    let aimed = target.is_some() || point.is_some() || aim.target.is_some();
    run_cast::start(w, a, def, dur, hit_at, aimed);
    // A cast or an attack dismounts at once (§13.3).
    mounts::mark_acted(w, a);
    w.avatars.act[a].cast = Some(Cast {
        t: 0.0,
        dur,
        hit_at,
        struck: hit_at <= 0.0,
        target: aim.target.unwrap_or(NO_TARGET),
    });
    let invuln = ctx.val(k.invuln);
    let l = &mut w.avatars.life[a];
    l.invuln = l.invuln.max(invuln);
    openings::slip(w, &ctx);

    let mv = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(
            ZoneEventKind::SkillCast,
            a as u16,
            aim.target.map_or(NONE, |t| t.slot),
        )
        .flags(cast_flags(
            w.avatars.build[a].skill(skill).map_or(0, |s| s.fork),
            hit_at,
        ))
        .at(mv.x, mv.z)
        .ab(aim.x, aim.z)
        .value(u32::from(skill.0)),
    );
    if hit_at <= 0.0 {
        w.skills.avatars[a].winding = None;
        fire(w, &ctx, def);
    } else {
        w.skills.avatars[a].winding = Some(ctx);
    }
    let mut tags = [SkillTag::Basic; behaviors::MAX_CAST_TAGS];
    let tags = behaviors::cast_tags(def, element, &mut tags);
    fire_triggers(w, a, TriggerOn::Cast, Some(skill), tags, None);
    true
}

/// The hit point of a cast: the behaviour runs.
fn fire(w: &mut ZoneWorld, ctx: &CastCtx, def: &'static SkillDef) {
    if def.category == SkillCategory::Basic
        && let Some(t) = ctx.aim.target
    {
        let mv = w.avatars.mv[ctx.owner as usize];
        w.events.push(
            ZoneEvent::new(ZoneEventKind::Strike, ctx.owner, t.slot)
                .at(mv.x, mv.z)
                .value(u32::from(ctx.skill.0)),
        );
    }
    behaviors::fire(w, ctx, def);
}

// ---------------------------------------------------------------------------------------------
// Evade and tonics

/// A dash out of danger; it cancels the cast in progress.
fn evade(w: &mut ZoneWorld, a: usize, dir_x: f32, dir_z: f32) -> bool {
    let left = w.skills.avatars[a].evade_cd;
    if !evade_ready(
        u32::from(left),
        u32::from(whole_ticks(EVADE_GRACE, w.dt)),
        w.skills.avatars[a].dash.is_some(),
        status::pinned(&w.avatars.statuses[a], &w.keys),
    ) {
        return false;
    }
    let Some(motion) = evade_start(&mut w.avatars.mv[a], dir_x, dir_z) else {
        return false;
    };
    let (dx, dz) = (motion.dir_x, motion.dir_z);
    soak::release(w, a);
    run_cast::stop(w, a);
    w.avatars.act[a].cast = None;
    let s = &mut w.skills.avatars[a];
    s.winding = None;
    s.buffered = None;
    s.dash = Some(Dash::line(dx, dz, EVADE_SPEED, EVADE_DISTANCE));
    s.evade_cd = evade_cooldown(left, w.dt);
    let life = &mut w.avatars.life[a];
    life.invuln = life.invuln.max(EVADE_INVULN);
    openings::evaded(w, a);
    let mv = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Evade, a as u16, NONE)
            .at(mv.x, mv.z)
            .ab(dx, dz),
    );
    // The reference fires evading as a movement cast; rules `on: evade` fire here too.
    let tags = [SkillTag::Mobility, SkillTag::Movement];
    fire_triggers(w, a, TriggerOn::Cast, None, &tags, None);
    fire_triggers(w, a, TriggerOn::Evade, None, &tags, None);
    true
}

/// Drinks a tonic. False when on cooldown, out of tonics, or already full.
fn drink(w: &mut ZoneWorld, a: usize, tonic: Tonic) -> bool {
    let s = w.skills.avatars[a];
    if w.avatars.life[a].dead || s.tonic_cd > 0 || s.potions == 0 {
        return false;
    }
    let d = w.avatars.build[a].derived;
    let l = w.avatars.life[a];
    let max_res = resource::max_resource(w, a);
    let full = match tonic {
        Tonic::Healing => l.hp >= l.max_hp,
        Tonic::Resource => l.resource >= max_res,
    };
    if full {
        return false;
    }
    let cd = short_ticks(w, TONIC_COOLDOWN);
    let entry = &mut w.skills.avatars[a];
    entry.potions -= 1;
    entry.tonic_cd = cd;
    let power = d.potion_power * (1.0 + f32::from(s.potion_tier) * TONIC_TIER_STEP);
    match tonic {
        Tonic::Healing => {
            let power = power * soak::heal_left(w, a);
            combat::heal_avatar(w, a, l.max_hp * TONIC_HEAL * power, true);
            let mending = w.keys.s.mending;
            let per_second =
                l.max_hp * TONIC_MEND * power * switches::heal_mul(w, a) / TONIC_MEND_SECONDS;
            status::apply_avatar(w, a, mending, TONIC_MEND_SECONDS, per_second, 1);
        }
        Tonic::Resource => combat::gain(w, a, max_res * TONIC_RESOURCE * power, false),
    }
    let mv = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Tonic, a as u16, NONE)
            .at(mv.x, mv.z)
            .value(tonic as u32),
    );
    true
}

// ---------------------------------------------------------------------------------------------
// Triggers

fn when_now(w: &ZoneWorld, a: usize, when: When) -> bool {
    let l = &w.avatars.life[a];
    let max_res = resource::max_resource(w, a);
    match when {
        When::Injured => l.hp < l.max_hp * 0.35,
        When::Healthy => l.hp > l.max_hp * 0.8,
        When::Barrier => l.barrier > 0.0,
        When::ResourceFull => l.resource >= max_res - 1.0e-3,
        When::ResourceHigh => l.resource >= max_res * 0.5,
        When::ResourceLow => l.resource < max_res * 0.25,
        When::PetsGone => pets::orders::gone(w, a),
        When::BesideBeast => pets::orders::beside_beast(w, a),
    }
}

/// Runs the build's rules for event `on`. `skill` is `None` for evading and for events that no
/// skill caused; `target` is the monster the event is about.
pub(crate) fn fire_triggers(
    w: &mut ZoneWorld,
    a: usize,
    on: TriggerOn,
    skill: Option<SkillId>,
    tags: &[SkillTag],
    target: Option<MonsterRef>,
) {
    if !w.avatars.used[a] || w.avatars.life[a].dead {
        return;
    }
    // An action may level the avatar up and recompile the build, so read it by index.
    let mut i = 0;
    while let Some(t) = w.avatars.build[a].triggers().get(i).copied() {
        i += 1;
        if t.on != on
            || t.skill.is_some_and(|s| Some(s) != skill)
            || t.tag.is_some_and(|tag| !tags.contains(&tag))
            // Runs from the death itself, so that a soldier's kill counts too.
            || shows_through(&t).is_some()
        {
            continue;
        }
        if take_rule(w, a, &t) {
            run_trigger(w, a, &t, skill, target);
        }
    }
}

/// The `spread` rules of avatar `a`'s build for monster `m`, which it killed with the statuses
/// `had`.
pub(crate) fn spread_on_death(w: &mut ZoneWorld, a: usize, m: usize, had: &Statuses) {
    if !w.avatars.used[a] || w.avatars.life[a].dead {
        return;
    }
    let mut i = 0;
    while let Some(t) = w.avatars.build[a].triggers().get(i).copied() {
        i += 1;
        if t.on != TriggerOn::Kill {
            continue;
        }
        for &action in t.actions.as_slice() {
            if let ResolvedTriggerAction::Spread {
                status: id,
                count,
                radius,
            } = action
                && let Some(from) = had.get(id).copied()
            {
                behaviors::spread(w, a, m, &from, count, radius);
            }
        }
    }
}

/// The rule may run now: its condition holds, it is ready and its chance falls. A rule with a
/// cooldown starts it.
pub(crate) fn take_rule(w: &mut ZoneWorld, a: usize, t: &TriggerRule) -> bool {
    if let Some(when) = t.when
        && !w.avatars.build[a].when.get(when)
        && !when_now(w, a, when)
    {
        return false;
    }
    let id = usize::from(t.id) % MAX_TRIGGER_RULES;
    if w.skills.avatars[a].icd[id] > w.tick {
        return false;
    }
    if t.chance < 1.0 && !rng_chance(&mut w.rng_combat, t.chance) {
        return false;
    }
    if t.icd > 0.0 {
        w.skills.avatars[a].icd[id] = w.tick + ticks(w, t.icd);
    }
    true
}

/// The `sketch` action of a rule that draws where a foe died near a soldier.
pub(crate) fn shows_through(t: &TriggerRule) -> Option<ResolvedTriggerAction> {
    t.actions
        .as_slice()
        .iter()
        .copied()
        .find(|x| matches!(x, ResolvedTriggerAction::Sketch { near, .. } if *near > 0.0))
}

fn run_trigger(
    w: &mut ZoneWorld,
    a: usize,
    rule: &TriggerRule,
    skill: Option<SkillId>,
    target: Option<MonsterRef>,
) {
    for &action in rule.actions.as_slice() {
        if w.avatars.life[a].dead {
            return;
        }
        match action {
            ResolvedTriggerAction::Status {
                status: id,
                duration,
                potency,
                stacks,
                to,
            } => match to {
                Target::Own => status::apply_avatar(w, a, id, duration, potency, stacks),
                Target::Target => {
                    if let Some(t) = target.filter(|&t| monster_ref_live(w, t)) {
                        let m = t.slot as usize;
                        status::apply_monster(w, m, id, duration, potency, stacks, Some(a as u16));
                    }
                }
            },
            // Less than nothing is a vent (Living Storm).
            ResolvedTriggerAction::Resource { amount } if amount < 0.0 => {
                resource::vent(w, a, -amount);
            }
            ResolvedTriggerAction::Resource { amount } => combat::gain(w, a, amount, false),
            ResolvedTriggerAction::Heal { pct } => {
                let max = w.avatars.life[a].max_hp;
                combat::heal_avatar(w, a, max * pct, true);
            }
            ResolvedTriggerAction::Barrier { pct, duration } => {
                combat::barrier_avatar(w, a, pct, duration);
            }
            ResolvedTriggerAction::Refund => {
                let cost = skill
                    .and_then(|s| w.avatars.build[a].skill(s))
                    .and_then(|s| s.params.get(w.skills.keys.cost));
                if let Some(cost) = cost {
                    combat::gain(w, a, cost, false);
                }
            }
            ResolvedTriggerAction::Cooldowns { seconds } => {
                let by = short_ticks(w, seconds);
                for c in &mut w.skills.avatars[a].cooldowns {
                    *c = c.saturating_sub(by);
                }
            }
            ResolvedTriggerAction::Explode {
                radius,
                coef,
                element,
            } => behaviors::explode(w, a, target, radius, coef, element),
            ResolvedTriggerAction::Sketch {
                pet,
                count,
                cap,
                power,
                duration,
                near: _,
            } => {
                let soldier = pets::Soldier {
                    power,
                    ..pets::Soldier::plain(pets::DraftSource::Aspect)
                };
                let (count, cap) = (u32::from(count), usize::from(cap));
                pets::draft(w, a, pet, count, cap, duration, soldier, None);
            }
            // It reads the statuses of the foe that died, so the death itself runs it
            // (`spread_on_death`).
            ResolvedTriggerAction::Spread { .. } => {}
            ResolvedTriggerAction::Cast { skill: free } => glyphs::free_cast(w, a, free),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The tick

/// [`engage`] with the avatar `a` has targeted: nothing while it may not be hurt (a calm Scraper, a
/// warning that runs).
fn engage_rival(w: &mut ZoneWorld, a: usize, b: usize, act: &AvatarAct) {
    if status::stopped(&w.avatars.statuses[a], &w.keys)
        || (act.input.moving() && !act.pursue)
        || scrapers::apart(w, a, b) > engage_range(w, a) + AVATAR_RADIUS + 0.15
        || !pvp::can_damage(w, a, b)
    {
        return;
    }
    let slot = core::mem::take(&mut w.skills.avatars[a].queued);
    let req = CastRequest {
        slot,
        target: None,
        point: None,
    };
    request(w, a, req);
}

/// Walks the queued skill into its pursued target (the target block of `player.update`).
fn engage(w: &mut ZoneWorld, a: usize) {
    let act = w.avatars.act[a];
    if act.cast.is_some() || w.skills.avatars[a].dash.is_some() {
        return;
    }
    let Some(t) = act.target else {
        return;
    };
    if let Some(b) = scrapers::target(w, a) {
        return engage_rival(w, a, b, &act);
    }
    if !monster_ref_live(w, t) {
        w.avatars.act[a].target = None;
        w.avatars.act[a].pursue = false;
        clear_queue(w, a);
        return;
    }
    let m = t.slot as usize;
    if status::stopped(&w.avatars.statuses[a], &w.keys)
        || (act.input.moving() && !act.pursue)
        || !foe(w, a as u16, m)
    {
        return;
    }
    let reach = engage_range(w, a) + w.monsters.info[m].radius + 0.15;
    if distance_to(w, a, m) > reach {
        return;
    }
    // A queued skill gets one try; whether it casts or not, the basic attack comes next.
    let slot = core::mem::take(&mut w.skills.avatars[a].queued);
    cast(w, a, slot, Some(t), None);
}

fn advance_cast(w: &mut ZoneWorld, a: usize) {
    let Some(mut c) = w.avatars.act[a].cast else {
        return;
    };
    c.t += w.dt;
    let due = !c.struck && c.t >= c.hit_at;
    if due {
        c.struck = true;
    }
    w.avatars.act[a].cast = if c.t >= c.dur { None } else { Some(c) };
    if due
        && let Some(mut ctx) = w.skills.avatars[a].winding.take()
        && let Some(def) = w.db.skills.get(ctx.skill.index())
    {
        run_cast::aim_again(w, a, def, &mut ctx);
        fire(w, &ctx, def);
    }
}

fn run_buffer(w: &mut ZoneWorld, a: usize) {
    let Some((req, left)) = w.skills.avatars[a].buffered else {
        return;
    };
    let left = left.saturating_sub(1);
    if left == 0 {
        w.skills.avatars[a].buffered = None;
    } else if w.avatars.act[a].cast.is_none_or(|c| c.t >= c.hit_at) {
        w.skills.avatars[a].buffered = None;
        request(w, a, req);
    } else {
        w.skills.avatars[a].buffered = Some((req, left));
    }
}

/// The skill system: cooldowns, casts, then the pending actions, missiles and areas.
pub fn run(w: &mut ZoneWorld) {
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        // Cooldowns run on while the avatar is down.
        let s = &mut w.skills.avatars[a];
        for c in &mut s.cooldowns {
            *c = c.saturating_sub(1);
        }
        s.evade_cd = s.evade_cd.saturating_sub(1);
        s.tonic_cd = s.tonic_cd.saturating_sub(1);
        if w.avatars.life[a].dead {
            continue;
        }
        ember::hot_cooldowns(w, a);
        engage(w, a);
        advance_cast(w, a);
        run_buffer(w, a);
    }
    behaviors::run(w);
}
