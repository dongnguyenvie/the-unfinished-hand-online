//! The whole zone sim under the allocation counter (mmo.md §19 T1, server.md §7): town
//! services, open-world fights, PvP, a house war, world bosses and lairs, a keyed tier IV
//! dungeon, a rift, an arena match, an event instance and the Tamer's companions against
//! every monster of the content. Every measured tick allocates
//! nothing, and each scenario checks that the systems it is there for did their work: a tick
//! that allocates nothing because nothing happened proves nothing.
//!
//! Set-up (joining, gear, spawning, teleports of the set-up) is outside the counter. What the
//! room calls while a zone runs (`apply`, `tick`, the drains) is inside it.

use std::sync::LazyLock;

use allocation_counter::measure;
use rb_sim_content::common::{Attr, BaseSlot, Element, MonsterRank, NpcRole, Rarity};
use rb_sim_content::ids::{
    ClassId, GemId, ItemBaseId, MasteryNodeId, MaterialId, MonsterId, NpcId, ParamId, PetId,
    RecipeId, SkillId, ZoneId,
};
use rb_sim_content::quests::ObjectKind;
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::len2;
use rb_sim_rng::Pcg32;

use crate::rpg::build::{CharacterSheet, CompiledParams};
use crate::rpg::inventory::{EquipSlot, Inventory, add_gem, add_material};
use crate::rpg::items::{DropRank, ItemInstance};
use crate::rpg::tree::{BAR_SIZE, NodeIndex, TreeAllocation, build_tree, can_allocate};
use crate::zone::systems::arena::ArenaPhase;
use crate::zone::systems::behaviors::Partner;
use crate::zone::systems::crafting::CraftOp;
use crate::zone::systems::endgame::EndgameOp;
use crate::zone::systems::glyphs;
use crate::zone::systems::mail::{self, OP_MAIL_ARRIVED, OP_MAIL_TAKE};
use crate::zone::systems::pets::{self, PetOrder};
use crate::zone::systems::progression::{self, skill_points};
use crate::zone::systems::pvp::{self, PkMode, PvpOp, PvpRestore, VENDETTA_GOLD, duel_code};
use crate::zone::systems::quests::{Ev, QuestEvent, QuestLog, QuestOp, quest_code};
use crate::zone::systems::rift::{OPEN_KEYSTONE, RiftPhase};
use crate::zone::systems::skills::{Aim, CastCtx};
use crate::zone::systems::trade::TradeOp;
use crate::zone::systems::vendors::{InvOp, VendorOp};
use crate::zone::systems::zones::{ZoneTarget, entry_point, walkable_near};
use crate::zone::systems::{endgame, hazards, loot, rift};
use crate::zone::systems::{placed, skills};
use crate::zone::terrain::{
    DEFAULT_WORLD_SEED, DungeonRoomKind, DungeonTheme, SiteNpcRole, ZONE_SIZE, ZoneTerrain,
};
use crate::zone::world::{MAX_HAZARDS, MailClaim, MailDelivery, MailOp, MarketEntry, MarketOp};
use crate::zone::{
    CastRequest, InputFrame, NONE, ProgressOp, ProgressState, Tonic, ZoneCommand, ZoneCommandKind,
    ZoneConfig, ZoneEntry, ZoneEventKind, ZoneWorld, event_flags,
};

// ---------------------------------------------------------------------------------------------
// Content and terrains

