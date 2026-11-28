//! Dialogue graphs (mmo.md §12.2). The server holds the graph; the text is the explicit
//! [`TextId`] of each node and choice, so writers pick their keys and lines can be shared.

use serde::{Deserialize, Serialize};

use crate::ids::{LocalId, NpcId, TextId};
use crate::quests::{Action, Condition};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Speaker {
    Npc(NpcId),
    Player,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Goto {
    Node(LocalId),
    End,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub text: TextId,
    #[serde(default)]
    pub show_if: Condition,
    #[serde(default)]
    pub actions: Vec<Action>,
    pub goto: Goto,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    /// Stable within the dialogue.
    #[serde(rename = "id")]
    pub key: String,
    pub speaker: Speaker,
    pub text: TextId,
    /// Run when the node opens (a `signal` for a `talk to … and hear …` objective).
    #[serde(default)]
    pub actions: Vec<Action>,
    #[serde(default)]
    pub choices: Vec<Choice>,
}

/// Where a talk starts: the first entry whose condition holds for the character.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    #[serde(default, rename = "if")]
    pub when: Condition,
    pub node: LocalId,
}

pub const MAX_NODES: usize = 255;
/// A choice is allowed only within this distance of the NPC (mmo.md §12.2).
pub const TALK_RANGE: f32 = 4.0;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DialogueDef {
    #[serde(rename = "id")]
    pub key: String,
    pub entries: Vec<Entry>,
    pub nodes: Vec<Node>,
}
