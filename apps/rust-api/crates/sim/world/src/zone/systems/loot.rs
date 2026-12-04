// Ported from Brushwild (MIT) src/game/systems/loot.ts — see THIRD_PARTY_NOTICES.md
//! Loot (`docs/specs/mmo.md` §8.3 step 7, M9, §13.4): drop rolls for every avatar that earns a
//! kill, the drop pool, magnets, pickups and despawn. A drop is visible to its owner only
//! (`owner`, or [`NONE`] for a public drop): an unbound item a monster drops ([`scatter_loot`]) or
//! a player throws out ([`throw`]) is public, and the first to ask for it has it; gold, materials,
//! tonics, bound items and rewards are their owner's. A drop lasts by what it holds ([`life_of`]),
//! warns its owner a minute before it goes ([`Drop::expiring`]), and one owner keeps at most
//! [`OWNER_DROPS`] on the ground (`docs/decisions.md`, drop lifetimes).

use crate::zone::systems::economy::{self, GoldReason};
use rb_sim_content::common::{ItemKind, MonsterRank, Rarity};
use rb_sim_content::ids::{ItemBaseId, MaterialId};
use rb_sim_content::items::ItemBaseDef;
use rb_sim_math::{len2, sin_cos};
use rb_sim_rng::Pcg32;

use crate::rpg::inventory::add_material;
use crate::rpg::items::{
    DropRank, ItemInstance, RollOptions, WorldTier, generate_item, mount_item,
};
use crate::rpg::loot::{DropContext, DropList, LootPayload, NIGHT_GOLD_BONUS, roll_drops};
use crate::rpg::{rng_chance, rng_int_u32};

use crate::zone::state::NONE;
use crate::zone::systems::movement::AVATAR_RADIUS;
use crate::zone::systems::{book, combat, endgame, news, pvp, quests, rift, stakes, vendors};
use crate::zone::world::{MAX_AVATARS, ZoneEvent, ZoneEventKind, ZoneWorld};

/// Drop pool size (§0: drops 1024).
pub const MAX_DROPS: usize = 1024;
/// Drops this close fly to their owner (`MAGNET`).
pub const MAGNET: f32 = 4.0;
/// A drop this close is taken (`REACH`).
pub const REACH: f32 = 0.85;
/// An item drop is taken when its owner asks for it this close (`dist < 2` for items).
pub const ITEM_RANGE: f32 = 2.0;
/// Gold, materials and tonics stay this long (120 s in `loot.ts`).
pub const LIFE: f32 = 120.0;
/// An item's life by rarity: common 2 min, magic 5, rare 10, legendary and unique 20. A mount
/// stays as long as a unique, whatever its rarity.
pub const ITEM_LIFE: [f32; 5] = [120.0, 300.0, 600.0, 1200.0, 1200.0];
/// The longest an item stays (a mount, a unique).
pub const ITEM_LIFE_MAX: f32 = 1200.0;
/// A drop this close to its end is flagged `EXPIRING` for its label to blink.
pub const WARN_LEFT: f32 = 60.0;
/// The most drops one owner keeps on the ground; the next one evicts its least worth, oldest
/// first (kept drops are not counted and never evicted).
pub const OWNER_DROPS: usize = 80;
/// The equipment a red name drops on a player kill is the killer's alone this long, then public.
pub const PK_PRIORITY: f32 = 30.0;
/// A red name's dropped equipment stays at least this long.
pub const PK_LIFE: f32 = 600.0;

/// Items of other characters one avatar takes between two saves at most ([`LootTakes`]); the next
/// one stays on the ground until a save took these.
pub const MAX_LOOT_TAKES: usize = 16;

/// One picked-up item another character had owned: its `pk-loot` ledger row (§16.3).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct LootTake {
    pub uid: u64,
    /// The character that had it (`PvpRestore::key`).
    pub from: u64,
    /// Its character id, filled in by the room while it is there (zero: it left).
    pub giver: [u8; 16],
    pub at_unix_ms: u64,
}

/// The takes of one avatar since its last save.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct LootTakes {
    rows: [LootTake; MAX_LOOT_TAKES],
    len: u8,
}

impl LootTakes {
    pub fn rows(&self) -> &[LootTake] {
        &self.rows[..usize::from(self.len).min(MAX_LOOT_TAKES)]
    }

    pub fn rows_mut(&mut self) -> &mut [LootTake] {
        &mut self.rows[..usize::from(self.len).min(MAX_LOOT_TAKES)]
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    /// Adds `take`; `false` when full.
    pub fn push(&mut self, take: LootTake) -> bool {
        let Some(r) = self.rows.get_mut(usize::from(self.len)) else {
            return false;
        };
        *r = take;
        self.len += 1;
        true
    }

    /// Moves the rows of `more` in, as many as fit; the rest stay in `more`.
    pub fn absorb(&mut self, more: &mut Self) {
        let n = usize::from(more.len);
        let mut k = 0;
        while k < n && self.push(more.rows[k]) {
            k += 1;
        }
        more.rows.copy_within(k..n, 0);
        more.len = (n - k) as u8;
    }
}

/// What a drop holds (`LootPayload` of `rules/loot.ts`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DropPayload {
    Gold(u32),
    Item(ItemInstance),
    Material { id: MaterialId, count: u16 },
    Potion(u8),
}

impl DropPayload {
    /// Wire kind: gold 0, item 1, material 2, potion 3 (the `flags` of the loot events).
    #[inline]
    pub const fn kind(&self) -> u8 {
        match self {
            Self::Gold(_) => 0,
            Self::Item(_) => 1,
            Self::Material { .. } => 2,
            Self::Potion(_) => 3,
        }
    }

    #[inline]
    pub const fn is_item(&self) -> bool {
        matches!(self, Self::Item(_))
    }
}

impl From<LootPayload> for DropPayload {
    #[inline]
    fn from(loot: LootPayload) -> Self {
        match loot {
            LootPayload::Gold(n) => Self::Gold(n),
            LootPayload::Item(item) => Self::Item(item),
            LootPayload::Material { id, count } => Self::Material { id, count },
            LootPayload::Potion(n) => Self::Potion(n),
        }
    }
}

