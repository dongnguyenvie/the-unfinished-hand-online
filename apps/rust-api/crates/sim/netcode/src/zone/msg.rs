//! The postcard zone messages (`docs/specs/mmo.md` §9.1): `ZoneWelcome`, `Action`,
//! `ActionResult`, `Dialogue`, `ZoneTransfer` (chat is `crate::chat`, P14). Every message is a fixed-size
//! `Copy` value (text is a byte array) so the room and the client decode without allocating.
//!
//! P10 maps the `Action` ops the sim has (cast, evade, tonic, pick up, target, stop, inventory,
//! vendor, trade, progress); P15 adds the quest ops (talk, choose, use, accept, abandon, turn in,
//! board) and `Interact` on an NPC (a talk); P12 adds `Travel`, P27 `Pvp`, P24 `WorldTier`, `UseKey` and
//! `Summon`, P25 `OpenRift`, the tamer `Pet`, the chat `Typing` flag. `MoveTo`, `Respawn`, `Emote` and `Interact` on anything else answer
//! `Unsupported` until their phases (P11).

use rb_sim_content::common::{Attr, BaseSlot};
use rb_sim_content::endgame::TIERS;
use rb_sim_content::events::INK_CHESTS_MAX;
use rb_sim_content::ids::{
    AspectId, BranchId, GemId, MasteryNodeId, PetId, QuestId, RecipeId, SkillId,
};
use rb_sim_content::quests::ObjectKind;
use rb_sim_world::rpg::inventory::EquipSlot;
use rb_sim_world::rpg::tree::NodeIndex;
use rb_sim_world::zone::systems::crafting::CraftOp;
use rb_sim_world::zone::systems::endgame::{EndgameOp, NO_KEY};
use rb_sim_world::zone::systems::mail::MailOp;
use rb_sim_world::zone::systems::market::MarketOp;
use rb_sim_world::zone::systems::pets::{PET_SLOTS, PetOrder};
use rb_sim_world::zone::systems::pvp::{PkMode, PvpOp};
use rb_sim_world::zone::systems::quests::{KEY_SLOTS, QuestOp};
use rb_sim_world::zone::systems::rift::{OPEN_KEYSTONE, OPEN_NORMAL, OPEN_WEEKLY};
use rb_sim_world::zone::systems::trade::TradeOp;
use rb_sim_world::zone::systems::vendors::{InvOp, VendorOp};
use rb_sim_world::zone::{
    CastRequest, MAX_AVATARS, MonsterRef, ProgressOp, Tonic, ZoneCommandKind, ZoneWorld,
};
use serde::{Deserialize, Serialize};

use crate::msg::{Control, MsgTag};
use crate::zone::entity::{AVATAR_BASE, MONSTER_BASE, NPC_BASE};

/// The terrain the client generates (it has the same generator as the server).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TerrainKey {
    Overworld {
        zx: i32,
        zz: i32,
    },
    /// A `DungeonTheme` index.
    Dungeon {
        theme: u8,
    },
}

impl Default for TerrainKey {
    fn default() -> Self {
        Self::Overworld { zx: 0, zz: 0 }
    }
}