static CONTENT: LazyLock<Content> = LazyLock::new(|| {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    let bytes =
        std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate` first");
    Content::decode(&bytes).expect("valid content.bin")
});

fn db() -> &'static ContentDb {
    &CONTENT.db
}

/// Zone (0, 0): Hearthmere, its town and everything around it.
static HEARTHMERE: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0));
/// Open country.
static EAST: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 1, 0));
/// The Withy Fens, the first territory.
static FENS: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, -1, 1));

const DAY_MS: u64 = 86_400_000;
/// 00:00 UTC of a day: night in the sim's two-hour day.
const MIDNIGHT_MS: u64 = 20_005 * DAY_MS;
/// An hour later: the middle of the sim's day.
const NOON_MS: u64 = MIDNIGHT_MS + 3_600_000;
/// A Sunday, 13:00 UTC: the house war's scheduled start.
const WAR_MS: u64 = 20_002 * DAY_MS + 13 * 3_600_000;

fn class(key: &str) -> ClassId {
    ClassId(db().classes.find(key).expect(key) as u16)
}

fn monster(key: &str) -> MonsterId {
    MonsterId(db().monsters.find(key).expect(key) as u16)
}

fn material(key: &str) -> MaterialId {
    MaterialId(db().materials.find(key).expect(key) as u16)
}

fn base(key: &str) -> ItemBaseId {
    ItemBaseId(db().item_bases.find(key).expect(key) as u16)
}

fn npc_def(key: &str) -> NpcId {
    NpcId(db().npcs.find(key).expect(key) as u16)
}

fn sheet(class_key: &str, level: u8) -> CharacterSheet {
    let mut uid = 1;
    let mut s =
        CharacterSheet::new_starter(db(), class(class_key), &mut Pcg32::new(5, 1), &mut uid);
    s.level = level;
    s
}

/// A character with every skill of its class learned and a full bar.
fn caster(class_key: &str, level: u8) -> CharacterSheet {
    let mut s = sheet(class_key, level);
    let id = s.class_id;
    // The Cyborg starts with upgrades and legendary gear that change its skills.
    if db()
        .classes
        .get(id.index())
        .expect("class")
        .start_level
        .is_some()
    {
        s.inventory = Inventory::new();
    }
    s.tree = TreeAllocation::new();
    let tree = build_tree(db(), id);
    let mut bar = [None; BAR_SIZE];
    let mut next = 0;
    for (i, skill) in db().skills.rows().iter().enumerate() {
        if skill.class != id {
            continue;
        }
        assert!(
            s.tree.set_by_key(db(), &tree, &skill.key, 1),
            "{}",
            skill.key
        );
        if next < BAR_SIZE {
            bar[next] = Some(SkillId(i as u16));
            next += 1;
        }
    }
    s.bar = bar;
    s
}

fn quiet(seed: u64) -> ZoneConfig {
    ZoneConfig {
        spawning: false,
        ..ZoneConfig::overworld(seed)
    }
}

/// A whole zone of the overworld by its content key.
fn zone_world(cfg: ZoneConfig, terrain: &ZoneTerrain, zone: &str) -> ZoneWorld {
    let mut w = ZoneWorld::new(cfg, db(), terrain.clone()).expect("zone");
    w.set_zone(ZoneId(db().zones.find(zone).expect(zone) as u16));
    w
}

/// A walkable point with open ground around it, far from every site (no safe ring, no
/// guard).
fn open_ground(t: &ZoneTerrain, cx: f32, cz: f32) -> (f32, f32) {
    for i in -50..=50 {
        for j in -50..=50 {
            let (x, z) = (cx + i as f32 * 8.0, cz + j as f32 * 8.0);
            let clear = (-4..=4).all(|dx| {
                (-4..=4).all(|dz| t.is_walkable(x + dx as f32 * 2.0, z + dz as f32 * 2.0))
            });
            let far = t
                .sites()
                .iter()
                .all(|s| len2(s.x - x, s.z - z) > 70.0 * 70.0);
            if clear && far {
                return (x, z);
            }
        }
    }
    panic!("no open ground near ({cx}, {cz})");
}

/// Joins with the tree and the bar of `s` as they are: the settling of a class with branches would
/// leave a [`caster`] only the skills of its choice.
fn join(w: &mut ZoneWorld, s: &CharacterSheet, (x, z): (f32, f32)) -> u16 {
    let a = w.join_avatar(s, x, z).expect("a free avatar slot");
    if w.avatars.sheet[usize::from(a)].tree != s.tree {
        edit(w, a, |now| (now.tree, now.bar) = (s.tree, s.bar));
    }
    a
}

/// Joins beside the town's site NPC of `role` and gives the NPC's slot.
fn join_by(w: &mut ZoneWorld, s: &CharacterSheet, role: SiteNpcRole) -> (u16, u16) {
    let n = w
        .npcs()
        .list
        .iter()
        .position(|n| n.role == role as u8 && n.npc.is_none())
        .expect("a town npc");
    let at = (w.npcs().list[n].x + 0.5, w.npcs().list[n].z);
    (join(w, s, at), n as u16)
}

fn edit(w: &mut ZoneWorld, a: u16, f: impl FnOnce(&mut CharacterSheet)) {
    let mut s = w.avatars.sheet[usize::from(a)];
    f(&mut s);
    w.set_sheet(a, &s);
}

fn give_gold(w: &mut ZoneWorld, a: u16, gold: u32) {
    let mut g = *w.goods(a).expect("goods");
    g.gold = gold;
    w.set_goods(a, &g);
}

fn heal(w: &mut ZoneWorld, a: u16) {
    let l = &mut w.avatars.life[usize::from(a)];
    if !l.dead {
        l.hp = l.max_hp;
    }
}

fn stand(w: &mut ZoneWorld, a: u16, (x, z): (f32, f32)) {
    w.avatars.mv[usize::from(a)].x = x;
    w.avatars.mv[usize::from(a)].z = z;
}

/// The live monster closest to avatar `a`, within `range`.
fn nearest(w: &ZoneWorld, a: u16, range: f32) -> Option<usize> {
    let v = w.avatars.mv[usize::from(a)];
    let mut best = None;
    let mut best_d = range * range;
    for m in 0..w.monsters.used.len() {
        if !w.monsters.used[m] || w.monsters.life[m].dead {
            continue;
        }
        let p = w.monsters.pos[m];
        let d = len2(p.x - v.x, p.z - v.z);
        if d < best_d {
            best_d = d;
            best = Some(m);
        }
    }
    best
}

/// Leaves monster `m` one hit from death, so that the next real hit kills it.
fn weaken(w: &mut ZoneWorld, m: usize) {
    w.monsters.life[m].hp = w.monsters.life[m].hp.min(1.0);
    w.monsters.life[m].barrier = 0.0;
}

fn attack(w: &ZoneWorld, a: u16, m: usize) -> ZoneCommand {
    ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Target {
            target: w.monster_ref(m as u16),
            pursue: true,
        },
    }
}

/// Hits avatar `b` from `a` until a hit lands (a dodge is a roll).
fn land_hit(w: &mut ZoneWorld, a: u16, b: u16, base: f32) {
    let (a, b) = (usize::from(a), usize::from(b));
    let before = w.avatars.life[b].hp;
    for _ in 0..50 {
        w.pvp.clear_protection(b);
        pvp::hit_avatar(w, a, b, base, Element::Physical, &[], 1.0, 0.0);
        if w.avatars.life[b].dead || w.avatars.life[b].hp < before {
            return;
        }
    }
    panic!("no hit landed");
}

// ---------------------------------------------------------------------------------------------
// The meter

const OP_CODES: usize = 0x600;

/// What the measured ticks did, in fixed storage: recording allocates nothing.
struct Seen {
    events: [u32; 64],
    ok: [bool; OP_CODES],
    quest: [bool; 64],
    dot_hits: u32,
    monster_hits: u32,
    guard_hits: u32,
    duel_won: bool,
}

impl Seen {
    fn record(&mut self, w: &ZoneWorld) {
        for e in w.events() {
            self.events[e.kind as usize] += 1;
            match e.kind {
                ZoneEventKind::OpResult => {
                    if e.flags == 0
                        && let Some(ok) = self.ok.get_mut(e.value as usize)
                    {
                        *ok = true;
                    }
                }
                ZoneEventKind::Quest => {
                    if let Some(q) = self.quest.get_mut(e.value as usize) {
                        *q = true;
                    }
                }
                ZoneEventKind::Damage => {
                    self.dot_hits += u32::from(e.flags & event_flags::DOT != 0);
                    self.monster_hits += u32::from(e.flags & event_flags::FROM_MONSTER != 0);
                    self.guard_hits += u32::from(e.flags & event_flags::FROM_GUARD != 0);
                }
                ZoneEventKind::Duel => self.duel_won |= e.value == duel_code::WON,
                _ => {}
            }
        }
    }
}

struct Meter {
    name: &'static str,
    seen: Box<Seen>,
    ticks: u32,
}

impl Meter {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            seen: Box::new(Seen {
                events: [0; 64],
                ok: [false; OP_CODES],
                quest: [false; 64],
                dot_hits: 0,
                monster_hits: 0,
                guard_hits: 0,
                duel_won: false,
            }),
            ticks: 0,
        }
    }

    /// Runs `f` under the counter.
    fn call(&mut self, what: &str, f: impl FnOnce()) {
        let info = measure(f);
        assert_eq!(
            info.count_total, 0,
            "{}: {what} allocated after {} measured ticks: {info:?}",
            self.name, self.ticks
        );
    }

    /// Applies `cmds` and ticks once under the counter.
    fn tick(&mut self, w: &mut ZoneWorld, cmds: &[ZoneCommand]) {
        let info = measure(|| {
            w.apply(cmds);
            w.tick();
        });
        self.ticks += 1;
        assert_eq!(
            info.count_total, 0,
            "{}: measured tick {} allocated ({cmds:?}): {info:?}",
            self.name, self.ticks
        );
        self.seen.record(w);
    }

    fn run(&mut self, w: &mut ZoneWorld, n: u32) {
        for _ in 0..n {
            self.tick(w, &[]);
        }
    }

    fn send(&mut self, w: &mut ZoneWorld, avatar: u16, kind: ZoneCommandKind) {
        self.tick(w, &[ZoneCommand { avatar, kind }]);
    }

    /// Sends one operation and checks that it was carried out.
    fn ok(&mut self, w: &mut ZoneWorld, avatar: u16, kind: ZoneCommandKind, code: u16) {
        self.send(w, avatar, kind);
        let result = w
            .events()
            .iter()
            .find(|e| {
                e.kind == ZoneEventKind::OpResult && e.actor == avatar && e.value == u32::from(code)
            })
            .map(|e| e.flags);
        assert_eq!(result, Some(0), "{}: {kind:?}", self.name);
    }

    fn vendor(&mut self, w: &mut ZoneWorld, a: u16, npc: u16, op: VendorOp) {
        self.ok(w, a, ZoneCommandKind::Vendor { npc, op }, op.code());
    }

    fn inventory(&mut self, w: &mut ZoneWorld, a: u16, op: InvOp) {
        self.ok(w, a, ZoneCommandKind::Inventory(op), op.code());
    }

    fn craft(&mut self, w: &mut ZoneWorld, a: u16, op: CraftOp) {
        self.ok(w, a, ZoneCommandKind::Craft(op), op.code());
    }

    fn progress(&mut self, w: &mut ZoneWorld, a: u16, op: ProgressOp) {
        self.ok(w, a, ZoneCommandKind::Progress(op), op.code());
    }

    fn events(&self, kind: ZoneEventKind) -> u32 {
        self.seen.events[kind as usize]
    }

    /// Checks that each of `kinds` happened under the counter.
    fn saw(&self, kinds: &[ZoneEventKind]) {
        for &k in kinds {
            assert!(self.events(k) > 0, "{}: no {k:?} event", self.name);
        }
    }
}

#[test]
fn the_counter_sees_allocations_here() {
    let mut v: Vec<u32> = Vec::new();
    assert!(measure(|| v = std::hint::black_box(Vec::with_capacity(4))).count_total > 0);
    drop(v);
}

// ---------------------------------------------------------------------------------------------
// Town services: vendors, progression, crafting, market, mail, trade, discovery, the statue,
// day and night

fn town() -> ZoneWorld {
    let cfg = ZoneConfig {
        world_tier: db().rifts.unlock_tier.max(3),
        ..quiet(11)
    };
    let mut w = zone_world(cfg, &HEARTHMERE, "hearthmere");
    w.set_clock(NOON_MS);
    w
}

#[test]
fn town_vendors_and_bags_do_not_allocate() {
    let mut w = town();
    let (a, smith) = join_by(&mut w, &sheet("warden", 30), SiteNpcRole::Smith);
    let (b, alchemist) = join_by(&mut w, &sheet("warden", 30), SiteNpcRole::Alchemist);
    let (c, tinker) = join_by(&mut w, &sheet("strider", 30), SiteNpcRole::Tinker);
    for p in [a, b, c] {
        give_gold(&mut w, p, 100_000);
    }
    edit(&mut w, a, |s| {
        s.inventory.bag = [None; 33];
        for i in 0..5 {
            s.inventory.bag[i] = Some(ItemInstance::new(
                600 + i as u64,
                base("sword"),
                Rarity::Rare,
                10,
            ));
        }
        add_material(&mut s.inventory.materials, material("scrap"), 30);
        for slot in EquipSlot::ALL {
            if let Some(mut item) = s.inventory.equipment.get(slot).copied() {
                item.durability = 10;
                s.inventory.equipment.set(slot, Some(item));
            }
        }
    });
    edit(&mut w, b, |s| {
        add_material(&mut s.inventory.materials, material("sprout_leaf"), 6);
        add_material(&mut s.inventory.materials, material("puff_spore"), 4);
    });
    w.set_potions(b, 0, 0);
    let mut m = Meter::new("town vendors");
    m.run(&mut w, 40);

    m.inventory(&mut w, a, InvOp::Equip { bag: 0, slot: None });
    m.inventory(
        &mut w,
        a,
        InvOp::Unequip {
            slot: EquipSlot::Mainhand,
            to: None,
        },
    );
    m.inventory(&mut w, a, InvOp::Move { from: 1, to: 7 });
    m.inventory(&mut w, a, InvOp::Sort);
    m.inventory(&mut w, a, InvOp::Discard { bag: 0 });
    m.send(
        &mut w,
        a,
        ZoneCommandKind::Inventory(InvOp::Junk { bag: 1, junk: true }),
    );
    m.vendor(&mut w, a, smith, VendorOp::SellJunk);
    m.vendor(&mut w, a, smith, VendorOp::Sell { bag: 2 });
    m.vendor(&mut w, a, smith, VendorOp::BuyBack { item: 0 });
    m.vendor(&mut w, a, smith, VendorOp::RepairAll);
    m.vendor(&mut w, a, smith, VendorOp::Buy { item: 0 });
    m.vendor(&mut w, a, smith, VendorOp::Salvage { bag: 3 });
    edit(&mut w, a, |s| {
        add_material(&mut s.inventory.materials, material("sprout_leaf"), 3);
    });
    m.vendor(&mut w, a, smith, VendorOp::SellMaterials);
    m.vendor(&mut w, b, alchemist, VendorOp::Refill);
    m.vendor(&mut w, b, alchemist, VendorOp::BrewTonic);
    m.vendor(&mut w, b, alchemist, VendorOp::Tonic { boon: 0 });
    m.vendor(
        &mut w,
        c,
        tinker,
        VendorOp::Gamble {
            slot: BaseSlot::Weapon,
        },
    );
    w.avatars.life[usize::from(b)].hp *= 0.5;
    m.send(&mut w, b, ZoneCommandKind::Tonic(Tonic::Healing));
    m.run(&mut w, 100);

    let mut flows = [Default::default(), Default::default()];
    m.call("the gold ledger drain", || {
        flows = [w.take_gold_flows(a), w.take_gold_flows(c)];
    });
    m.saw(&[
        ZoneEventKind::OpResult,
        ZoneEventKind::Boon,
        ZoneEventKind::Tonic,
    ]);
}

#[test]
fn the_sage_and_meditation_do_not_allocate() {
    let cfg = ZoneConfig {
        afk_xp: true,
        ..quiet(11)
    };
    let mut w = zone_world(cfg, &HEARTHMERE, "hearthmere");
    w.set_clock(NOON_MS);
    let mut s = sheet("warden", 99);
    s.mastery_level = 40;
    let (a, sage) = join_by(&mut w, &s, SiteNpcRole::Warden);
    give_gold(&mut w, a, 100_000);
    let tree = build_tree(db(), class("warden"));
    let node = (0..tree.len() as u8)
        .map(NodeIndex)
        .find(|&n| {
            let s = &w.avatars.sheet[usize::from(a)];
            can_allocate(db(), &tree, &s.tree, n, skill_points(s)).is_ok()
        })
        .expect("an open node");
    let (young, _) = join_by(&mut w, &sheet("warden", 10), SiteNpcRole::Warden);
    w.set_progression(
        young,
        &ProgressState {
            account_max_level: 60,
            ..ProgressState::default()
        },
    );
    let mut m = Meter::new("sage");
    m.run(&mut w, 20);

    use ProgressOp as P;
    m.progress(
        &mut w,
        a,
        P::SpendStat {
            attr: Attr::Mind,
            points: 5,
        },
    );
    m.progress(&mut w, a, P::LearnSkill { node });
    m.progress(
        &mut w,
        a,
        P::SpendMastery {
            node: MasteryNodeId(0),
        },
    );
    m.progress(&mut w, a, P::SaveLoadout { slot: 0 });
    m.progress(&mut w, a, P::RespecSkills { npc: sage });
    m.progress(&mut w, a, P::LearnSkill { node });
    m.progress(&mut w, a, P::RefundSkill { npc: sage, node });
    m.progress(&mut w, a, P::RespecStats { npc: sage });
    m.progress(&mut w, a, P::RespecMastery { npc: sage });
    m.progress(&mut w, a, P::SwitchLoadout { slot: 0 });
    m.progress(
        &mut w,
        a,
        P::SetBar {
            slot: 1,
            skill: None,
        },
    );
    m.progress(&mut w, young, P::Meditate { on: true });
    m.run(&mut w, 20 * 70);
    m.progress(&mut w, young, P::Meditate { on: false });
    m.saw(&[ZoneEventKind::Meditation, ZoneEventKind::Xp]);
}

#[test]
fn crafting_market_mail_and_trade_do_not_allocate() {
    let mut w = town();
    let spot = (14.0, -6.0);
    let spot = walkable_near(w.terrain(), spot.0, spot.1);
    let a = join(&mut w, &sheet("warden", 30), spot);
    let b = join(&mut w, &sheet("strider", 30), (spot.0 + 0.5, spot.1));
    let smith = w
        .spawn_npc(npc_def("tamsin"), spot.0 + 1.0, spot.1)
        .expect("npc");
    let jeweller = w
        .spawn_npc(npc_def("vesper"), spot.0 - 1.0, spot.1)
        .expect("npc");
    let clerk = w
        .spawn_npc(npc_def("rowan"), spot.0, spot.1 + 1.0)
        .expect("npc");
    give_gold(&mut w, a, 100_000);
    give_gold(&mut w, b, 500);
    let grain = GemId(db().gems.find("vermilion_grain").expect("gem") as u16);
    edit(&mut w, a, |s| {
        s.inventory.bag = [None; 33];
        for key in ["soot", "scrap", "thread", "inkstone"] {
            add_material(&mut s.inventory.materials, material(key), 40);
        }
        add_material(&mut s.inventory.materials, material("burin_point"), 2);
        add_gem(&mut s.inventory.gems, grain, 4);
        for (i, uid) in [(0, 700), (1, 701), (2, 702)] {
            s.inventory.bag[i] = Some(ItemInstance::new(uid, base("sword"), Rarity::Rare, 10));
        }
    });
    edit(&mut w, b, |s| {
        s.inventory.bag = [None; 33];
        s.inventory.bag[0] = Some(ItemInstance::new(2001, base("sword"), Rarity::Magic, 5));
    });
    w.set_market_open(a, 0);
    let mut m = Meter::new("crafting, market, mail and trade");
    m.run(&mut w, 40);

    // Crafting.
    m.craft(
        &mut w,
        a,
        CraftOp::Upgrade {
            npc: smith,
            bag: 0,
            use_ward: false,
        },
    );
    m.craft(
        &mut w,
        a,
        CraftOp::AddSocket {
            npc: jeweller,
            bag: 0,
        },
    );
    m.craft(
        &mut w,
        a,
        CraftOp::SocketGem {
            npc: jeweller,
            bag: 0,
            socket: 0,
            gem: grain,
        },
    );
    m.craft(
        &mut w,
        a,
        CraftOp::CombineGem {
            npc: jeweller,
            gem: grain,
        },
    );
    let recipe = RecipeId(db().recipes.find("apprentice_sword").expect("recipe") as u16);
    m.craft(
        &mut w,
        a,
        CraftOp::Craft {
            npc: smith,
            recipe,
            aspect: None,
        },
    );
    let mut ledger = [Default::default(); 8];
    let mut entries = 0;
    m.call("the craft ledger drain", || {
        entries = w.drain_craft_ledger(a, &mut ledger);
    });
    assert!(entries > 0, "crafting wrote its ledger");

    // The market: list, buy and cancel, and the drain the save reads.
    let list = MarketOp::List {
        npc: clerk,
        bag: 1,
        price: 1_000,
    };
    m.ok(&mut w, a, ZoneCommandKind::Market(list), list.code());
    let buy = MarketOp::Buy {
        npc: clerk,
        listing: [1; 16],
        price: 50,
    };
    m.ok(&mut w, a, ZoneCommandKind::Market(buy), buy.code());
    let mut market = [MarketEntry::default(); 8];
    let mut drained = 0;
    m.call("the market drain", || {
        drained = w.drain_market(a, &mut market);
    });
    assert_eq!(drained, 2, "a listing and a buy order");
    let cancel = MarketOp::Cancel {
        npc: clerk,
        listing: market[0].listing,
    };
    m.ok(&mut w, a, ZoneCommandKind::Market(cancel), cancel.code());

    // Mail, with a season reward that grants its title (mmo.md §14.5).
    let title = db().titles.find("walker").expect("title");
    let reward = MailDelivery {
        id: [7; 16],
        kind: mail::mail_kind::SEASON,
        gold: 40,
        title: title as u16,
        ..MailDelivery::EMPTY
    };
    let mut delivered = false;
    m.call("a mail delivery", || delivered = w.deliver_mail(a, &reward));
    assert!(delivered);
    m.seen.record(&w);
    m.run(&mut w, 2);
    let take = MailOp::Take {
        npc: clerk,
        mail: [7; 16],
    };
    m.ok(&mut w, a, ZoneCommandKind::Mail(take), OP_MAIL_TAKE);
    assert!(w.quests(a).expect("log").titles.has(title));
    let mut claims = [MailClaim::default(); 8];
    let mut claimed = 0;
    m.call("the claim drain", || {
        claimed = w.drain_mail_claims(a, &mut claims);
    });
    assert_eq!(claimed, 1);

    // A trade, to the commit.
    use TradeOp as T;
    m.send(&mut w, a, ZoneCommandKind::Trade(T::Open { with: b }));
    m.send(&mut w, b, ZoneCommandKind::Trade(T::Open { with: a }));
    m.send(&mut w, b, ZoneCommandKind::Trade(T::Offer { bag: 0 }));
    m.send(&mut w, a, ZoneCommandKind::Trade(T::Gold { amount: 100 }));
    m.run(&mut w, 2);
    for op in [T::Lock, T::Confirm] {
        m.send(&mut w, a, ZoneCommandKind::Trade(op));
        m.send(&mut w, b, ZoneCommandKind::Trade(op));
    }
    let mut commits = 0;
    m.call("the trade commit read", || {
        commits = w.trade_commits().len()
    });
    assert_eq!(commits, 1, "the trade committed");
    assert!(
        w.avatars.sheet[usize::from(a)]
            .inventory
            .bag
            .iter()
            .flatten()
            .any(|i| i.uid == 2001)
    );
    m.run(&mut w, 40);
    m.saw(&[ZoneEventKind::OpResult, ZoneEventKind::Trade]);
    assert!(
        m.seen.ok[usize::from(OP_MAIL_ARRIVED)],
        "the arrival notice"
    );
}

#[test]
fn discovery_day_and_night_and_the_town_statue_do_not_allocate() {
    let mut w = town();
    let scout = join(&mut w, &sheet("warden", 20), (0.0, 4.0));
    let town_spot = walkable_near(w.terrain(), 10.0, -6.0);
    let mut s = sheet("warden", 99);
    s.inventory.materials[material("study_scrap").index()] = 10;
    s.inventory.materials[material("rift_key").index()] = 3;
    let hero = join(&mut w, &s, town_spot);
    let climber = join(&mut w, &s, (town_spot.0 + 0.5, town_spot.1));
    let summoner = join(&mut w, &s, (town_spot.0 - 0.5, town_spot.1));
    for p in [hero, climber, summoner] {
        let mut log = *w.quests(p).expect("log");
        for flag in ["chapter_3", "chapter_5"] {
            log.flags.set(db().flags.find(flag).expect(flag));
        }
        log.keystone = 2;
        log.keys.slots[0].theme = 0;
        log.keys.slots[0].affixes = 1;
        log.keys.slots[0].count = 1;
        w.set_quests(p, &log);
    }
    // Where the scout walks: every site and every find of the zone.
    let places: Vec<(f32, f32)> = w
        .terrain()
        .sites()
        .iter()
        .map(|s| (s.x, s.z))
        .chain(w.terrain().finds().iter().map(|f| (f.x, f.z)))
        .map(|(x, z)| walkable_near(w.terrain(), x + 1.0, z))
        .collect();
    let mut m = Meter::new("discovery, night and the statue");
    m.run(&mut w, 40);

    for (i, &(x, z)) in places.iter().enumerate() {
        heal(&mut w, scout);
        m.call("a relocation", || {
            w.gm_teleport(scout, x, z);
        });
        // The clock turns the day over and back while the scout walks.
        let clock = if i % 2 == 0 { MIDNIGHT_MS } else { NOON_MS };
        m.call("the clock", || w.set_clock(clock));
        m.run(&mut w, 15);
        heal(&mut w, scout);
        let drop = w.drops().first().map_or(0, |d| d.id);
        m.send(&mut w, scout, ZoneCommandKind::PickUp { drop });
    }
    m.send(&mut w, scout, ZoneCommandKind::Travel { zx: 1, zz: 0 });
    m.run(&mut w, 20);

    // The statue, the obelisk, a lair summons and a keyed door (§14.1–§14.4).
    let boss = db().bosses.find("study_of_a_flood").expect("boss") as u16;
    let mut left = 0_u32;
    for (who, op) in [
        (hero, EndgameOp::UseKey(0)),
        (climber, EndgameOp::Tier(2)),
        (hero, EndgameOp::OpenRift(OPEN_KEYSTONE)),
        (summoner, EndgameOp::Summon(boss)),
    ] {
        m.send(&mut w, who, ZoneCommandKind::Endgame(op));
        left += w.transfers().len() as u32;
        for _ in 0..40 {
            m.tick(&mut w, &[]);
            left += w.transfers().len() as u32;
        }
    }
    m.saw(&[
        ZoneEventKind::Found,
        ZoneEventKind::Attuned,
        ZoneEventKind::Nightfall,
        ZoneEventKind::Daybreak,
        ZoneEventKind::TransferOut,
    ]);
    assert_eq!(
        left, 3,
        "the statue, the obelisk and the summons each send one on"
    );
}

// ---------------------------------------------------------------------------------------------
// The open world: spawner, AI, specials, skills, statuses, loot, death, stakes and levels

#[test]
fn open_world_fights_do_not_allocate() {
    let mut w = zone_world(ZoneConfig::overworld(5), &HEARTHMERE, "hearthmere");
    w.set_clock(MIDNIGHT_MS);
    w.set_night(1.0);
    let home = open_ground(w.terrain(), 90.0, 90.0);
    let classes = ["warden", "emberwright", "strider", "cyborg"];
    let mut party = [0_u16; 8];
    for (i, p) in party.iter_mut().enumerate() {
        *p = join(
            &mut w,
            &caster(classes[i % 4], 60),
            (home.0 + i as f32, home.1),
        );
        give_gold(&mut w, *p, 5_000);
        w.set_party(*p, 1 + (i as u16 / 4));
    }
    // A beginner beside them levels up, and a master gains a mastery level.
    let pupil = join(&mut w, &sheet("warden", 1), (home.0, home.1 + 1.0));
    let mut s = caster("warden", 99);
    s.mastery_level = 3;
    let master = join(&mut w, &s, (home.0 + 1.0, home.1 + 1.0));
    w.set_progression(
        master,
        &ProgressState {
            mastery_xp: progression::xp_needed(db(), 99, 3) - 1,
            ..ProgressState::default()
        },
    );
    // The one who dies, apart from the others, with gold to lose.
    let away = open_ground(w.terrain(), -90.0, -90.0);
    let victim = join(&mut w, &sheet("warden", 20), away);
    give_gold(&mut w, victim, 1_000);

    let foes = ["bristlehog", "puffcap", "inkblot", "cragling"];
    for i in 0..16 {
        let rank = [MonsterRank::Normal, MonsterRank::Elite][i % 2];
        w.spawn_monster(
            monster(foes[i % 4]),
            rank,
            20,
            home.0 + 6.0 + (i % 4) as f32,
            home.1 - 4.0 + (i / 4) as f32 * 2.0,
        );
    }
    w.spawn_monster(
        monster("inkblot"),
        MonsterRank::Boss,
        20,
        home.0 - 7.0,
        home.1,
    );

    let mut m = Meter::new("open world");
    let mut cmds = [ZoneCommand {
        avatar: 0,
        kind: ZoneCommandKind::Stop,
    }; 10];
    let everyone: [u16; 10] = core::array::from_fn(|i| match i {
        0..8 => party[i],
        8 => pupil,
        _ => master,
    });
    for tick in 0..20 * 90_u32 {
        for (k, c) in cmds.iter_mut().enumerate() {
            let a = everyone[k];
            heal(&mut w, a);
            let max = w.avatars.life[usize::from(a)].max_hp;
            w.set_vitals(a, w.avatars.life[usize::from(a)].hp.min(max), 1.0e9);
            let target = nearest(&w, a, 60.0);
            let point = target.map(|t| (w.monsters.pos[t].x, w.monsters.pos[t].z));
            let at = target.and_then(|t| w.monster_ref(t as u16));
            let beat = tick as usize + k * 7;
            c.avatar = a;
            c.kind = match beat % 40 {
                0..=7 => ZoneCommandKind::Input(InputFrame {
                    move_x: if k % 2 == 0 { 1.0 } else { -1.0 },
                    move_z: 0.4,
                    flags: 0,
                }),
                8 => ZoneCommandKind::Evade {
                    dir_x: 1.0,
                    dir_z: 0.0,
                },
                9 => ZoneCommandKind::PickUp {
                    drop: w.drops().first().map_or(0, |d| d.id),
                },
                n if n % 3 == 0 => ZoneCommandKind::Cast(CastRequest {
                    slot: (beat / 40 + n / 3) as u8 % BAR_SIZE as u8,
                    target: at,
                    point,
                }),
                _ => ZoneCommandKind::Target {
                    target: at,
                    pursue: true,
                },
            };
        }
        // Kills keep coming whatever the gear is worth.
        if tick % 15 == 0
            && let Some(t) = nearest(&w, party[(tick / 15) as usize % 8], 60.0)
        {
            weaken(&mut w, t);
        }
        if tick % 100 == 0 {
            m.call("a chest", || {
                loot::chest(&mut w, party[0], home.0, home.1, 3, DropRank::Chest);
            });
        }
        if tick % 200 == 50 {
            let p = w.avatars.mv[usize::from(party[1])];
            m.call("a lasting patch", || {
                hazards::ground(&mut w, p.x, p.z, 3.0, 8.0, 0.5, 0.5, Element::Fire, 1);
            });
        }
        if tick == 200 {
            let p = w.avatars.mv[usize::from(victim)];
            m.call("a lethal patch", || {
                hazards::ground(
                    &mut w,
                    p.x,
                    p.z,
                    3.0,
                    0.3,
                    1_000_000.0,
                    0.1,
                    Element::Physical,
                    1,
                );
            });
        }
        m.tick(&mut w, &cmds);
    }
    // A tonic of each kind, by someone who needs both.
    let drinker = party[0];
    w.set_potions(drinker, 3, 3);
    heal(&mut w, drinker);
    w.avatars.life[usize::from(drinker)].hp *= 0.5;
    w.set_vitals(drinker, w.avatars.life[usize::from(drinker)].hp, 0.0);
    m.send(&mut w, drinker, ZoneCommandKind::Tonic(Tonic::Healing));
    m.run(&mut w, 20 * 12);
    w.set_vitals(drinker, w.avatars.life[usize::from(drinker)].max_hp, 0.0);
    m.send(&mut w, drinker, ZoneCommandKind::Tonic(Tonic::Resource));
    m.run(&mut w, 40);
    use ZoneEventKind as K;
    m.saw(&[
        K::MonsterSpawned,
        K::Alert,
        K::Telegraph,
        K::Special,
        K::Miss,
        K::Damage,
        K::MonsterDied,
        K::Kill,
        K::Xp,
        K::LevelUp,
        K::MasteryUp,
        K::SkillCast,
        K::Evade,
        K::Tonic,
        K::LootDropped,
        K::Pickup,
        K::AvatarDied,
        K::Fallen,
        K::AvatarRespawned,
        K::Recovered,
    ]);
    assert!(m.seen.monster_hits > 0, "monsters hit back");
    assert!(m.seen.dot_hits > 0, "damage over time ticked");
}

// ---------------------------------------------------------------------------------------------
// PvP: guards and the jail, a free kill, the vendetta it opens, a duel

fn pvp_restore(a: u16, mode: PkMode) -> PvpRestore {
    PvpRestore {
        mode: mode as u8,
        key: u64::from(a) + 100,
        guild: 0,
        guild_house: NONE,
        ..PvpRestore::default()
    }
}

/// A point 3 units from a guard, inside a safe ring.
fn by_a_guard(w: &ZoneWorld) -> (f32, f32) {
    let guards = w.npcs().list.iter().filter(|n| {
        n.role == SiteNpcRole::Warden as u8
            || n.npc.is_some_and(|d| {
                db().npcs
                    .get(d.index())
                    .is_some_and(|row| row.role == NpcRole::Guard)
            })
    });
    for g in guards {
        for (dx, dz) in [(3.0, 0.0), (-3.0, 0.0), (0.0, 3.0), (0.0, -3.0)] {
            let (x, z) = (g.x + dx, g.z + dz);
            let safe = w
                .terrain()
                .sites()
                .iter()
                .any(|s| s.safe > 0.0 && len2(s.x - x, s.z - z) < s.safe * s.safe);
            if safe && w.terrain().is_walkable(x, z) {
                return (x, z);
            }
        }
    }
    panic!("no guard in a safe ring");
}

#[test]
fn guards_and_the_jail_do_not_allocate() {
    let mut w = town();
    let at = by_a_guard(&w);
    let wanted = join(&mut w, &sheet("warden", 30), at);
    w.set_pvp(wanted, &pvp_restore(wanted, PkMode::FreeKill));
    let mut log = QuestLog::new();
    log.pk_points = 6;
    w.set_quests(wanted, &log);
    let mut m = Meter::new("guards");
    let mut jailed = false;
    for _ in 0..20 * 30 {
        m.tick(&mut w, &[]);
        jailed |= w
            .transfers()
            .iter()
            .any(|t| t.avatar == wanted && t.target == ZoneTarget::Jail);
        if jailed {
            break;
        }
    }
    assert!(jailed, "the guards sent the wanted avatar to the jail");
    assert!(m.seen.guard_hits > 0);

    let cfg = ZoneConfig {
        jail: true,
        ..ZoneConfig::dungeon(7)
    };
    let terrain = ZoneTerrain::generate_dungeon(0x4A41_494C, DungeonTheme::from_u8(0));
    let start = entry_point(&terrain, ZoneEntry::Start, u16::MAX);
    let mut jail = ZoneWorld::new(cfg, db(), terrain).expect("jail");
    jail.set_clock(NOON_MS);
    let inmate = join(&mut jail, &sheet("warden", 30), start);
    let mut log = QuestLog::new();
    log.pk_points = 6;
    jail.set_quests(inmate, &log);
    let mut j = Meter::new("jail");
    j.run(&mut jail, 20 * 20);
    let now = NOON_MS + 3_600_000 * 24;
    j.call("the clock", || jail.set_clock(now));
    j.run(&mut jail, 20 * 20);
}

#[test]
fn player_fights_do_not_allocate() {
    let cx = ZONE_SIZE as f32;
    let mut w = ZoneWorld::new(quiet(7), db(), EAST.clone()).expect("zone");
    w.set_clock(NOON_MS);
    let (x, z) = open_ground(w.terrain(), cx, 0.0);
    let ids: [u16; 4] = core::array::from_fn(|i| {
        let a = join(&mut w, &sheet("warden", 40), (x + i as f32 * 2.0, z));
        w.set_pvp(a, &pvp_restore(a, PkMode::Peace));
        give_gold(&mut w, a, VENDETTA_GOLD * 2);
        a
    });
    let [killer, victim, first, second] = ids;
    let mut m = Meter::new("player fights");
    m.run(&mut w, 40);

    // A free kill, then the victim's vendetta and its settling.
    m.send(
        &mut w,
        killer,
        ZoneCommandKind::Pvp(PvpOp::Mode(PkMode::FreeKill)),
    );
    m.run(&mut w, 20 * 12);
    w.avatars.life[usize::from(victim)].hp = 2.0;
    m.call("a lethal hit", || land_hit(&mut w, killer, victim, 1.0e7));
    m.seen.record(&w);
    m.run(&mut w, 20 * 15);
    heal(&mut w, victim);
    m.send(
        &mut w,
        victim,
        ZoneCommandKind::Pvp(PvpOp::Vendetta { target: killer }),
    );
    m.run(&mut w, 20 * 12);
    stand(&mut w, victim, (x + 2.0, z));
    stand(&mut w, killer, (x, z));
    w.avatars.life[usize::from(killer)].hp = 2.0;
    m.call("the vendetta's hit", || {
        land_hit(&mut w, victim, killer, 1.0e7);
    });
    m.seen.record(&w);
    m.run(&mut w, 40);

    // A duel to its end.
    m.send(
        &mut w,
        first,
        ZoneCommandKind::Pvp(PvpOp::Duel { target: second }),
    );
    m.send(
        &mut w,
        second,
        ZoneCommandKind::Pvp(PvpOp::DuelAnswer {
            from: first,
            accept: true,
        }),
    );
    m.run(&mut w, (pvp::DUEL_COUNTDOWN_S * 20.0) as u32 + 5);
    w.avatars.life[usize::from(second)].hp = 2.0;
    m.call("the duel's hit", || land_hit(&mut w, first, second, 1.0e7));
    m.seen.record(&w);
    m.run(&mut w, 40);
    use ZoneEventKind as K;
    m.saw(&[K::PkMode, K::PkKill, K::Vendetta, K::Duel]);
    assert!(m.seen.duel_won, "the duel ended with a winner");
}

#[test]
fn an_arena_match_does_not_allocate() {
    let t = ZoneTerrain::generate_dungeon(0x4152_454E, DungeonTheme::from_u8(0));
    let mut w = ZoneWorld::new(ZoneConfig::arena(7, 2), db(), t).expect("arena");
    let a = join(&mut w, &caster("warden", 25), (0.0, 0.0));
    w.set_arena_team(a, 0);
    let b = join(&mut w, &caster("strider", 60), (0.0, 0.0));
    w.set_arena_team(b, 1);
    let mut m = Meter::new("arena");
    for _ in 0..20 * 60 {
        m.tick(&mut w, &[]);
        let mut phase = None;
        m.call("the arena phase", || phase = w.arena_phase());
        if phase == Some(ArenaPhase::Fight) {
            break;
        }
    }
    assert_eq!(w.arena_phase(), Some(ArenaPhase::Fight));
    let near = (
        w.avatars.mv[usize::from(a)].x + 1.5,
        w.avatars.mv[usize::from(a)].z,
    );
    stand(&mut w, b, near);
    m.send(
        &mut w,
        a,
        ZoneCommandKind::Cast(CastRequest {
            slot: 0,
            target: None,
            point: Some(near),
        }),
    );
    m.run(&mut w, 20);
    m.call("the last hit", || land_hit(&mut w, a, b, 1.0e7));
    m.run(&mut w, 20 * 5);
    let mut result = None;
    m.call("the arena result", || result = w.arena_result());
    assert_eq!(result.map(|r| (r.winner, r.rated)), Some((Some(0), true)));
}

// ---------------------------------------------------------------------------------------------
// A house war (§15.7), with the cup points that feed the season

#[test]
fn a_house_war_does_not_allocate() {
    let mut w = zone_world(quiet(7), &FENS, "withy_fens");
    w.set_clock(WAR_MS + 2_000);
    let origin = FENS.origin();
    let home = walkable_near(&FENS, origin.0 as f32 + 600.0, origin.1 as f32 + 300.0);
    let ids: [u16; 4] = core::array::from_fn(|i| {
        let a = join(&mut w, &sheet("warden", 25), (home.0 + i as f32, home.1));
        let mut log = QuestLog::new();
        log.house = (i % 2) as u16;
        w.set_quests(a, &log);
        a
    });
    let mut m = Meter::new("house war");
    m.run(&mut w, 45);
    assert!(w.war_report().is_some(), "the war started");
    let points = w.war_points().len();
    for i in 0..points {
        let (px, pz) = (w.war_points()[i].x, w.war_points()[i].z);
        let who = ids[i % 2];
        stand(&mut w, who, (px, pz));
        heal(&mut w, who);
        m.send(
            &mut w,
            who,
            ZoneCommandKind::Quest(QuestOp::Use {
                object: ObjectKind::Banner,
                element: 0xFF,
            }),
        );
        for _ in 0..5 * 20 + 2 {
            heal(&mut w, who);
            m.tick(&mut w, &[]);
        }
        assert_eq!(w.war_points()[i].owner, (i % 2) as u8, "point {i}");
    }
    // The holds pay while the houses fight at the first point.
    let at = (w.war_points()[0].x, w.war_points()[0].z);
    stand(&mut w, ids[0], at);
    stand(&mut w, ids[1], (at.0 + 1.0, at.1));
    m.run(&mut w, 20 * 70);
    heal(&mut w, ids[0]);
    w.avatars.life[usize::from(ids[1])].hp = 2.0;
    m.call("a war kill", || land_hit(&mut w, ids[0], ids[1], 1.0e7));
    m.seen.record(&w);
    m.run(&mut w, 40);
    m.call("the clock", || w.set_clock(WAR_MS + 3_600_000 + 1_000));
    m.run(&mut w, 40);
    let mut report = None;
    m.call("the war report", || report = w.war_report());
    let report = report.expect("a final report");
    assert!(
        report.over && report.score.iter().sum::<u32>() > 0,
        "{report:?}"
    );
    let mut cup = 0;
    m.call("the cup points", || cup = w.take_cup_points(ids[0]));
    assert!(cup > 0, "the fighter earned cup points");
    m.call("the new holder", || w.set_territory_owner(Some(0)));
    m.run(&mut w, 60);
    m.saw(&[ZoneEventKind::PkKill, ZoneEventKind::Quest]);
}

// ---------------------------------------------------------------------------------------------
// World bosses and lairs (§5.2)

#[test]
fn world_bosses_do_not_allocate() {
    let mut w = zone_world(quiet(3), &HEARTHMERE, "hearthmere");
    w.set_clock(NOON_MS);
    let home = open_ground(w.terrain(), 90.0, 90.0);
    let crowd: [u16; 12] = core::array::from_fn(|i| {
        join(
            &mut w,
            &caster("emberwright", 12),
            (home.0 + (i % 4) as f32, home.1 + (i / 4) as f32),
        )
    });
    let boss = w
        .spawn_monster(
            monster("inkwell"),
            MonsterRank::Boss,
            10,
            home.0 + 8.0,
            home.1,
        )
        .expect("the world boss");
    endgame::bosses::track(&mut w, boss);
    assert!(endgame::bosses::is_world_boss(&w, usize::from(boss.slot)));
    let slot = usize::from(boss.slot);
    let alone = w.monsters.life[slot].max_hp;
    let mut m = Meter::new("world boss");
    let mut cmds = [ZoneCommand {
        avatar: 0,
        kind: ZoneCommandKind::Stop,
    }; 12];
    for tick in 0..20 * 40_u32 {
        for (c, &a) in cmds.iter_mut().zip(&crowd) {
            heal(&mut w, a);
            *c = attack(&w, a, slot);
        }
        // Its wards stay down, so that the crowd's hits count towards their shares.
        w.monsters.life[slot].barrier = 0.0;
        if tick == 20 * 30 {
            let l = &mut w.monsters.life[slot];
            assert!(l.max_hp > alone, "HP scales with the crowd");
            // A share is 1% of the max HP at death: a small boss now, so that all have one.
            l.max_hp = 40.0;
            l.hp = 1.0;
        }
        if tick % 40 == 0 {
            m.tick(&mut w, &cmds);
        } else {
            m.tick(&mut w, &[]);
        }
        if tick > 20 * 30 && w.monster_ref(boss.slot).is_none() {
            break;
        }
    }
    assert!(w.monster_ref(boss.slot).is_none(), "the boss fell");
    m.run(&mut w, 40);
    use ZoneEventKind as K;
    m.saw(&[K::Telegraph, K::MonsterDied, K::LootDropped, K::Xp]);
}

#[test]
fn a_lair_fight_does_not_allocate() {
    let row = db().bosses.find("study_of_a_flood").expect("boss");
    let theme = 1;
    let cfg = ZoneConfig {
        lair: row as u16,
        world_tier: 3,
        ..ZoneConfig::dungeon(9)
    };
    let terrain = ZoneTerrain::generate_dungeon(9, DungeonTheme::from_u8(theme));
    let start = entry_point(&terrain, ZoneEntry::Start, u16::MAX);
    let mut w = ZoneWorld::new(cfg, db(), terrain).expect("lair");
    let a = join(&mut w, &caster("warden", 99), start);
    let mut m = Meter::new("lair");
    for _ in 0..20 * 5 {
        heal(&mut w, a);
        m.tick(&mut w, &[]);
    }
    let boss = (0..w.monsters.used.len())
        .find(|&i| w.monsters.used[i] && w.monsters.info[i].def == monster("study_flood"))
        .expect("the lair boss is in");
    let p = w.monsters.pos[boss];
    let beside = walkable_near(w.terrain(), p.x + 2.0, p.z);
    m.call("a relocation", || {
        w.gm_teleport(a, beside.0, beside.1);
    });
    for tick in 0..20 * 60_u32 {
        heal(&mut w, a);
        if tick == 20 * 30 {
            weaken(&mut w, boss);
        }
        let cmd = attack(&w, a, boss);
        m.tick(&mut w, &[cmd]);
        if tick > 20 * 30 && (!w.monsters.used[boss] || w.monsters.life[boss].dead) {
            break;
        }
    }
    let mut left = false;
    for _ in 0..20 * 70 {
        heal(&mut w, a);
        m.tick(&mut w, &[]);
        left |= w.transfers().iter().any(|t| t.avatar == a);
        if left {
            break;
        }
    }
    assert!(left, "the lair closed and sent the party out");
    m.saw(&[ZoneEventKind::MonsterDied, ZoneEventKind::TransferOut]);
}

// ---------------------------------------------------------------------------------------------
// A keyed tier IV dungeon (§14.4) and a rift (§14.3)

#[test]
fn a_keyed_dungeon_with_every_affix_and_kills_does_not_allocate() {
    let cfg = ZoneConfig {
        world_tier: 4,
        key_affixes: (1_u16 << db().key_affixes.len()) - 1,
        ..ZoneConfig::dungeon(9)
    };
    let terrain = ZoneTerrain::generate_dungeon(9, DungeonTheme::from_u8(0));
    let start = entry_point(&terrain, ZoneEntry::Start, u16::MAX);
    let mut w = ZoneWorld::new(cfg, db(), terrain).expect("dungeon");
    let party: [u16; 4] = core::array::from_fn(|i| {
        let key = ["warden", "emberwright", "strider", "cyborg"][i];
        join(
            &mut w,
            &caster(key, 99),
            (start.0 + i as f32 * 0.5, start.1),
        )
    });
    let keys = ["bristlehog", "puffcap", "inkblot"];
    for i in 0..9 {
        let rank = [MonsterRank::Elite, MonsterRank::Normal, MonsterRank::Boss][i % 3];
        w.spawn_monster(
            monster(keys[i % 3]),
            rank,
            99,
            start.0 + 3.0 + (i % 3) as f32,
            start.1 + (i / 3) as f32,
        );
    }
    let mut m = Meter::new("keyed tier IV dungeon");
    let mut cmds = [ZoneCommand {
        avatar: 0,
        kind: ZoneCommandKind::Stop,
    }; 4];
    let mut patches = 0;
    for tick in 0..20 * 90_u32 {
        for (k, (c, &a)) in cmds.iter_mut().zip(&party).enumerate() {
            heal(&mut w, a);
            let target = nearest(&w, a, 80.0);
            *c = match target {
                Some(t) if (tick as usize + k).is_multiple_of(10) => ZoneCommand {
                    avatar: a,
                    kind: ZoneCommandKind::Cast(CastRequest {
                        slot: ((tick / 10) as usize % BAR_SIZE) as u8,
                        target: w.monster_ref(t as u16),
                        point: Some((w.monsters.pos[t].x, w.monsters.pos[t].z)),
                    }),
                },
                Some(t) => attack(&w, a, t),
                None => ZoneCommand {
                    avatar: a,
                    kind: ZoneCommandKind::Stop,
                },
            };
        }
        // One kill every four seconds leaves the affixes' patches behind.
        if tick % 80 == 79
            && let Some(t) = nearest(&w, party[0], 80.0)
        {
            weaken(&mut w, t);
        }
        m.tick(&mut w, &cmds);
        patches = patches.max(w.hazards.list.len());
    }
    assert!(patches > 0, "the affixes left patches or bursts");
    // A full hazard pool refuses the next patch without growing.
    let p = w.avatars.mv[usize::from(party[0])];
    m.call("a flood of patches", || {
        for _ in 0..=MAX_HAZARDS {
            hazards::ground(&mut w, p.x, p.z, 1.0, 5.0, 0.1, 0.5, Element::Fire, 1);
        }
    });
    m.seen.record(&w);
    heal(&mut w, party[0]);
    m.run(&mut w, 40);
    use ZoneEventKind as K;
    m.saw(&[K::Telegraph, K::Damage, K::MonsterDied, K::HazardDropped]);
}

#[test]
fn a_rift_fought_to_its_end_does_not_allocate() {
    let cfg = ZoneConfig {
        rift: Some(3),
        world_tier: db().rifts.tier,
        ..ZoneConfig::dungeon(9)
    };
    let terrain = ZoneTerrain::generate_dungeon(9, DungeonTheme::from_u8(0));
    let start = entry_point(&terrain, ZoneEntry::Start, u16::MAX);
    let mut w = ZoneWorld::new(cfg, db(), terrain).expect("rift");
    let a = join(&mut w, &sheet("warden", 99), start);
    let mut log = QuestLog::new();
    log.keystone = 2;
    w.set_quests(a, &log);
    let mut m = Meter::new("rift");
    let mut guardian_seen = false;
    for _ in 0..40_000 {
        let phase = rift::status(&w).expect("a rift").phase;
        if phase == RiftPhase::Cleared {
            break;
        }
        guardian_seen |= phase == RiftPhase::Guardian;
        heal(&mut w, a);
        // The guardian has the most HP of the halls, so it is picked when it is in.
        let target = (0..w.monsters.used.len())
            .filter(|&i| w.monsters.used[i] && !w.monsters.life[i].dead)
            .max_by(|&x, &y| {
                w.monsters.life[x]
                    .max_hp
                    .total_cmp(&w.monsters.life[y].max_hp)
            });
        let Some(t) = target else {
            m.tick(&mut w, &[]);
            continue;
        };
        weaken(&mut w, t);
        let p = w.monsters.pos[t];
        let v = w.avatars.mv[usize::from(a)];
        if len2(v.x - p.x, v.z - p.z) > 4.0 {
            let (x, z) = walkable_near(&w.terrain, p.x + 1.0, p.z);
            m.call("a relocation", || {
                w.gm_teleport(a, x, z);
            });
        }
        let cmd = attack(&w, a, t);
        m.tick(&mut w, &[cmd]);
    }
    assert_eq!(rift::status(&w).map(|s| s.phase), Some(RiftPhase::Cleared));
    assert!(guardian_seen, "the guardian came");
    let mut sent = false;
    for _ in 0..20 * 120 {
        heal(&mut w, a);
        m.tick(&mut w, &[]);
        sent |= w.transfers().iter().any(|t| t.avatar == a);
        if sent {
            break;
        }
    }
    assert!(sent, "the cleared rift closed");
    assert!(m.seen.quest[quest_code::RIFT as usize], "the rift result");
}

// ---------------------------------------------------------------------------------------------
// Quests: a dialogue in town and an event instance run to its delivery (§12.6)

#[test]
fn dialogue_in_town_does_not_allocate() {
    let mut w = town();
    let mottram = npc_def("clerk_mottram");
    let npc = w
        .npcs()
        .list
        .iter()
        .position(|n| n.npc == Some(mottram))
        .expect("Mottram stands in town") as u16;
    let at = (
        w.npcs().list[usize::from(npc)].x + 0.5,
        w.npcs().list[usize::from(npc)].z,
    );
    let a = join(&mut w, &sheet("warden", 15), at);
    let mut m = Meter::new("dialogue");
    m.run(&mut w, 10);
    m.send(&mut w, a, ZoneCommandKind::Quest(QuestOp::Talk { npc }));
    let node = w.dialogue(a).expect("an open dialogue").node;
    m.send(
        &mut w,
        a,
        ZoneCommandKind::Quest(QuestOp::Choose { node, choice: 1 }),
    );
    m.run(&mut w, 20);
    m.send(&mut w, a, ZoneCommandKind::Quest(QuestOp::CloseDialogue));
    let pass = material("gallery_pass_i").index();
    assert_eq!(w.avatars.sheet[usize::from(a)].inventory.materials[pass], 1);
}

#[test]
fn an_event_instance_run_does_not_allocate() {
    let id = rb_sim_content::ids::EventId(
        db().events.find("unfinished_gallery_i").expect("event") as u16
    );
    let start = MIDNIGHT_MS + 30 * 60_000;
    let terrain = ZoneTerrain::generate_dungeon(77, DungeonTheme::from_u8(0));
    let entrance = *terrain
        .dungeon_rooms()
        .iter()
        .find(|r| r.kind == DungeonRoomKind::Entrance)
        .expect("an entrance");
    let mut w = ZoneWorld::new(ZoneConfig::dungeon(77), db(), terrain).expect("instance");
    w.set_event_instance(id, (start / 60_000) as u32);
    let mut clock = start - 5_000;
    w.set_clock(clock);
    let a = join(&mut w, &sheet("warden", 15), (entrance.x + 5.0, entrance.z));
    edit(&mut w, a, |s| {
        s.inventory.materials[material("gallery_pass_i").index()] = 1;
    });
    let mut m = Meter::new("event instance");
    let mut step = |m: &mut Meter, w: &mut ZoneWorld, n: u32| {
        for _ in 0..n {
            clock += 50;
            m.call("the clock", || w.set_clock(clock));
            heal(w, a);
            m.tick(w, &[]);
        }
    };
    step(&mut m, &mut w, 20 * 8);
    assert_eq!(w.quest_runs().len(), 1, "the run is on");
    let kill = |w: &mut ZoneWorld, m: &mut Meter, key: &str, rank: MonsterRank| {
        let rank = MonsterRank::ALL
            .iter()
            .position(|r| *r == rank)
            .expect("rank") as u16;
        let e = QuestEvent {
            b: rank,
            c: NONE,
            ..QuestEvent::new(Ev::Killed, a, monster(key).0)
        };
        m.call("a kill report", || w.push_quest_event(e));
    };
    for _ in 0..8 {
        kill(&mut w, &mut m, "frame_hanger", MonsterRank::Normal);
        step(&mut m, &mut w, 2);
    }
    assert_eq!(w.quest_runs()[0].stage, 1);
    kill(&mut w, &mut m, "shroud_of_varnam", MonsterRank::Boss);
    step(&mut m, &mut w, 20 * 20);
    assert_eq!(w.quest_runs()[0].stage, 2);
    edit(&mut w, a, |s| {
        s.inventory.materials[material("gallery_brush").index()] += 1;
    });
    let exit = db().areas.find("gallery_exit").expect("area") as u16;
    let entered = QuestEvent::new(Ev::Entered, a, exit);
    m.call("an area report", || w.push_quest_event(entered));
    step(&mut m, &mut w, 20 * 5);
    assert!(m.seen.quest[quest_code::DONE as usize], "delivered");
    m.saw(&[ZoneEventKind::Quest, ZoneEventKind::MonsterSpawned]);
}

// ---------------------------------------------------------------------------------------------
// Every skill of every class, read from the content table: a new one is covered with no edit
// here (the other scenarios cast only the first bar of a class).

/// The skills of every class in table order, a bar at a time.
fn bar_loads() -> Vec<(&'static str, Vec<SkillId>)> {
    let mut loads = Vec::new();
    for (c, class) in db().classes.rows().iter().enumerate() {
        let skills: Vec<SkillId> = (0..db().skills.rows().len())
            .filter(|&i| db().skills.rows()[i].class.index() == c)
            .map(|i| SkillId(i as u16))
            .collect();
        loads.extend(
            skills
                .chunks(BAR_SIZE)
                .map(|load| (class.key.as_str(), load.to_vec())),
        );
    }
    loads
}

/// A cast of `skill` is refused while avatar `a` has nothing written.
fn only_reads(w: &ZoneWorld, a: u16, skill: SkillId) -> bool {
    let def = db().skills.get(skill.index()).expect("skill");
    w.avatars.build[usize::from(a)]
        .skill(skill)
        .is_some_and(|s| glyphs::only_reads(def, &s.params, &w.skills.keys))
}

/// Draws a Blot Mastiff for avatar `a` while it has no companion out: a ram or a shared line
/// needs one, and the load's own sketch may not be the first cast or may have fallen.
fn keep_a_hound(w: &mut ZoneWorld, a: u16) {
    if pets::live_count(w, usize::from(a)) == 0 {
        let hound = db().pets.find("blotmastiff").expect("hound");
        pets::summon(w, usize::from(a), PetId(hound as u16), 1);
    }
}

/// Writes a Word for `reader` while avatar `a` has none: its load may hold no skill that
/// leaves one down.
fn keep_a_page(w: &mut ZoneWorld, a: u16, reader: SkillId) {
    if glyphs::has_glyphs(w, usize::from(a)) {
        return;
    }
    let resolved = w.avatars.build[usize::from(a)]
        .skill(reader)
        .expect("the reader's numbers");
    let (params, element) = (resolved.params, resolved.element);
    let v = w.avatars.mv[usize::from(a)];
    let ctx = CastCtx {
        owner: a,
        skill: reader,
        element,
        params,
        aim: Aim {
            x: v.x,
            z: v.z,
            dir_x: 1.0,
            dir_z: 0.0,
            target: None,
        },
        more: 0.0,
        crit: 0.0,
        crit_more: 0.0,
        pierce: 0,
        partner: Partner::None,
        ink: 0.0,
        serial: 0,
    };
    glyphs::write(w, &ctx, v.x + 3.0, v.z, glyphs::Word::Night);
}

/// Whether `skill` flies to a rod and is not cast without one.
fn needs_a_nib(w: &ZoneWorld, me: u16, skill: SkillId) -> bool {
    let to_rod = db().params.find("toRod").map(|i| ParamId(i as u16));
    let build = &w.avatars.build[usize::from(me)];
    let params = build.skill(skill).map(|s| s.params);
    let own = db().skills.get(skill.index()).unwrap();
    let params = params.unwrap_or_else(|| CompiledParams::from_params(&own.params));
    to_rod.and_then(|k| params.get(k)).unwrap_or(0.0) > 0.0
}

/// A nib down some paces from avatar `me`, when it has none.
fn keep_a_nib(w: &mut ZoneWorld, me: u16) {
    if w.placed(me).count() > 0 {
        return;
    }
    let set = SkillId(db().skills.find("set_nib").unwrap() as u16);
    let v = w.avatars.mv[usize::from(me)];
    let at = (v.x + 5.0, v.z);
    let aim = Aim {
        x: at.0,
        z: at.1,
        dir_x: 1.0,
        dir_z: 0.0,
        target: None,
    };
    let c = skills::free_ctx(w, me, set, aim).unwrap();
    placed::lay(w, &c, at, at);
}

#[test]
fn every_skill_of_every_class_does_not_allocate() {
    const BEAT: u32 = 40;
    const ROUNDS: u32 = 4;
    let loads = bar_loads();
    assert_eq!(
        loads.iter().map(|(_, load)| load.len()).sum::<usize>(),
        db().skills.rows().len(),
        "every skill belongs to a class"
    );
    let (mut hurt_players, mut hurt_monsters) = (false, false);
    for (class_key, load) in &loads {
        let mut s = caster(class_key, 99);
        s.bar = [None; BAR_SIZE];
        for (slot, &skill) in s.bar.iter_mut().zip(load) {
            *slot = Some(skill);
        }
        let mut w = ZoneWorld::new(quiet(13), db(), EAST.clone()).expect("zone");
        w.set_clock(NOON_MS);
        let (x, z) = open_ground(w.terrain(), ZONE_SIZE as f32, 0.0);
        let me = join(&mut w, &s, (x, z));
        // A hurt party member for the heals and rallies, and a player to hit.
        let ally = join(&mut w, &sheet("warden", 99), (x - 1.5, z));
        let rival = join(&mut w, &sheet("warden", 99), (x + 3.0, z + 1.0));
        w.set_party(me, 1);
        w.set_party(ally, 1);
        for p in [me, rival] {
            w.set_pvp(p, &pvp_restore(p, PkMode::FreeKill));
            give_gold(&mut w, p, VENDETTA_GOLD * 2);
        }
        let mut m = Meter::new("every skill");
        m.run(&mut w, 20 * 12);
        let mut cast = [false; BAR_SIZE];
        let reader = load.iter().copied().find(|&s| only_reads(&w, me, s));
        let flier = load.iter().copied().any(|s| needs_a_nib(&w, me, s));
        for tick in 0..BEAT * ROUNDS * load.len() as u32 + 200 {
            let near = (0..w.monsters.used.len())
                .filter(|&i| w.monsters.used[i] && !w.monsters.life[i].dead)
                .count();
            if near < 3 {
                for k in 0..4 {
                    let (mx, mz) = (x + 4.0 + (k % 2) as f32, z - 1.5 + k as f32);
                    w.spawn_monster(monster("bristlehog"), MonsterRank::Elite, 99, mx, mz);
                }
            }
            heal(&mut w, me);
            heal(&mut w, rival);
            w.set_vitals(me, w.avatars.life[usize::from(me)].hp, 1.0e9);
            let half = w.avatars.life[usize::from(ally)].max_hp * 0.5;
            w.set_vitals(ally, half, 0.0);
            // Rounds aim at a monster and at the other player in turn.
            let at_player = (tick / (BEAT * load.len() as u32)) % 2 == 1;
            let foe = nearest(&w, me, 40.0);
            let point = if at_player {
                let v = w.avatars.mv[usize::from(rival)];
                Some((v.x, v.z))
            } else {
                foe.map(|t| (w.monsters.pos[t].x, w.monsters.pos[t].z))
            };
            let kind = if tick % BEAT == 0 {
                Some(ZoneCommandKind::Cast(CastRequest {
                    slot: ((tick / BEAT) % load.len() as u32) as u8,
                    target: foe
                        .filter(|_| !at_player)
                        .and_then(|t| w.monster_ref(t as u16)),
                    point,
                }))
            } else {
                // Like a client, speak only when the target changes: a `Target` or a `Stop`
                // drops a press that waits in the buffer behind a wind-up.
                let wanted = foe.and_then(|t| w.monster_ref(t as u16));
                let act = &w.avatars.act[usize::from(me)];
                match wanted {
                    Some(_) if wanted == act.target && act.pursue => None,
                    Some(_) => Some(ZoneCommandKind::Target {
                        target: wanted,
                        pursue: true,
                    }),
                    None => act.target.is_some().then_some(ZoneCommandKind::Stop),
                }
            };
            let command = kind.map(|kind| ZoneCommand { avatar: me, kind });
            if let Some(reader) = reader {
                keep_a_page(&mut w, me, reader);
            }
            if flier {
                keep_a_nib(&mut w, me);
            }
            if *class_key == "tamer" {
                keep_a_hound(&mut w, me);
            }
            let before = w.avatars.life[usize::from(rival)].hp;
            m.tick(&mut w, command.as_slice());
            hurt_players |= w.avatars.life[usize::from(rival)].hp < before;
            for e in w.events() {
                if e.kind == ZoneEventKind::SkillCast && e.actor == me {
                    for (done, skill) in cast.iter_mut().zip(load) {
                        *done |= e.value == u32::from(skill.0);
                    }
                }
            }
        }
        for (done, skill) in cast.iter().zip(load) {
            let key = &db().skills.rows()[skill.index()].key;
            assert!(done, "{class_key}: {key} was never cast");
        }
        hurt_monsters |= m.events(ZoneEventKind::Damage) > 0;
    }
    assert!(hurt_players, "no skill or blow reached the other player");
    assert!(hurt_monsters, "nothing was hurt");
}

// ---------------------------------------------------------------------------------------------
// Companions (the Tamer) against every monster, in player fights, and across leave and rejoin

/// The Tamer's bar: lash first, then its companions and their orders.
const TAMER_BAR: [&str; BAR_SIZE] = [
    "lash",
    "sketch_mastiff",
    "sketch_finch",
    "sic",
    "heel",
    "redraw",
];

/// A Tamer with every skill learned and a second companion slot.
fn tamer(level: u8) -> CharacterSheet {
    let mut s = caster("tamer", level);
    let tree = build_tree(db(), s.class_id);
    assert!(s.tree.set_by_key(db(), &tree, "full_page", 1));
    s.bar = TAMER_BAR.map(|k| {
        let i = db().skills.find(k).expect(k);
        Some(rb_sim_content::ids::SkillId(i as u16))
    });
    s
}

/// A Tamer's command for `beat`: sketches, orders, redraw and lashes in turn.
fn tamer_command(
    beat: usize,
    target: Option<crate::zone::MonsterRef>,
    point: Option<(f32, f32)>,
) -> ZoneCommandKind {
    let cast = |slot| {
        ZoneCommandKind::Cast(CastRequest {
            slot,
            target,
            point,
        })
    };
    match beat % 90 {
        0 => cast(1),
        10 => cast(2),
        30 => cast(3),
        50 => ZoneCommandKind::Pet(PetOrder::from_u8((beat / 90 % 3) as u8).expect("order")),
        60 => cast(5),
        75 => cast(4),
        n if n % 10 == 5 => cast(0),
        _ => ZoneCommandKind::Target {
            target,
            pursue: true,
        },
    }
}

/// Every monster of the content, five at a time at boss rank, against two Tamers and a
/// warden: each special (the bestiary's and the bosses') runs under the counter with
/// companions in its way, and so does every death.
#[test]
fn every_monster_against_companions_does_not_allocate() {
    let count = db().monsters.len();
    let mut unused: Vec<&str> = Vec::new();
    let (mut summoned, mut pet_hurt, mut pet_fell, mut died) = (0, 0, 0, 0);
    for first in (0..count).step_by(5) {
        let mut w = ZoneWorld::new(quiet(first as u64 + 1), db(), EAST.clone()).expect("zone");
        w.set_clock(NOON_MS);
        let home = open_ground(w.terrain(), ZONE_SIZE as f32, 0.0);
        let party: [u16; 3] = [
            join(&mut w, &tamer(60), home),
            join(&mut w, &tamer(30), (home.0 + 1.0, home.1)),
            join(&mut w, &caster("warden", 60), (home.0 - 1.0, home.1)),
        ];
        for (k, &a) in party.iter().enumerate() {
            w.set_party(a, 1);
            edit(&mut w, a, |s| s.mastery_level = k as u16);
        }
        let batch = first..(first + 5).min(count);
        for (k, def) in batch.clone().enumerate() {
            let (s, c) = rb_sim_math::sin_cos(k as f32 * 1.25);
            w.spawn_monster(
                MonsterId(def as u16),
                MonsterRank::Boss,
                30,
                home.0 + c * 6.0,
                home.1 + s * 6.0,
            );
        }
        let mut m = Meter::new("bestiary against companions");
        let mut specials = [false; 5];
        let mut near = [false; 5];
        let mut cmds = [ZoneCommand {
            avatar: 0,
            kind: ZoneCommandKind::Stop,
        }; 3];
        for tick in 0..20 * 45_u32 {
            // The party steps away now and then: charges, shots and burrows want room.
            if tick % 70 == 0 {
                let off = if tick % 140 == 0 { 0.0 } else { 7.0 };
                for (k, &a) in party.iter().enumerate() {
                    stand(&mut w, a, (home.0 + off + k as f32 - 1.0, home.1));
                }
            }
            for (k, (c, &a)) in cmds.iter_mut().zip(&party).enumerate() {
                heal(&mut w, a);
                w.set_vitals(a, w.avatars.life[usize::from(a)].hp, 1.0e9);
                let t = nearest(&w, a, 60.0);
                let at = t.and_then(|t| w.monster_ref(t as u16));
                let point = t.map(|t| (w.monsters.pos[t].x, w.monsters.pos[t].z));
                let beat = tick as usize + k * 31;
                c.avatar = a;
                c.kind = if k < 2 {
                    tamer_command(beat, at, point)
                } else if beat.is_multiple_of(25) {
                    ZoneCommandKind::Cast(CastRequest {
                        slot: (beat / 25) as u8 % BAR_SIZE as u8,
                        target: at,
                        point,
                    })
                } else {
                    ZoneCommandKind::Target {
                        target: at,
                        pursue: true,
                    }
                };
            }
            // Alive and healthy, then alive and badly hurt (thresholds), then dying.
            for i in 0..w.monsters.used.len() {
                if !w.monsters.used[i] || w.monsters.life[i].dead {
                    continue;
                }
                let life = &mut w.monsters.life[i];
                if tick < 20 * 20 {
                    life.hp = life.max_hp;
                } else if tick < 20 * 35 {
                    life.hp = life.max_hp * 0.3;
                }
            }
            if tick >= 20 * 35
                && tick % 40 == 0
                && let Some(t) = nearest(&w, party[0], 60.0)
            {
                weaken(&mut w, t);
            }
            m.tick(&mut w, &cmds);
            for e in w.events() {
                if e.kind == ZoneEventKind::Special {
                    let def = w.monsters.info[usize::from(e.actor)].def.index();
                    if batch.contains(&def) {
                        let seen = if w.monsters.ai[usize::from(e.actor)].near {
                            &mut near
                        } else {
                            &mut specials
                        };
                        seen[def - first] = true;
                    }
                }
            }
            m.call("the companions' save", || {
                std::hint::black_box((w.pet_save(party[0]), w.pet_save(party[1])));
            });
        }
        for def in batch {
            let row = db().monsters.get(def).expect("monster");
            // A `flee` monster's special is its whole behaviour, never a Special event.
            if !specials[def - first]
                && row.special.kind != rb_sim_content::items::SpecialKind::Flee
            {
                unused.push(&row.key);
            }
            if !near[def - first] && row.near_special.is_some() {
                unused.push(&row.key);
            }
        }
        summoned += m.events(ZoneEventKind::PetSummoned);
        pet_hurt += m.events(ZoneEventKind::PetHurt);
        pet_fell += m.events(ZoneEventKind::PetFell);
        died += m.events(ZoneEventKind::MonsterDied);
    }
    assert!(
        unused.is_empty(),
        "of {count} monsters, these never used a special of theirs: {unused:?}"
    );
    assert!(
        summoned > 0 && pet_hurt > 0 && pet_fell > 0 && died > 0,
        "{summoned} {pet_hurt} {pet_fell} {died}"
    );
}

/// Two Tamers and an Emberwright at free kill, companions in the way of the others' skills;
/// one owner falls, one leaves, and the leaver's companions come back with the next join.
#[test]
fn companions_in_player_fights_and_across_a_rejoin_do_not_allocate() {
    let mut w = ZoneWorld::new(quiet(11), db(), EAST.clone()).expect("zone");
    w.set_clock(NOON_MS);
    let (x, z) = open_ground(w.terrain(), ZONE_SIZE as f32, 0.0);
    let sheets = [tamer(60), tamer(60)];
    let mut ids = [0_u16; 2];
    for (i, id) in ids.iter_mut().enumerate() {
        *id = join(&mut w, &sheets[i], (x + i as f32 * 3.0, z));
        w.set_pvp(*id, &pvp_restore(*id, PkMode::FreeKill));
        give_gold(&mut w, *id, VENDETTA_GOLD * 2);
    }
    let [a, b] = ids;
    let burner = join(&mut w, &caster("emberwright", 60), (x + 1.5, z + 3.0));
    w.set_pvp(burner, &pvp_restore(burner, PkMode::FreeKill));
    let mut m = Meter::new("companions in player fights");
    m.run(&mut w, 20 * 12);
    let mut cmds = [ZoneCommand {
        avatar: 0,
        kind: ZoneCommandKind::Stop,
    }; 3];
    let mut pet_hit_by_player = false;
    for tick in 0..20 * 60_u32 {
        for (k, (c, &me)) in cmds.iter_mut().zip(&ids).enumerate() {
            heal(&mut w, me);
            w.set_vitals(me, w.avatars.life[usize::from(me)].hp, 1.0e9);
            let foe = usize::from(ids[1 - k]);
            // Skills at the other's first companion, else at the other player.
            let at = w
                .pets()
                .list
                .iter()
                .find(|p| p.live() && usize::from(p.owner) == foe)
                .map_or((w.avatars.mv[foe].x, w.avatars.mv[foe].z), |p| (p.x, p.z));
            c.avatar = me;
            c.kind = tamer_command(tick as usize + k * 31, None, Some(at));
        }
        heal(&mut w, burner);
        w.set_vitals(burner, w.avatars.life[usize::from(burner)].hp, 1.0e9);
        let pet = w.pets().list.iter().find(|p| p.live()).map(|p| (p.x, p.z));
        cmds[2] = ZoneCommand {
            avatar: burner,
            kind: ZoneCommandKind::Cast(CastRequest {
                slot: (tick / 25) as u8 % BAR_SIZE as u8,
                target: None,
                point: pet,
            }),
        };
        m.tick(&mut w, &cmds);
        pet_hit_by_player |= w
            .events()
            .iter()
            .any(|e| e.kind == ZoneEventKind::PetHurt && e.flags & event_flags::FROM_AVATAR != 0);
        // Land direct blows too, so each side's companions have someone to answer.
        if tick % 100 == 50 {
            m.call("a blow between players", || land_hit(&mut w, a, b, 20.0));
            m.seen.record(&w);
        }
    }
    assert!(pet_hit_by_player, "a player's skill hurt a companion");

    // An owner falls with its companions out.
    w.avatars.life[usize::from(b)].hp = 2.0;
    m.call("a lethal blow", || land_hit(&mut w, a, b, 1.0e7));
    m.seen.record(&w);
    m.run(&mut w, 20 * 15);
    heal(&mut w, b);

    // The other leaves and joins again with what its save kept.
    for t in 0..20 * 5_usize {
        m.send(&mut w, a, tamer_command(t, None, None));
    }
    let mut save = w.pet_save(a);
    m.call("the leaver's save", || save = w.pet_save(a));
    assert!(save.roster.iter().any(Option::is_some), "companions kept");
    m.call("a leave with companions out", || w.leave(a));
    m.run(&mut w, 40);
    let back = join(&mut w, &sheets[0], (x, z));
    m.call("restoring the companions", || w.set_pets(back, &save));
    m.run(&mut w, 20 * 10);
    assert!(
        w.pets().list.iter().any(|p| p.live() && p.owner == back),
        "the companions came back"
    );
    m.saw(&[
        ZoneEventKind::PetSummoned,
        ZoneEventKind::PetHurt,
        ZoneEventKind::AvatarDied,
    ]);
}

/// The story companion (mmo.md §13.10) in each role: it fights monsters, steps back for a
/// party and comes back, changes role and gear, falls with its avatar, and is saved and
/// restored.
#[test]
fn the_story_companion_does_not_allocate() {
    use crate::zone::systems::companion::UNLOCK_FLAG;
    use crate::zone::systems::vendors::InvOp;
    let mut w = ZoneWorld::new(quiet(23), db(), EAST.clone()).expect("zone");
    w.set_clock(NOON_MS);
    let home = open_ground(w.terrain(), ZONE_SIZE as f32, 0.0);
    let a = join(&mut w, &caster("warden", 40), home);
    let mut log = *w.quests(a).expect("a quest log");
    log.flags
        .set(db().flags.find(UNLOCK_FLAG).expect("the flag"));
    w.set_quests(a, &log);
    edit(&mut w, a, |s| {
        s.inventory.companion[0] = s.inventory.equipment.get(EquipSlot::Mainhand).copied();
    });
    let sproutling = MonsterId(db().monsters.find("sproutling").expect("sproutling") as u16);
    let mut m = Meter::new("the story companion");
    let mut fought = false;
    for role in 0..3_u8 {
        let ops = [
            InvOp::CompanionRole { role },
            InvOp::CompanionLearn { node: 0 },
            InvOp::CompanionLearn { node: 1 },
            InvOp::CompanionLearn { node: 2 },
            InvOp::CompanionLearn { node: 3 },
            InvOp::CompanionUnequip { slot: 0 },
        ];
        for op in ops {
            m.send(&mut w, a, ZoneCommandKind::Inventory(op));
        }
        for k in 0..4 {
            let (s, c) = rb_sim_math::sin_cos(k as f32 * 1.5);
            w.spawn_monster(
                sproutling,
                MonsterRank::Elite,
                30,
                home.0 + c * 4.0,
                home.1 + s * 4.0,
            );
        }
        for tick in 0..20 * 12_u32 {
            heal(&mut w, a);
            if tick == 100 {
                w.set_party(a, 3);
            } else if tick == 140 {
                w.set_party(a, 0);
            }
            let at = nearest(&w, a, 30.0).and_then(|t| w.monster_ref(t as u16));
            m.tick(
                &mut w,
                &[ZoneCommand {
                    avatar: a,
                    kind: ZoneCommandKind::Target {
                        target: at,
                        pursue: true,
                    },
                }],
            );
            fought |= w
                .pets()
                .list
                .iter()
                .any(|p| p.live() && p.target != crate::zone::systems::pets::PetTarget::None);
        }
        let mut save = w.companion_save(a);
        m.call("the companion's save", || save = w.companion_save(a));
        m.call("the companion's restore", || w.set_companion(a, &save));
        m.run(&mut w, 20);
        m.send(&mut w, a, ZoneCommandKind::Inventory(InvOp::CompanionReset));
    }
    assert!(fought, "it took a foe");
    m.saw(&[ZoneEventKind::PetSummoned]);
}