/// One drop on the ground. `id` is stable until it is taken or despawns.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Drop {
    pub id: u32,
    pub payload: DropPayload,
    /// The only avatar that may take it, or [`NONE`] for a public drop.
    pub owner: u16,
    /// Whose roll it was, or who threw it out, public or not: the avatar's own share of the pool
    /// ([`OWNER_DROPS`]). [`NONE`] when it left, and for a red name's gear.
    pub by: u16,
    /// The character that had the item before it fell (`PvpRestore::key`); 0: nobody had it yet.
    pub from: u64,
    pub x: f32,
    pub z: f32,
    /// Where it glides to.
    tx: f32,
    tz: f32,
    pub age: f32,
    /// Never despawns (a lost satchel).
    pub keep: bool,
    /// Gold its owner lost on a death (`satchel` in `stakes.ts`).
    pub satchel: bool,
    warned: bool,
    /// Public, and the avatar it counted for left: the first to go when the pool is full.
    orphan: bool,
    /// A player already held this item before it dropped (thrown out, lost cargo, or PK drop).
    held: bool,
    /// Seconds it lasts ([`life_of`]), unless `keep`.
    pub life: f32,
    /// The age at which it turns public (a red name's drop for its killer), 0 for never.
    pub public_at: f32,
}

impl Drop {
    /// A minute or less left before it despawns (`zflags::EXPIRING`).
    #[inline]
    pub fn expiring(&self) -> bool {
        !self.keep && self.life - self.age <= WARN_LEFT
    }
}

/// The drop pool and, per avatar, the item it asked to pick up.
#[derive(Clone, Debug)]
pub struct Drops {
    pub list: Vec<Drop>,
    /// Drops that did not fit.
    pub dropped: u32,
    next_id: u32,
    wanted: [u32; MAX_AVATARS],
    /// Per avatar, the items of other characters it took since its last save.
    pub(crate) takes: Vec<LootTakes>,
}

impl Drops {
    pub(crate) fn new() -> Self {
        Self {
            list: Vec::with_capacity(MAX_DROPS),
            dropped: 0,
            next_id: 1,
            wanted: [0; MAX_AVATARS],
            takes: vec![LootTakes::default(); MAX_AVATARS],
        }
    }

    /// The drop with `id`.
    pub fn find(&self, id: u32) -> Option<&Drop> {
        self.list.iter().find(|d| d.id == id)
    }
}

/// World tier of this instance's drops (M14: each channel has one tier).
#[inline]
pub(crate) fn world_tier(w: &ZoneWorld) -> WorldTier {
    endgame::tier_of(w.cfg.world_tier)
}

/// Draws the next item uid from the world counter.
#[inline]
pub(crate) fn take_uid(w: &mut ZoneWorld) -> u64 {
    let uid = w.next_uid;
    w.next_uid = w.next_uid.wrapping_add(1);
    uid
}

/// How long a drop of `payload` lasts: [`LIFE`] for gold, materials and tonics, [`ITEM_LIFE`] by
/// rarity for an item, [`ITEM_LIFE_MAX`] for a mount.
pub fn life_of(w: &ZoneWorld, payload: &DropPayload) -> f32 {
    match payload {
        DropPayload::Item(it) => {
            let mount =
                w.db.item_bases
                    .get(it.base.index())
                    .is_some_and(|b| b.kind == ItemKind::Mount);
            if mount {
                ITEM_LIFE_MAX
            } else {
                ITEM_LIFE[(it.rarity as usize).min(ITEM_LIFE.len() - 1)]
            }
        }
        _ => LIFE,
    }
}

/// What a drop is worth to the owner cap: 0 for gold, materials and tonics, its life for an item
/// (longer for a rarer one, the longest for a mount).
fn worth(d: &Drop) -> f32 {
    match d.payload {
        DropPayload::Item(_) => d.life,
        _ => 0.0,
    }
}

// ---------------------------------------------------------------------------------------------
// Rolling and spawning

/// `dropFrom` for every eligible avatar: one `rollDrops` each (M9), scattered around the kill.
/// `combat::slay` calls it, while the monster's slot still holds its rank, level and threat
/// table.
pub fn drop_from(w: &mut ZoneWorld, m: usize) {
    let info = w.monsters.info[m];
    let p = w.monsters.pos[m];
    let threat = w.monsters.threat[m];
    let (x, z) = (p.x, p.z);
    let tier = world_tier(w);
    let night = stakes::night(w);
    let key_loot = endgame::keys::loot_mul(w);
    // A world boss pays by damage dealt, once a day, not by the kill credit.
    let world_boss = endgame::bosses::is_world_boss(w, m);
    for b in 0..w.avatars.used.len() {
        let earns = if world_boss {
            endgame::bosses::claim_loot(w, m, b)
        } else {
            combat::earns_kill(w, &threat, (x, z), b)
        };
        if !earns {
            continue;
        }
        let d = &w.avatars.build[b];
        let list: DropList = roll_drops(
            w.db,
            &mut w.rng_loot,
            &mut w.next_uid,
            &DropContext {
                rank: DropRank::from(info.rank),
                level: u16::from(info.level),
                class_id: w.avatars.sheet[b].class_id,
                magic_find: d.derived.magic_find * key_loot,
                gold_find: d.derived.gold_find,
                difficulty: w.cfg.difficulty,
                tier,
                night,
                monster: Some(info.def),
                zone: w.quests.zone,
            },
        );
        let spread = if list.len() > 3 { 1.6 } else { 1.0 };
        for loot in list.as_slice() {
            scatter_loot(w, (*loot).into(), b as u16, x, z, spread);
        }
        endgame::keys::tier_drops(w, b, info.rank, x, z);
        rift::key_drop(w, b, info.rank, x, z);
        if info.rank != MonsterRank::Normal {
            torn_page(w, b, PageSource::Elite, m as u32);
        }
        endgame::bosses::lair_unique(w, m, b, x, z);
        signature_unique(w, m, b, x, z);
        spill_kill(w, m, b, x, z);
        mount_drop(w, m, b, world_boss, x, z);
        own_mount_drop(w, m, b, x, z);
    }
}