/// Replaces `Welcome` in zone modes. A full `OwnerState` follows it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZoneWelcome {
    pub proto: u16,
    pub session: u64,
    /// The zone instance (room) id.
    pub instance: u64,
    /// The mode id.
    pub mode: u16,
    pub channel: u16,
    /// The own avatar's wire id and generation.
    pub own_id: u16,
    pub own_gen: u8,
    /// The terrain generator seed and key.
    pub world_seed: i32,
    pub terrain: TerrainKey,
    /// The zone minimum corner: wire positions are relative to it.
    pub origin: (i32, i32),
    pub tick_hz: u16,
    /// Room tick at send time.
    pub server_tick: u32,
    /// Server wall clock (day and night, vendor days).
    pub unix_ms: u64,
    pub input_redundancy: u8,
    pub content_hash: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InvAction {
    /// `slot`: an `EquipSlot` index, or none for the item's own slot.
    Equip {
        bag: u16,
        slot: Option<u8>,
    },
    Unequip {
        slot: u8,
        to: Option<u16>,
    },
    Move {
        from: u16,
        to: u16,
    },
    Sort,
    Junk {
        bag: u16,
        junk: bool,
    },
    Discard {
        bag: u16,
    },
    /// The story companion (mmo.md §13.10): its role, a tree node, a tree reset and its gear.
    CompanionRole {
        role: u8,
    },
    CompanionLearn {
        node: u8,
    },
    CompanionReset,
    CompanionEquip {
        bag: u16,
    },
    /// Gear slot 0 weapon, 1 relic.
    CompanionUnequip {
        slot: u8,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VendorAction {
    Buy {
        item: u8,
    },
    Sell {
        bag: u16,
    },
    SellJunk,
    SellMaterials,
    BuyBack {
        item: u8,
    },
    /// An `EquipSlot` index.
    Repair {
        slot: u8,
    },
    RepairAll,
    Salvage {
        bag: u16,
    },
    Refill,
    BrewTonic,
    /// A `BaseSlot` index.
    Gamble {
        slot: u8,
    },
    Tonic {
        boon: u8,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum ActionOp {
    /// Bar slot `slot` at monster `target` (wire id, generation) and/or a world point. `target` may
    /// also be a Scraper, or for a Scraper its foe (§11.9).
    Cast {
        slot: u8,
        target: Option<(u16, u8)>,
        point: Option<(f32, f32)>,
    },
    /// Rolls on input tick `tick`, as the client predicts it: the room keeps one that comes
    /// early until then, and runs a late one at once.
    Evade {
        dir_x: f32,
        dir_z: f32,
        tick: u32,
    },
    /// A `Tonic` index.
    Potion {
        tonic: u8,
    },
    /// A drop id (`EntityInfo.value` of a drop).
    PickUp {
        drop: u32,
    },
    /// Select (and maybe walk to) a monster, or who `Cast` may name; `entity` `0xFFFF` clears.
    Target {
        entity: u16,
        generation: u8,
        pursue: bool,
    },
    Stop,
    Inventory(InvAction),
    /// `npc` is the NPC's wire id.
    Vendor {
        npc: u16,
        op: VendorAction,
    },
    MoveTo {
        x: f32,
        z: f32,
    },
    Interact {
        entity: u16,
    },
    Respawn,
    Emote {
        id: u8,
    },
    /// A direct trade step (P20, `TradeOp`).
    Trade(TradeAction),
    /// Skill tree, stats, bar, mastery, sage, loadouts and meditation (P17, `ProgressOp`).
    Progress(ProgressAction),
    /// Crafting, upgrading, imprinting, rerolling and socketing (P19, `CraftOp`).
    Craft(CraftAction),
    /// Talk to an NPC (wire id): its dialogue, `talk` and `deliver` objectives, turn-ins.
    Talk {
        npc: u16,
    },
    /// Pick choice `choice` of node `node` of the open dialogue.
    Choose {
        node: u8,
        choice: u8,
    },
    CloseDialogue,
    /// Use an object (`ObjectKind` index) here; `element` a puzzle element or `0xFF`.
    UseObject {
        object: u8,
        element: u8,
    },
    QuestAccept {
        quest: u16,
    },
    QuestAbandon {
        quest: u16,
    },
    /// Hand in a ready quest; `pick` chooses a `choose` reward.
    QuestTurnIn {
        quest: u16,
        pick: u8,
    },
    /// Take the bounty board's offer `slot`.
    BoardTake {
        slot: u8,
    },
    /// Jump to the attuned waystone of zone `ow:<zx>:<zz>` (P12): free from a waystone in reach,
    /// else for a gold fare after a channel.
    Travel {
        zx: i8,
        zz: i8,
    },
    /// A PK mode switch, a duel step or a vendetta (P27, `PvpOp`).
    Pvp(PvpAction),
    /// List, buy or cancel at a market clerk (P21, `MarketOp`).
    Market(MarketAction),
    /// Take mail `mail` (its uuid bytes) at the mailbox NPC `npc` (wire id) (P21, `MailOp`).
    MailTake {
        npc: u16,
        mail: [u8; 16],
    },
    /// Open the stock of the vendor `npc` (wire id) in the gear messages; `0xFFFF` closes it (P29).
    Shop {
        npc: u16,
    },
    /// Pick world tier 1..4 at a town statue: a transfer to the same zone on it (P24).
    WorldTier {
        tier: u8,
    },
    /// Arm key `slot` of the key ring for the next dungeon door, or 255 to put it away (P24).
    UseKey {
        slot: u8,
    },
    /// Summon the lair of boss row `boss` (`content/bosses.json`) in a town (P24).
    Summon {
        boss: u16,
    },
    /// Open a rift at a town's obelisk: `how` 0 with a rift key, 1 with the keystone (P25), 2
    /// this week's weekly rift (#198).
    OpenRift {
        how: u8,
    },
    /// An order to the own companions (`PetOrder`: 0 attack, 1 guard, 2 heel, 3 town).
    Pet {
        order: u8,
    },
    /// The player is typing a chat line, or stopped (§11.1): the room times it out.
    Typing {
        on: bool,
    },
    /// Pay ink for ink chest `chest` of the flood here and take an item for slot `slot` (a
    /// `BaseSlot` index) (§14.11).
    InkChest {
        chest: u8,
        slot: u8,
    },
    /// A Scraper asks to hunt the avatar with wire id `target` (§11.9): only the wanderers service
    /// sends it, and the sim refuses it from anybody else.
    Hunt {
        target: u16,
    },
}

/// `PvpOp` on the wire: `mode` a `PkMode` index, the others avatar wire ids.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PvpAction {
    Mode { mode: u8 },
    Duel { target: u16 },
    DuelAnswer { from: u16, accept: bool },
    Vendetta { target: u16 },
}

/// `MarketOp` on the wire: `npc` is the clerk's wire id, `listing` the listing's uuid bytes
/// (`market_listings.id`, as `GET /v1/mmo/market` lists it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarketAction {
    List {
        npc: u16,
        bag: u16,
        price: u32,
    },
    Buy {
        npc: u16,
        listing: [u8; 16],
        price: u32,
    },
    Cancel {
        npc: u16,
        listing: [u8; 16],
    },
}

/// `CraftOp` on the wire: `npc` is the smith or jeweller's wire id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CraftAction {
    Salvage {
        npc: u16,
        bag: u16,
    },
    Craft {
        npc: u16,
        recipe: u16,
        aspect: Option<u16>,
    },
    Imprint {
        npc: u16,
        bag: u16,
        aspect: u16,
    },
    Reroll {
        npc: u16,
        bag: u16,
        affix: u8,
    },
    Upgrade {
        npc: u16,
        bag: u16,
        use_ward: bool,
    },
    AddSocket {
        npc: u16,
        bag: u16,
    },
    SocketGem {
        npc: u16,
        bag: u16,
        socket: u8,
        gem: u16,
    },
    UnsocketGem {
        npc: u16,
        bag: u16,
        socket: u8,
    },
    CombineGem {
        npc: u16,
        gem: u16,
    },
}

/// `TradeOp` on the wire: `with` is the other avatar's wire id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TradeAction {
    Open { with: u16 },
    Offer { bag: u16 },
    Withdraw { bag: u16 },
    Gold { amount: u32 },
    Lock,
    Unlock,
    Confirm,
    Cancel,
}