/// A treasure creature's drip (`MonsterDef.spill`): a hit from avatar `a` may spill one drop
/// for that avatar alone, gold or one of the row's materials, up to `drips` while it lives.
pub(crate) fn spill_drip(w: &mut ZoneWorld, m: usize, a: u16) {
    let db = w.db;
    let info = w.monsters.info[m];
    let Some(def) = db.monsters.get(info.def.index()) else {
        return;
    };
    let Some(spill) = def.spill else {
        return;
    };
    let ai = usize::from(a);
    if !w.avatars.used.get(ai).copied().unwrap_or(false) || w.monsters.ai[m].drips >= spill.drips {
        return;
    }
    if !rng_chance(&mut w.rng_loot, spill.chance) {
        return;
    }
    w.monsters.ai[m].drips += 1;
    let payload = if !def.mats.is_empty() && rng_chance(&mut w.rng_loot, spill.mat) {
        let mat = &def.mats[w.rng_loot.below(def.mats.len() as u32) as usize];
        DropPayload::Material {
            id: mat.material,
            count: u16::from(mat.count[0].max(1)),
        }
    } else {
        let night = stakes::night(w);
        let gold = rng_int_u32(&mut w.rng_loot, spill.gold[0], spill.gold[1]) as f32
            * (1.0 + f32::from(info.level.saturating_sub(1)) * 0.3)
            * w.avatars.build[ai].derived.gold_find
            * (1.0 + NIGHT_GOLD_BONUS * night);
        DropPayload::Gold((gold.round() as u32).max(1))
    };
    let p = w.monsters.pos[m];
    scatter_one(w, payload, a, p.x, p.z);
}

/// A treasure creature's kill roll for avatar `a`, on top of its normal drops: `chests` chest
/// rolls at its level, and first-grade gems straight into the gem pouch (gems have no drop).
fn spill_kill(w: &mut ZoneWorld, m: usize, a: usize, x: f32, z: f32) {
    let info = w.monsters.info[m];
    let Some(spill) = w.db.monsters.get(info.def.index()).and_then(|d| d.spill) else {
        return;
    };
    for _ in 0..spill.chests {
        roll_chest(
            w,
            a as u16,
            x,
            z,
            u16::from(info.level),
            DropRank::Chest,
            true,
        );
    }
    let gems = rng_int_u32(
        &mut w.rng_loot,
        u32::from(spill.gems[0]),
        u32::from(spill.gems[1]),
    );
    for _ in 0..gems {
        rift::first_grade_gem(w, a);
    }
}

/// What earned a torn page roll (`notebooks.json`: `elite` or `chest`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PageSource {
    /// An elite or boss kill, per avatar that earns it.
    Elite = 1,
    /// A dungeon's clear chest or a rift's guardian, per avatar paid.
    Chest = 2,
}

/// Rolls a torn page for avatar `a` (mmo.md §13.4 "Torn pages"): every notebook the character
/// has not finished rolls its chance in table order, and the first hit gives one page it does not
/// have yet. At most one page per call; a full notebook never rolls. The roll is a hash of the
/// zone seed, the tick, the character and `salt`, not `rng_loot`, so it moves no other drop.
/// Returns whether a page was given.
pub fn torn_page(w: &mut ZoneWorld, a: usize, source: PageSource, salt: u32) -> bool {
    use rb_sim_content::world::{MAX_NOTEBOOKS, NOTEBOOK_PAGES_MAX};
    let Some(log) = w.quests.logs.get(a) else {
        return false;
    };
    let have = log.pages;
    let mut h = mix64(
        w.cfg.seed
            ^ mix64(w.tick ^ log.seed.rotate_left(23))
            ^ ((a as u64) << 40)
            ^ (u64::from(salt) << 8)
            ^ source as u64,
    );
    for (n, nb) in w.db.notebooks.rows().iter().enumerate().take(MAX_NOTEBOOKS) {
        let pages = nb.pages.len().min(NOTEBOOK_PAGES_MAX);
        let base = n * NOTEBOOK_PAGES_MAX;
        let missing = (0..pages).filter(|p| !have.has(base + p)).count();
        h = mix64(h.wrapping_add(n as u64 + 1));
        if missing == 0 {
            continue;
        }
        let chance = match source {
            PageSource::Elite => nb.elite,
            PageSource::Chest => nb.chest,
        };
        // The top 24 bits as a fraction in [0, 1).
        if ((h >> 40) as f32) / 16_777_216.0 >= chance {
            continue;
        }
        let pick = (mix64(h ^ 0x5bd1_e995) % missing as u64) as usize;
        let Some(page) = (0..pages).filter(|p| !have.has(base + p)).nth(pick) else {
            continue;
        };
        return quests::grant_page(w, a, n, page);
    }
    false
}

/// splitmix64's finalizer: a well-spread 64-bit hash of `x`.
#[inline]
fn mix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// The stream of the mount roll: its own generator, so a mount never shifts the other drops.
const MOUNT_STREAM: u64 = 0x6d6f_756e_7473;

/// Whether mount base `b` drops at monster level `level` (the special ones are rewards only).
#[inline]
fn mount_drops(b: &ItemBaseDef, level: u16) -> bool {
    b.kind == ItemKind::Mount && !b.special && u16::from(b.levels[0]) <= level
}

/// A mount, rarely, from an elite or a world boss (§13.3): magic and better, by
/// `item_rules.mount.drop_rarity`, never bound (it trades). A world boss adds its pity
/// (`mount.boss_pity`): each kill without a mount raises the next one's chance.
fn mount_drop(w: &mut ZoneWorld, m: usize, a: usize, world_boss: bool, x: f32, z: f32) {
    let info = w.monsters.info[m];
    let db = w.db;
    let rules = &db.item_rules.mount;
    let pity = rules.boss_pity.filter(|_| world_boss);
    let chance = if world_boss {
        let misses = pity.map_or(0, |p| quests::counter(w, a, p.counter.index()));
        rules.boss_chance + pity.map_or(0.0, |p| p.step) * f32::from(misses)
    } else if DropRank::from(info.rank) == DropRank::Elite {
        rules.elite_chance
    } else {
        return;
    };
    let seed =
        w.cfg.seed ^ w.tick.rotate_left(17) ^ ((m as u64) << 40) ^ ((a as u64) << 56) ^ w.next_uid;
    let mut rng = Pcg32::new(seed, MOUNT_STREAM);
    let won = rng_chance(&mut rng, chance.min(1.0));
    if let Some(p) = pity {
        // A miss counts up (to the counter's `max`); a mount starts the count again.
        let n = if won { i16::MIN } else { 1 };
        quests::counter_add(w, a as u16, p.counter.index(), n);
    }
    if !won {
        return;
    }
    let rarity = mount_rarity(&rules.drop_rarity, &mut rng);
    let level = u16::from(info.level);
    let rows = db.item_bases.rows();
    let count = rows.iter().filter(|b| mount_drops(b, level)).count() as u32;
    if count == 0 {
        return;
    }
    let pick = rng.below(count) as usize;
    let Some(base) = rows
        .iter()
        .enumerate()
        .filter(|(_, b)| mount_drops(b, level))
        .nth(pick)
        .map(|(i, _)| ItemBaseId(i as u16))
    else {
        return;
    };
    let uid = take_uid(w);
    let item = mount_item(uid, base, rarity, level);
    scatter_loot(w, DropPayload::Item(item), a as u16, x, z, 1.0);
}

/// A mount rarity by `item_rules.mount.drop_rarity` weights.
fn mount_rarity(weights: &[(Rarity, u16)], rng: &mut Pcg32) -> Rarity {
    let total: u32 = weights.iter().map(|&(_, wt)| u32::from(wt)).sum();
    let mut roll = rng.below(total.max(1));
    for &(r, wt) in weights {
        if roll < u32::from(wt) {
            return r;
        }
        roll -= u32::from(wt);
    }
    Rarity::Magic
}

/// The boss's own mount (`BossDef.mount`, §13.3): its colours and shape, no more speed than any
/// other mount of its rarity. Rolled at `mount.own_chance` for each avatar that earns the kill,
/// on its own stream, never bound.
fn own_mount_drop(w: &mut ZoneWorld, m: usize, a: usize, x: f32, z: f32) {
    let Some(base) = endgame::bosses::own_mount(w, m) else {
        return;
    };
    let rules = &w.db.item_rules.mount;
    let seed = w.cfg.seed
        ^ w.tick.rotate_left(23)
        ^ ((m as u64) << 40)
        ^ ((a as u64) << 56)
        ^ w.next_uid.rotate_left(7);
    let mut rng = Pcg32::new(seed, MOUNT_STREAM ^ 0x6f77_6e00);
    if !rng_chance(&mut rng, rules.own_chance) {
        return;
    }
    let rarity = mount_rarity(&rules.drop_rarity, &mut rng);
    let level = u16::from(w.monsters.info[m].level);
    let uid = take_uid(w);
    let item = mount_item(uid, base, rarity, level);
    scatter_loot(w, DropPayload::Item(item), a as u16, x, z, 1.0);
}

/// The boss's signature unique (`MonsterDef.drop_unique`), rolled once for each avatar that
/// earns the kill.
fn signature_unique(w: &mut ZoneWorld, m: usize, a: usize, x: f32, z: f32) {
    let Some(sig) =
        w.db.monsters
            .get(w.monsters.info[m].def.index())
            .and_then(|d| d.drop_unique)
    else {
        return;
    };
    if !rng_chance(&mut w.rng_loot, sig.chance) {
        return;
    }
    let uid = take_uid(w);
    let tier = world_tier(w);
    let item = generate_item(
        w.db,
        &mut w.rng_loot,
        uid,
        &RollOptions {
            ilvl: u16::from(w.monsters.info[m].level),
            rarity: Some(Rarity::Unique),
            class_id: Some(w.avatars.sheet[a].class_id),
            unique: Some(sig.unique),
            tier,
            ..RollOptions::default()
        },
    );
    scatter_loot(w, DropPayload::Item(item), a as u16, x, z, 1.0);
}

/// `scatter`: one payload around `(x, z)`, up to 1 unit from it, for `owner` alone.
pub fn scatter_one(w: &mut ZoneWorld, payload: DropPayload, owner: u16, x: f32, z: f32) {
    let (tx, tz) = scatter_target(w, x, z, 1.0);
    spawn(w, payload, owner, x, z, tx, tz, false);
}

/// One payload a monster dropped on avatar `by`'s roll, scattered up to `spread` units: an item is
/// anybody's ([`shared`]), the rest is `by`'s alone (M9).
pub fn scatter_loot(w: &mut ZoneWorld, payload: DropPayload, by: u16, x: f32, z: f32, spread: f32) {
    let (tx, tz) = scatter_target(w, x, z, spread);
    let owner = if shared(w, &payload, by) { NONE } else { by };
    spawn_by(w, payload, owner, by, x, z, tx, tz, false);
}

/// Whether what falls for avatar `by` is public: an unbound item (what a trade takes too). A
/// wanderer's or Scraper's drops stay its own, or players would farm the kills of bots.
fn shared(w: &ZoneWorld, payload: &DropPayload, by: u16) -> bool {
    matches!(payload, DropPayload::Item(it) if !it.bound) && !pvp::wanderer(w, usize::from(by))
}

/// The save key of avatar `a`'s character (`PvpRestore::key`).
fn key_of(w: &ZoneWorld, a: u16) -> u64 {
    w.pvp.per.get(usize::from(a)).map_or(0, |p| p.key)
}

/// Avatar `a` throws `item` out of its bag: public at once, a bound one its own. `false` when there
/// is no room for it.
pub(crate) fn throw(w: &mut ZoneWorld, a: u16, item: ItemInstance) -> bool {
    let v = w.avatars.mv[usize::from(a)];
    let payload = DropPayload::Item(item);
    let owner = if shared(w, &payload, a) { NONE } else { a };
    let from = key_of(w, a);
    let (tx, tz) = (v.x + 0.8, v.z + 0.4);
    let Some(id) = spawn_by(w, payload, owner, a, v.x, v.z, tx, tz, false) else {
        return false;
    };
    if let Some(d) = w.drops.list.iter_mut().rev().find(|d| d.id == id) {
        d.from = from;
        d.held = true;
    }
    true
}

/// An item avatar `a` lost to anybody who picks it up (a fallen carrier's cargo).
pub(crate) fn lose(w: &mut ZoneWorld, a: u16, item: ItemInstance, x: f32, z: f32) {
    let from = key_of(w, a);
    let (tx, tz) = scatter_target(w, x, z, 1.0);
    if let Some(id) = spawn(w, DropPayload::Item(item), NONE, x, z, tx, tz, false)
        && let Some(d) = w.drops.list.iter_mut().rev().find(|d| d.id == id)
    {
        d.from = from;
        d.held = true;
    }
}

/// Where a scattered drop glides to.
fn scatter_target(w: &mut ZoneWorld, x: f32, z: f32, spread: f32) -> (f32, f32) {
    let ang = w.rng_loot.next_f32() * core::f32::consts::TAU;
    let r = 0.5 + w.rng_loot.next_f32() * spread;
    let (s, c) = sin_cos(ang);
    (x + c * r, z + s * r)
}