/// An empty entry of `ProgressAction::SetRoster`.
pub const NO_KIND: u8 = 0xFF;

/// `ProgressOp` on the wire: `npc` is the sage's wire id, `attr` an `Attr` index, `skill` and
/// `node` (mastery) content indices, `node` (tree) a `NodeIndex`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProgressAction {
    LearnSkill {
        node: u8,
    },
    SpendStat {
        attr: u8,
        points: u16,
    },
    SetBar {
        slot: u8,
        skill: Option<u16>,
    },
    SpendMastery {
        node: u16,
    },
    RefundSkill {
        npc: u16,
        node: u8,
    },
    RespecSkills {
        npc: u16,
    },
    RespecStats {
        npc: u16,
    },
    RespecMastery {
        npc: u16,
    },
    SaveLoadout {
        slot: u8,
    },
    SwitchLoadout {
        slot: u8,
    },
    Meditate {
        on: bool,
    },
    /// Branch rows; `npc` `0xFFFF`: away from a sage (a first choice).
    ChooseBranch {
        npc: u16,
        main: u16,
        second: Option<u16>,
    },
    /// The companions the Sketch button draws: `content/pets.json` rows, `0xFF` none.
    SetRoster {
        roster: [u8; PET_SLOTS],
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Action {
    pub seq: u16,
    pub op: ActionOp,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionCode {
    /// Queued for the next tick (its outcome comes in `ZoneEvents`).
    #[default]
    Ok,
    RateLimited,
    /// Names something that does not exist, or a bad value.
    Invalid,
    /// Not handled by this server yet.
    Unsupported,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionResult {
    pub seq: u16,
    pub code: ActionCode,
}

/// The open dialogue (§12.2): the client shows the text of `dlg` node and its allowed choices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dialogue {
    /// The NPC's wire id, or `0xFFFF` (a dialogue a quest started).
    pub npc: u16,
    /// `dialogue id << 8 | node index`, or [`Dialogue::CLOSED`].
    pub node: u32,
    /// Bit `i`: choice `i` of the node may be picked.
    pub choices: u32,
}

impl Dialogue {
    pub const CLOSED: u32 = u32::MAX;

    /// The message for the sim's view of an avatar's dialogue.
    pub fn of(v: &rb_sim_world::zone::systems::quests::DialogueView) -> Self {
        if !v.is_open() {
            return Self {
                npc: 0xFFFF,
                node: Self::CLOSED,
                choices: 0,
            };
        }
        Self {
            npc: if v.npc == rb_sim_world::zone::NONE {
                0xFFFF
            } else {
                NPC_BASE + v.npc
            },
            node: u32::from(v.dialogue) << 8 | u32::from(v.node),
            choices: v.choices,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZoneTransfer {
    pub token: [u8; 32],
    pub zone: [u8; 32],
    pub zone_len: u8,
    pub kind: u8,
}

impl Control for ZoneWelcome {
    const TAG: MsgTag = MsgTag::ZoneWelcome;
}
impl Control for Action {
    const TAG: MsgTag = MsgTag::Action;
}
impl Control for ActionResult {
    const TAG: MsgTag = MsgTag::ActionResult;
}
impl Control for Dialogue {
    const TAG: MsgTag = MsgTag::Dialogue;
}
impl Control for ZoneTransfer {
    const TAG: MsgTag = MsgTag::ZoneTransfer;
}

// ---------------------------------------------------------------------------------------------
// Action → sim command

#[inline]
fn equip_slot(i: u8) -> Option<EquipSlot> {
    EquipSlot::ALL.get(i as usize).copied()
}

/// NPC wire ids (`NPC_BASE..DROP_BASE`).
const MAX_NPC_WIRE: u16 = crate::zone::entity::DROP_BASE - NPC_BASE;

/// The live monster of wire id `id` with wire generation `generation`. An avatar's id names a
/// Scraper or a Scraper's foe (§11.9); its wire generation is the frame's, which the sim does not
/// know, so it is not compared.
fn monster_ref(w: &ZoneWorld, id: u16, generation: u8) -> Option<MonsterRef> {
    if id < MAX_AVATARS as u16 {
        return w.avatar_ref(id);
    }
    let slot = id.checked_sub(MONSTER_BASE)?;
    let r = w.monster_ref(slot)?;
    (r.generation as u8 == generation).then_some(r)
}

/// What `op` asks of the sim, checked against `w`. `Err` is the code to answer with.
pub fn action_command(op: &ActionOp, w: &ZoneWorld) -> Result<ZoneCommandKind, ActionCode> {
    let finite = |v: f32| v.is_finite();
    Ok(match *op {
        ActionOp::Cast {
            slot,
            target,
            point,
        } => {
            if slot as usize >= rb_sim_world::zone::SKILL_SLOTS {
                return Err(ActionCode::Invalid);
            }
            let target = match target {
                Some((id, g)) => Some(monster_ref(w, id, g).ok_or(ActionCode::Invalid)?),
                None => None,
            };
            if point.is_some_and(|(x, z)| !finite(x) || !finite(z)) {
                return Err(ActionCode::Invalid);
            }
            ZoneCommandKind::Cast(CastRequest {
                slot,
                target,
                point,
            })
        }
        ActionOp::Evade { dir_x, dir_z, .. } => {
            if !finite(dir_x) || !finite(dir_z) {
                return Err(ActionCode::Invalid);
            }
            ZoneCommandKind::Evade { dir_x, dir_z }
        }
        ActionOp::Potion { tonic } => ZoneCommandKind::Tonic(match tonic {
            0 => Tonic::Healing,
            1 => Tonic::Resource,
            _ => return Err(ActionCode::Invalid),
        }),
        ActionOp::PickUp { drop } => ZoneCommandKind::PickUp { drop },
        ActionOp::Target {
            entity,
            generation,
            pursue,
        } => ZoneCommandKind::Target {
            target: if entity == u16::MAX {
                None
            } else {
                Some(monster_ref(w, entity, generation).ok_or(ActionCode::Invalid)?)
            },
            pursue,
        },
        ActionOp::Stop => ZoneCommandKind::Stop,
        ActionOp::Inventory(inv) => ZoneCommandKind::Inventory(match inv {
            InvAction::Equip { bag, slot } => InvOp::Equip {
                bag,
                slot: match slot {
                    Some(s) => Some(equip_slot(s).ok_or(ActionCode::Invalid)?),
                    None => None,
                },
            },
            InvAction::Unequip { slot, to } => InvOp::Unequip {
                slot: equip_slot(slot).ok_or(ActionCode::Invalid)?,
                to,
            },
            InvAction::Move { from, to } => InvOp::Move { from, to },
            InvAction::Sort => InvOp::Sort,
            InvAction::Junk { bag, junk } => InvOp::Junk { bag, junk },
            InvAction::Discard { bag } => InvOp::Discard { bag },
            InvAction::CompanionRole { role } => InvOp::CompanionRole { role },
            InvAction::CompanionLearn { node } => InvOp::CompanionLearn { node },
            InvAction::CompanionReset => InvOp::CompanionReset,
            InvAction::CompanionEquip { bag } => InvOp::CompanionEquip { bag },
            InvAction::CompanionUnequip { slot } => InvOp::CompanionUnequip { slot },
        }),
        ActionOp::Vendor { npc, op } => {
            let idx = npc.checked_sub(NPC_BASE).ok_or(ActionCode::Invalid)?;
            if w.npcs().list.get(idx as usize).is_none_or(|n| n.is_free()) {
                return Err(ActionCode::Invalid);
            }
            ZoneCommandKind::Vendor {
                npc: idx,
                op: match op {
                    VendorAction::Buy { item } => VendorOp::Buy { item },
                    VendorAction::Sell { bag } => VendorOp::Sell { bag },
                    VendorAction::SellJunk => VendorOp::SellJunk,
                    VendorAction::SellMaterials => VendorOp::SellMaterials,
                    VendorAction::BuyBack { item } => VendorOp::BuyBack { item },
                    VendorAction::Repair { slot } => VendorOp::Repair {
                        slot: equip_slot(slot).ok_or(ActionCode::Invalid)?,
                    },
                    VendorAction::RepairAll => VendorOp::RepairAll,
                    VendorAction::Salvage { bag } => VendorOp::Salvage { bag },
                    VendorAction::Refill => VendorOp::Refill,
                    VendorAction::BrewTonic => VendorOp::BrewTonic,
                    VendorAction::Gamble { slot } => VendorOp::Gamble {
                        slot: BaseSlot::ALL
                            .get(slot as usize)
                            .copied()
                            .ok_or(ActionCode::Invalid)?,
                    },
                    VendorAction::Tonic { boon } => VendorOp::Tonic { boon },
                },
            }
        }
        ActionOp::Trade(t) => ZoneCommandKind::Trade(match t {
            TradeAction::Open { with } => {
                if with.wrapping_sub(AVATAR_BASE) >= MAX_AVATARS as u16 {
                    return Err(ActionCode::Invalid);
                }
                TradeOp::Open {
                    with: with - AVATAR_BASE,
                }
            }
            TradeAction::Offer { bag } => TradeOp::Offer { bag },
            TradeAction::Withdraw { bag } => TradeOp::Withdraw { bag },
            TradeAction::Gold { amount } => TradeOp::Gold { amount },
            TradeAction::Lock => TradeOp::Lock,
            TradeAction::Unlock => TradeOp::Unlock,
            TradeAction::Confirm => TradeOp::Confirm,
            TradeAction::Cancel => TradeOp::Cancel,
        }),
        ActionOp::Progress(p) => {
            let sage = |npc: u16| npc.checked_sub(NPC_BASE).ok_or(ActionCode::Invalid);
            ZoneCommandKind::Progress(match p {
                ProgressAction::LearnSkill { node } => ProgressOp::LearnSkill {
                    node: NodeIndex(node),
                },
                ProgressAction::SpendStat { attr, points } => ProgressOp::SpendStat {
                    attr: Attr::ALL
                        .get(usize::from(attr))
                        .copied()
                        .ok_or(ActionCode::Invalid)?,
                    points,
                },
                ProgressAction::SetBar { slot, skill } => ProgressOp::SetBar {
                    slot,
                    skill: skill.map(SkillId),
                },
                ProgressAction::SpendMastery { node } => ProgressOp::SpendMastery {
                    node: MasteryNodeId(node),
                },
                ProgressAction::RefundSkill { npc, node } => ProgressOp::RefundSkill {
                    npc: sage(npc)?,
                    node: NodeIndex(node),
                },
                ProgressAction::RespecSkills { npc } => {
                    ProgressOp::RespecSkills { npc: sage(npc)? }
                }
                ProgressAction::RespecStats { npc } => ProgressOp::RespecStats { npc: sage(npc)? },
                ProgressAction::RespecMastery { npc } => {
                    ProgressOp::RespecMastery { npc: sage(npc)? }
                }
                ProgressAction::SaveLoadout { slot } => ProgressOp::SaveLoadout { slot },
                ProgressAction::SwitchLoadout { slot } => ProgressOp::SwitchLoadout { slot },
                ProgressAction::Meditate { on } => ProgressOp::Meditate { on },
                ProgressAction::ChooseBranch { npc, main, second } => ProgressOp::ChooseBranch {
                    npc: sage(npc)?,
                    main: BranchId(main),
                    second: second.map(BranchId),
                },
                ProgressAction::SetRoster { roster } => ProgressOp::SetRoster {
                    roster: roster.map(|k| (k != NO_KIND).then_some(PetId(u16::from(k)))),
                },
            })
        }
        ActionOp::Craft(c) => {
            let npc_idx = |npc: u16| -> Result<u16, ActionCode> {
                let idx = npc.checked_sub(NPC_BASE).ok_or(ActionCode::Invalid)?;
                if w.npcs().list.get(idx as usize).is_none_or(|n| n.is_free()) {
                    return Err(ActionCode::Invalid);
                }
                Ok(idx)
            };
            ZoneCommandKind::Craft(match c {
                CraftAction::Salvage { npc, bag } => CraftOp::Salvage {
                    npc: npc_idx(npc)?,
                    bag,
                },
                CraftAction::Craft {
                    npc,
                    recipe,
                    aspect,
                } => CraftOp::Craft {
                    npc: npc_idx(npc)?,
                    recipe: RecipeId(recipe),
                    aspect: aspect.map(AspectId),
                },
                CraftAction::Imprint { npc, bag, aspect } => CraftOp::Imprint {
                    npc: npc_idx(npc)?,
                    bag,
                    aspect: AspectId(aspect),
                },
                CraftAction::Reroll { npc, bag, affix } => CraftOp::Reroll {
                    npc: npc_idx(npc)?,
                    bag,
                    affix,
                },
                CraftAction::Upgrade { npc, bag, use_ward } => CraftOp::Upgrade {
                    npc: npc_idx(npc)?,
                    bag,
                    use_ward,
                },
                CraftAction::AddSocket { npc, bag } => CraftOp::AddSocket {
                    npc: npc_idx(npc)?,
                    bag,
                },
                CraftAction::SocketGem {
                    npc,
                    bag,
                    socket,
                    gem,
                } => CraftOp::SocketGem {
                    npc: npc_idx(npc)?,
                    bag,
                    socket,
                    gem: GemId(gem),
                },
                CraftAction::UnsocketGem { npc, bag, socket } => CraftOp::UnsocketGem {
                    npc: npc_idx(npc)?,
                    bag,
                    socket,
                },
                CraftAction::CombineGem { npc, gem } => CraftOp::CombineGem {
                    npc: npc_idx(npc)?,
                    gem: GemId(gem),
                },
            })
        }
        ActionOp::Market(m) => {
            let clerk = |npc: u16| -> Result<u16, ActionCode> {
                let idx = npc.checked_sub(NPC_BASE).ok_or(ActionCode::Invalid)?;
                if w.npcs().list.get(usize::from(idx)).is_none() {
                    return Err(ActionCode::Invalid);
                }
                Ok(idx)
            };
            ZoneCommandKind::Market(match m {
                MarketAction::List { npc, bag, price } => MarketOp::List {
                    npc: clerk(npc)?,
                    bag,
                    price,
                },
                MarketAction::Buy {
                    npc,
                    listing,
                    price,
                } => MarketOp::Buy {
                    npc: clerk(npc)?,
                    listing,
                    price,
                },
                MarketAction::Cancel { npc, listing } => MarketOp::Cancel {
                    npc: clerk(npc)?,
                    listing,
                },
            })
        }
        ActionOp::MailTake { npc, mail } => {
            let idx = npc.checked_sub(NPC_BASE).ok_or(ActionCode::Invalid)?;
            if w.npcs().list.get(usize::from(idx)).is_none() {
                return Err(ActionCode::Invalid);
            }
            ZoneCommandKind::Mail(MailOp::Take { npc: idx, mail })
        }
        ActionOp::Talk { npc } | ActionOp::Interact { entity: npc }
            if npc.wrapping_sub(NPC_BASE) < MAX_NPC_WIRE =>
        {
            ZoneCommandKind::Quest(QuestOp::Talk {
                npc: npc - NPC_BASE,
            })
        }
        ActionOp::Talk { .. } => return Err(ActionCode::Invalid),
        ActionOp::Choose { node, choice } => {
            ZoneCommandKind::Quest(QuestOp::Choose { node, choice })
        }
        ActionOp::CloseDialogue => ZoneCommandKind::Quest(QuestOp::CloseDialogue),
        ActionOp::UseObject { object, element } => ZoneCommandKind::Quest(QuestOp::Use {
            object: ObjectKind::ALL
                .get(usize::from(object))
                .copied()
                .ok_or(ActionCode::Invalid)?,
            element,
        }),
        ActionOp::QuestAccept { quest } => ZoneCommandKind::Quest(QuestOp::Accept {
            quest: QuestId(quest),
        }),
        ActionOp::QuestAbandon { quest } => ZoneCommandKind::Quest(QuestOp::Abandon {
            quest: QuestId(quest),
        }),
        ActionOp::QuestTurnIn { quest, pick } => ZoneCommandKind::Quest(QuestOp::TurnIn {
            quest: QuestId(quest),
            pick,
        }),
        ActionOp::BoardTake { slot } => ZoneCommandKind::Quest(QuestOp::AcceptBounty { slot }),
        ActionOp::Travel { zx, zz } => {
            if rb_sim_world::zone::systems::zones::zone_bit(i32::from(zx), i32::from(zz)).is_none()
            {
                return Err(ActionCode::Invalid);
            }
            ZoneCommandKind::Travel { zx, zz }
        }
        ActionOp::Pvp(p) => {
            let avatar = |id: u16| {
                if id.wrapping_sub(AVATAR_BASE) < MAX_AVATARS as u16 {
                    Ok(id - AVATAR_BASE)
                } else {
                    Err(ActionCode::Invalid)
                }
            };
            ZoneCommandKind::Pvp(match p {
                PvpAction::Mode { mode } => {
                    PvpOp::Mode(PkMode::from_u8(mode).ok_or(ActionCode::Invalid)?)
                }
                PvpAction::Duel { target } => PvpOp::Duel {
                    target: avatar(target)?,
                },
                PvpAction::DuelAnswer { from, accept } => PvpOp::DuelAnswer {
                    from: avatar(from)?,
                    accept,
                },
                PvpAction::Vendetta { target } => PvpOp::Vendetta {
                    target: avatar(target)?,
                },
            })
        }
        ActionOp::WorldTier { tier } => {
            if !(1..=TIERS).contains(&tier) {
                return Err(ActionCode::Invalid);
            }
            ZoneCommandKind::Endgame(EndgameOp::Tier(tier))
        }
        ActionOp::UseKey { slot } => {
            if slot != NO_KEY && usize::from(slot) >= KEY_SLOTS {
                return Err(ActionCode::Invalid);
            }
            ZoneCommandKind::Endgame(EndgameOp::UseKey(slot))
        }
        ActionOp::Summon { boss } => ZoneCommandKind::Endgame(EndgameOp::Summon(boss)),
        ActionOp::OpenRift { how } => {
            if how != OPEN_NORMAL && how != OPEN_KEYSTONE && how != OPEN_WEEKLY {
                return Err(ActionCode::Invalid);
            }
            ZoneCommandKind::Endgame(EndgameOp::OpenRift(how))
        }
        ActionOp::InkChest { chest, slot } => {
            if usize::from(chest) >= INK_CHESTS_MAX || usize::from(slot) >= BaseSlot::ALL.len() {
                return Err(ActionCode::Invalid);
            }
            ZoneCommandKind::Endgame(EndgameOp::InkChest { chest, slot })
        }
        ActionOp::Pet { order } => {
            ZoneCommandKind::Pet(PetOrder::from_u8(order).ok_or(ActionCode::Invalid)?)
        }
        ActionOp::Typing { on } => ZoneCommandKind::Typing { on },
        ActionOp::Hunt { target } => ZoneCommandKind::Hunt { target },
        ActionOp::Shop { .. }
        | ActionOp::MoveTo { .. }
        | ActionOp::Interact { .. }
        | ActionOp::Respawn
        | ActionOp::Emote { .. } => return Err(ActionCode::Unsupported),
    })
}