/// A red name's dropped equipment (§15.5): `killer`'s alone for [`PK_PRIORITY`] seconds, then
/// public, and it stays at least [`PK_LIFE`]. With no killer (a guard) it is public at once.
/// `victim` wore it.
pub fn scatter_pk(
    w: &mut ZoneWorld,
    payload: DropPayload,
    victim: u16,
    killer: u16,
    x: f32,
    z: f32,
) {
    let from = key_of(w, victim);
    let (tx, tz) = scatter_target(w, x, z, 1.0);
    let life = life_of(w, &payload);
    // Not through `spawn`: the item has already left its wearer, so the killer's cap must not
    // refuse it.
    let Some(id) = place(w, payload, killer, NONE, x, z, tx, tz, false, life) else {
        return;
    };
    if let Some(d) = w.drops.list.iter_mut().rev().find(|d| d.id == id) {
        d.life = d.life.max(PK_LIFE);
        d.from = from;
        d.held = true;
        if killer != NONE {
            d.public_at = PK_PRIORITY;
        }
    }
}

/// `spawn`: places one drop. `keep` drops never despawn. Its id, or `None` when the pool is full
/// or its owner already has [`OWNER_DROPS`] worth more on the ground.
#[allow(clippy::too_many_arguments)]
pub fn spawn(
    w: &mut ZoneWorld,
    payload: DropPayload,
    owner: u16,
    x: f32,
    z: f32,
    tx: f32,
    tz: f32,
    keep: bool,
) -> Option<u32> {
    spawn_by(w, payload, owner, owner, x, z, tx, tz, keep)
}

/// [`spawn`] of a drop `owner` may take and that counts for avatar `by`.
#[allow(clippy::too_many_arguments)]
fn spawn_by(
    w: &mut ZoneWorld,
    payload: DropPayload,
    owner: u16,
    by: u16,
    x: f32,
    z: f32,
    tx: f32,
    tz: f32,
    keep: bool,
) -> Option<u32> {
    let life = life_of(w, &payload);
    if by != NONE && !keep && !owner_room(w, by, &payload, life) {
        w.drops.dropped = w.drops.dropped.saturating_add(1);
        return None;
    }
    place(w, payload, owner, by, x, z, tx, tz, keep, life)
}

/// [`spawn_by`] without the owner cap: only the pool's size refuses it, once no drop left behind
/// ([`Drop::orphan`]) can make room.
#[allow(clippy::too_many_arguments)]
fn place(
    w: &mut ZoneWorld,
    payload: DropPayload,
    owner: u16,
    by: u16,
    x: f32,
    z: f32,
    tx: f32,
    tz: f32,
    keep: bool,
    life: f32,
) -> Option<u32> {
    if w.drops.list.len() >= MAX_DROPS && !evict(w, |d| d.orphan) {
        w.drops.dropped = w.drops.dropped.saturating_add(1);
        return None;
    }
    let id = w.drops.next_id;
    w.drops.next_id = w.drops.next_id.wrapping_add(1).max(1);
    w.drops.list.push(Drop {
        id,
        payload,
        owner,
        by,
        from: 0,
        x,
        z,
        tx,
        tz,
        age: if keep { 1.0 } else { 0.0 },
        keep,
        satchel: false,
        warned: false,
        orphan: false,
        held: false,
        life,
        public_at: 0.0,
    });
    w.events.push(
        // A public drop is told to the avatar whose roll it was.
        loot_event(
            ZoneEventKind::LootDropped,
            if owner == NONE { by } else { owner },
            id,
            &payload,
        )
        .at(x, z),
    );
    Some(id)
}

/// Removes the least worth of the drops `of` names, the oldest of equal worth. `false` when there
/// is none.
fn evict(w: &mut ZoneWorld, of: impl Fn(&Drop) -> bool) -> bool {
    let mut low = None;
    let mut low_worth = f32::MAX;
    for (i, d) in w.drops.list.iter().enumerate() {
        if of(d) && worth(d) < low_worth {
            low_worth = worth(d);
            low = Some(i);
        }
    }
    if let Some(i) = low {
        w.drops.list.remove(i);
    }
    low.is_some()
}

/// Makes room for one more drop of `owner` under [`OWNER_DROPS`]: at the cap it evicts the
/// owner's least worth drop that is not kept, the oldest of equal worth, unless the new one is
/// worth less still. `false` when the new one is refused.
fn owner_room(w: &mut ZoneWorld, owner: u16, payload: &DropPayload, life: f32) -> bool {
    let mut count = 0;
    let mut low = usize::MAX;
    let mut low_worth = f32::MAX;
    for (i, d) in w.drops.list.iter().enumerate() {
        // A claim on a red name's drop is not the owner's own loot: `by` is nobody there.
        if d.by != owner || d.keep || d.satchel {
            continue;
        }
        count += 1;
        let v = worth(d);
        // The list is in spawn order: the first of a worth is the oldest.
        if v < low_worth {
            low_worth = v;
            low = i;
        }
    }
    if count < OWNER_DROPS {
        return true;
    }
    let new_worth = if payload.is_item() { life } else { 0.0 };
    if low == usize::MAX || new_worth < low_worth {
        return false;
    }
    let gone = w.drops.list.remove(low);
    if w.drops.wanted[usize::from(owner)] == gone.id {
        w.drops.wanted[usize::from(owner)] = 0;
    }
    true
}

/// `Loot.chest`: scatters `rank` loot of `level` around `(x, z)` for `owner`, without the
/// night bonus. Returns how many drops were made.
pub fn chest(w: &mut ZoneWorld, owner: u16, x: f32, z: f32, level: u16, rank: DropRank) -> usize {
    roll_chest(w, owner, x, z, level, rank, false)
}

/// [`chest`]; `monster`: a monster dropped it, so its items are anybody's ([`scatter_loot`]).
fn roll_chest(
    w: &mut ZoneWorld,
    owner: u16,
    x: f32,
    z: f32,
    level: u16,
    rank: DropRank,
    monster: bool,
) -> usize {
    let a = owner as usize;
    if !w.avatars.used.get(a).copied().unwrap_or(false) {
        return 0;
    }
    let key_loot = endgame::keys::loot_mul(w);
    let d = &w.avatars.build[a];
    let tier = world_tier(w);
    let list: DropList = roll_drops(
        w.db,
        &mut w.rng_loot,
        &mut w.next_uid,
        &DropContext {
            rank,
            level,
            class_id: w.avatars.sheet[a].class_id,
            magic_find: d.derived.magic_find * key_loot,
            gold_find: d.derived.gold_find,
            difficulty: w.cfg.difficulty,
            tier,
            night: 0.0,
            monster: None,
            zone: w.quests.zone,
        },
    );
    let before = w.drops.list.len();
    for loot in list.as_slice() {
        if monster {
            scatter_loot(w, (*loot).into(), owner, x, z, 1.0);
        } else {
            scatter_one(w, (*loot).into(), owner, x, z);
        }
    }
    w.drops.list.len() - before
}

fn loot_event(kind: ZoneEventKind, owner: u16, id: u32, payload: &DropPayload) -> ZoneEvent {
    let (n, extra, other) = match payload {
        DropPayload::Gold(n) => (*n as f32, 0.0, NONE),
        DropPayload::Item(it) => (1.0, it.rarity as u8 as f32, it.base.0),
        DropPayload::Material { id, count } => (f32::from(*count), f32::from(id.0), NONE),
        DropPayload::Potion(n) => (f32::from(*n), 0.0, NONE),
    };
    ZoneEvent::new(kind, owner, other)
        .ab(n, extra)
        .value(id)
        .flags(payload.kind())
}

// ---------------------------------------------------------------------------------------------
// The step

/// The loot step: moves, takes and expires drops (`Loot.update`).
pub fn run(w: &mut ZoneWorld) {
    let dt = w.dt;
    let glide = (dt * 8.0).min(1.0);
    let mut write = 0;
    let mut i = 0;
    while i < w.drops.list.len() {
        let mut d = w.drops.list[i];
        i += 1;
        d.age += dt;
        d.x += (d.tx - d.x) * glide;
        d.z += (d.tz - d.z) * glide;
        let item = d.payload.is_item();
        let mut gone = false;
        if d.public_at > 0.0 && d.age >= d.public_at {
            d.owner = NONE;
            d.public_at = 0.0;
        }
        if d.age > 0.45 {
            if d.owner != NONE {
                let owner = d.owner;
                gone = attract(w, &mut d, owner as usize, item);
            } else {
                // Public: the nearest live avatar within the magnet range draws it; an item,
                // the nearest one that asked for it; a tonic, one with a free charge.
                let (mut best, mut best_d2) = (NONE, MAGNET * MAGNET);
                for a in 0..w.avatars.used.len() {
                    if !w.avatars.used[a]
                        || w.avatars.life[a].dead
                        || (item && (w.drops.wanted[a] != d.id || pvp::wanderer(w, a)))
                        || belt_full(w, &d, a)
                    {
                        continue;
                    }
                    let v = &w.avatars.mv[a];
                    let d2 = len2(v.x - d.x, v.z - d.z);
                    if d2 < best_d2 {
                        best_d2 = d2;
                        best = a as u16;
                    }
                }
                if best != NONE {
                    gone = attract(w, &mut d, best as usize, item);
                }
            }
        }
        if !gone && !d.keep && d.age > d.life {
            gone = true;
        }
        if gone {
            continue;
        }
        w.drops.list[write] = d;
        write += 1;
    }
    w.drops.list.truncate(write);
}

/// Draws `d` to avatar `a` when it is in range and takes it in reach. Items need `a` to have
/// asked for this drop. `true` when the drop is gone.
fn attract(w: &mut ZoneWorld, d: &mut Drop, a: usize, item: bool) -> bool {
    if !w.avatars.used[a] || w.avatars.life[a].dead {
        return false;
    }
    let v = &w.avatars.mv[a];
    let d2 = len2(v.x - d.x, v.z - d.z);
    let range = if item { ITEM_RANGE } else { MAGNET };
    if d2 >= range * range || (item && w.drops.wanted[a] != d.id) || belt_full(w, d, a) {
        return false;
    }
    d.tx = v.x;
    d.tz = v.z;
    let reach = REACH + if item { 0.5 } else { 0.0 } + AVATAR_RADIUS;
    if d2 >= reach * reach {
        return false;
    }
    match take(w, d, a) {
        Take::Yes => true,
        Take::Full => {
            // A public item waits for nobody: ask again with room in the bag.
            let public = item && d.owner == NONE;
            if public {
                w.drops.wanted[a] = 0;
            }
            if public || !d.warned {
                d.warned = true;
                w.events.push(
                    ZoneEvent::new(ZoneEventKind::BagFull, a as u16, NONE)
                        .value(d.id)
                        .at(d.x, d.z),
                );
            }
            false
        }
        Take::No => false,
    }
}

/// A tonic whose taker has no room for it: the belt is full (`add_potion` would refuse). The drop
/// stays where it fell until a charge is used (issue 238): it is never drawn after the avatar.
fn belt_full(w: &ZoneWorld, d: &Drop, a: usize) -> bool {
    matches!(d.payload, DropPayload::Potion(_)) && {
        let full = w.avatars.build[a].derived.potion_charges.max(0) as u16;
        w.potions(a as u16) >= full
    }
}

enum Take {
    Yes,
    /// The bag is full: warn once.
    Full,
    No,
}

/// `take`: puts the payload in avatar `a`'s purse, tonic belt, materials or bag.
fn take(w: &mut ZoneWorld, d: &Drop, a: usize) -> Take {
    match d.payload {
        DropPayload::Gold(n) => {
            let g = vendors::goods_mut(w, a);
            let before = g.gold;
            g.gold = g.gold.saturating_add(n);
            let got = i64::from(g.gold - before);
            let reason = if d.satchel {
                GoldReason::Satchel
            } else {
                GoldReason::Loot
            };
            economy::note(w, a, reason, got);
            if d.satchel {
                stakes::recovered(w, a);
            }
        }
        DropPayload::Potion(_) => {
            if !w.add_potion(a as u16) {
                return Take::No;
            }
        }
        DropPayload::Material { id, count } => {
            add_material(
                &mut w.avatars.sheet[a].inventory.materials,
                id,
                u32::from(count),
            );
        }
        DropPayload::Item(item) => {
            let Some(idx) = crate::rpg::inventory::first_free(&w.avatars.sheet[a].inventory.bag)
            else {
                return Take::Full;
            };
            // It had an owner: the save must say it changed hands (§16.3).
            if d.from != 0
                && d.from != key_of(w, a as u16)
                && !w.drops.takes[a].push(LootTake {
                    uid: item.uid,
                    from: d.from,
                    giver: [0; 16],
                    at_unix_ms: w.unix_ms,
                })
            {
                return Take::No;
            }
            if !d.held && d.from == 0 {
                news::item_taken(w, a, &item);
            }
            if let Some(u) = item.unique {
                book::on_unique(w, a, u);
            }
            w.avatars.sheet[a].inventory.bag[idx as usize] = Some(item);
        }
    }
    w.events
        .push(loot_event(ZoneEventKind::Pickup, a as u16, d.id, &d.payload).at(d.x, d.z));
    Take::Yes
}

/// `PickUp { drop }`: avatar `a` asks for drop `id`, its own or a public one (items are taken only
/// on request). A wanderer or Scraper takes no public item.
pub fn want(w: &mut ZoneWorld, a: usize, id: u32) {
    if !w.avatars.used[a] || w.avatars.life[a].dead {
        return;
    }
    let s = a as u16;
    let bot = pvp::wanderer(w, a);
    if w.drops
        .list
        .iter()
        .any(|d| d.id == id && (d.owner == s || (d.owner == NONE && !(bot && d.payload.is_item()))))
    {
        w.drops.wanted[a] = id;
    }
}

/// Avatar `s` left: its own drops and its pickup request go. Its public drops stay for the
/// others, and a red name's drop it had the first claim on turns public.
pub(crate) fn forget(w: &mut ZoneWorld, s: u16) {
    w.drops.list.retain_mut(|d| {
        if d.by == s && d.owner == NONE {
            d.by = NONE;
            d.orphan = true;
            true
        } else if d.owner != s {
            true
        } else if d.public_at > 0.0 {
            d.owner = NONE;
            d.public_at = 0.0;
            true
        } else {
            false
        }
    });
    let i = s as usize;
    if i < MAX_AVATARS {
        w.drops.wanted[i] = 0;
        w.drops.takes[i].clear();
    }
}

/// Debug kit: moves every unkept drop of avatar `s` to its last half minute, so it is `expiring`.
#[cfg(feature = "debug-tools")]
pub(crate) fn age_to_expiry(w: &mut ZoneWorld, s: u16) {
    for d in w.drops.list.iter_mut().filter(|d| d.by == s && !d.keep) {
        d.age = d.age.max(d.life - WARN_LEFT / 2.0);
    }
}

/// Hashes the drop pool.
pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    for d in &w.drops.list {
        h.u32(d.id);
        h.u32(u32::from(d.owner));
        h.u32(u32::from(d.by));
        h.u64(d.from);
        h.f32(d.x);
        h.f32(d.z);
        h.f32(d.age);
        h.f32(d.life);
        h.f32(d.public_at);
        h.u32(u32::from(d.payload.kind()));
        match d.payload {
            DropPayload::Gold(n) => h.u32(n),
            DropPayload::Item(it) => {
                h.u64(it.uid);
                h.u32(u32::from(it.base.0));
                h.u32(it.rarity as u32);
            }
            DropPayload::Material { id, count } => {
                h.u32(u32::from(id.0));
                h.u32(u32::from(count));
            }
            DropPayload::Potion(n) => h.u32(u32::from(n)),
        }
    }
    h.u32(w.drops.dropped);
    h.u64(w.next_uid);
    for s in w.rng_loot.state() {
        h.u32(s);
    }
}

#[cfg(test)]
mod page_tests {
    use rb_sim_content::Content;
    use rb_sim_content::ids::ClassId;
    use rb_sim_content::world::NOTEBOOK_PAGES_MAX;
    use rb_sim_rng::Pcg32;

    use super::{PageSource, torn_page};
    use crate::rpg::build::CharacterSheet;
    use crate::zone::ZoneEventKind;
    use crate::zone::systems::quests::{self, QuestLog, quest_code};
    use crate::zone::systems::zones::{ZoneEntry, entry_point};
    use crate::zone::terrain::{DungeonTheme, ZoneTerrain};
    use crate::zone::world::{ZoneConfig, ZoneWorld};

    fn content() -> &'static Content {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../../content/gen/content.bin"
        );
        let bytes = std::fs::read(path).unwrap();
        Box::leak(Box::new(Content::decode(&bytes).unwrap()))
    }

    /// A dungeon with one character whose quest log is `log`.
    fn world(log: QuestLog) -> (ZoneWorld, usize) {
        let content = content();
        let terrain = ZoneTerrain::generate_dungeon(9, DungeonTheme::from_u8(0));
        let start = entry_point(&terrain, ZoneEntry::Start, u16::MAX);
        let mut w = ZoneWorld::new(ZoneConfig::dungeon(9), &content.db, terrain).unwrap();
        let class = ClassId(content.db.classes.find("warden").unwrap() as u16);
        let mut uid = 1;
        let s = CharacterSheet::new_starter(&content.db, class, &mut Pcg32::new(5, 1), &mut uid);
        let a = w.join_avatar(&s, start.0, start.1).unwrap();
        w.set_quests(a, &log);
        (w, usize::from(a))
    }

    fn total_pages(w: &ZoneWorld) -> u32 {
        w.db.notebooks
            .rows()
            .iter()
            .map(|n| n.pages.len() as u32)
            .sum()
    }

    #[test]
    fn the_content_has_three_notebooks_with_titles() {
        let db = &content().db;
        assert_eq!(db.notebooks.len(), 3);
        for nb in db.notebooks.rows() {
            assert!(db.titles.get(nb.title.index()).is_some(), "{}", nb.key);
            assert!(nb.pages.len() <= NOTEBOOK_PAGES_MAX);
        }
    }

    #[test]
    fn chest_rolls_find_every_page_once_and_never_a_page_twice() {
        let (mut w, a) = world(QuestLog::new());
        let total = total_pages(&w);
        let mut found = 0;
        for salt in 0..20_000u32 {
            let before = w.quests.logs[a].pages;
            let gave = torn_page(&mut w, a, PageSource::Chest, salt);
            let after = w.quests.logs[a].pages;
            if gave {
                found += 1;
                // Exactly one new bit, never one already held.
                assert_eq!(after.count(), before.count() + 1);
                for i in 0..after.words.len() {
                    assert_eq!(after.words[i] & before.words[i], before.words[i]);
                }
            } else {
                assert_eq!(after, before);
            }
        }
        assert_eq!(found, total, "every page found, none twice");
        assert_eq!(w.quests.logs[a].pages.count(), total);
        // Every notebook is full now: nothing more ever drops.
        assert!(!torn_page(&mut w, a, PageSource::Chest, 7));
        assert!(!torn_page(&mut w, a, PageSource::Elite, 7));
        for nb in w.db.notebooks.rows() {
            assert!(w.quests.logs[a].titles.has(nb.title.index()), "{}", nb.key);
        }
    }

    #[test]
    fn elite_rolls_hit_about_as_often_as_the_table_says() {
        let (mut w, a) = world(QuestLog::new());
        let fresh = w.quests.logs[a];
        let tries = 20_000u32;
        let mut hits = 0;
        for salt in 0..tries {
            w.quests.logs[a] = fresh;
            if torn_page(&mut w, a, PageSource::Elite, salt) {
                hits += 1;
            }
        }
        // Three notebooks at `elite` each: 1 - (1 - p)^3 of the kills.
        let miss: f32 =
            w.db.notebooks
                .rows()
                .iter()
                .map(|n| 1.0 - n.elite)
                .product();
        let want = 1.0 - miss;
        let got = hits as f32 / tries as f32;
        assert!((got - want).abs() < want * 0.25, "got {got}, want {want}");
    }

    #[test]
    fn a_page_already_owned_is_refused() {
        let (mut w, a) = world(QuestLog::new());
        assert!(quests::grant_page(&mut w, a, 0, 1));
        let version = w.quests.logs[a].version;
        assert!(!quests::grant_page(&mut w, a, 0, 1));
        assert_eq!(
            w.quests.logs[a].version, version,
            "a refused page changes nothing"
        );
        assert!(
            !quests::grant_page(&mut w, a, 0, NOTEBOOK_PAGES_MAX),
            "no such page"
        );
        assert!(!quests::grant_page(&mut w, a, 99, 0), "no such notebook");
    }

    #[test]
    fn the_last_page_grants_the_notebook_title_once() {
        let (mut w, a) = world(QuestLog::new());
        let nb = w.db.notebooks.get(1).unwrap();
        let title = nb.title.index();
        let pages = nb.pages.len();
        for p in 0..pages {
            assert!(
                !w.quests.logs[a].titles.has(title),
                "not before the last page"
            );
            assert!(quests::grant_page(&mut w, a, 1, p));
        }
        assert!(w.quests.logs[a].titles.has(title));
        let page_events: Vec<_> = w
            .events
            .as_slice()
            .iter()
            .filter(|e| e.kind == ZoneEventKind::Quest && e.value == quest_code::PAGE)
            .collect();
        assert_eq!(page_events.len(), pages);
        assert!(
            page_events
                .iter()
                .all(|e| e.other == 1 && e.actor as usize == a)
        );
        assert_eq!(
            page_events.last().unwrap().b,
            1.0,
            "the last page completes it"
        );
        assert_eq!(page_events[0].b, 0.0);
        let titles = w
            .events
            .as_slice()
            .iter()
            .filter(|e| e.kind == ZoneEventKind::Quest && e.value == quest_code::TITLE)
            .count();
        assert_eq!(titles, 1);
    }
}

/// A tonic the hero has no room for stays where it fell (issue 238): the magnet draws in only what
/// `take` can take.
#[cfg(test)]
mod tonic_tests {
    use std::sync::LazyLock;

    use rb_sim_content::Content;
    use rb_sim_content::ids::ClassId;
    use rb_sim_rng::Pcg32;

    use super::{DropPayload, MAGNET, spawn};
    use crate::rpg::build::CharacterSheet;
    use crate::zone::state::NONE;
    use crate::zone::systems::zones::{ZoneEntry, entry_point};
    use crate::zone::terrain::{DungeonTheme, ZoneTerrain};
    use crate::zone::world::{ZoneConfig, ZoneWorld};

    fn content() -> &'static Content {
        static CONTENT: LazyLock<Content> = LazyLock::new(|| {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../../../content/gen/content.bin"
            );
            Content::decode(&std::fs::read(path).unwrap()).unwrap()
        });
        &CONTENT
    }

    fn world() -> (ZoneWorld, (f32, f32)) {
        let content = content();
        let terrain = ZoneTerrain::generate_dungeon(9, DungeonTheme::from_u8(0));
        let mut w = ZoneWorld::new(ZoneConfig::dungeon(9), &content.db, terrain).unwrap();
        let class = ClassId(content.db.classes.find("warden").unwrap() as u16);
        let start = entry_point(&w.terrain, ZoneEntry::Start, u16::MAX);
        for i in 0..2u16 {
            let mut uid = 1;
            let s = CharacterSheet::new_starter(
                &content.db,
                class,
                &mut Pcg32::new(5, u64::from(i)),
                &mut uid,
            );
            w.join_avatar(&s, start.0 + f32::from(i) * 0.5, start.1)
                .unwrap();
        }
        (w, start)
    }

    fn potions(w: &ZoneWorld, a: usize) -> u16 {
        w.potions(a as u16)
    }

    fn only_drop(w: &ZoneWorld) -> (f32, f32) {
        assert_eq!(w.drops.list.len(), 1, "the tonic is still on the ground");
        (w.drops.list[0].x, w.drops.list[0].z)
    }

    #[test]
    fn a_full_belt_leaves_the_tonic_where_it_fell() {
        let (mut w, start) = world();
        let a = 0;
        let (x, z) = (start.0 + MAGNET - 1.0, start.1);
        let full = potions(&w, a);
        assert!(full > 0, "a warden carries tonics");
        for owner in [a as u16, NONE] {
            for b in 0..2u16 {
                w.set_potions(b, full, 0);
            }
            spawn(&mut w, DropPayload::Potion(0), owner, x, z, x, z, false).unwrap();
            for _ in 0..40 {
                w.tick();
            }
            let (dx, dz) = only_drop(&w);
            assert!(
                (dx - x).abs() < 0.01 && (dz - z).abs() < 0.01,
                "it did not glide"
            );
            assert_eq!(potions(&w, a), full);
            w.drops.list.clear();
        }
    }

    #[test]
    fn a_free_charge_draws_the_tonic_in() {
        let (mut w, start) = world();
        let a = 0;
        let (x, z) = (start.0 + MAGNET - 1.0, start.1);
        let full = potions(&w, a);
        // One drunk: the belt has room, and the tonic on the ground comes in. Public: the other
        // avatar, full and nearer, is skipped.
        for owner in [a as u16, NONE] {
            w.set_potions(a as u16, full - 1, 0);
            spawn(&mut w, DropPayload::Potion(0), owner, x, z, x, z, false).unwrap();
            for _ in 0..40 {
                w.tick();
            }
            assert!(w.drops.list.is_empty(), "the tonic was taken");
            assert_eq!(potions(&w, a), full, "by avatar a, not the full one");
        }
    }
}
