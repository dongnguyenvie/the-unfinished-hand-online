//! Dialogue (`docs/specs/mmo.md` §12.2): the server walks the graph, the client shows the text of
//! the node and choice ids it is sent. A `Choose` is checked (dialogue open, node current,
//! choice allowed, within talk range of the NPC) before its actions run.

use rb_sim_content::dialogue::{Goto, TALK_RANGE};
use rb_sim_math::len2;

use crate::zone::state::NONE;
use crate::zone::world::ZoneWorld;

use super::{act, cond, refuse, refused};

/// The dialogue an avatar has open (`Dialogue` message, §9.1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DialogueView {
    /// The `DialogueId`, or [`NONE`] when closed.
    pub dialogue: u16,
    /// The node index in the dialogue.
    pub node: u8,
    /// The NPC slot spoken to, or [`NONE`] (a `start_dialogue` action).
    pub npc: u16,
    /// Bit `i`: choice `i` of the node may be picked.
    pub choices: u32,
    /// Bumped on every change: the room sends the view when it moved.
    pub seq: u32,
}

impl DialogueView {
    pub const CLOSED: DialogueView = DialogueView {
        dialogue: NONE,
        node: 0,
        npc: NONE,
        choices: 0,
        seq: 0,
    };

    #[inline]
    pub const fn is_open(&self) -> bool {
        self.dialogue != NONE
    }
}

/// Opens dialogue `d` at the first entry whose condition holds.
pub(crate) fn open(w: &mut ZoneWorld, a: usize, d: u16, npc: u16) {
    let Some(def) = w.db.dialogues.get(usize::from(d)) else {
        return;
    };
    let Some(entry) = def.entries.iter().find(|e| cond::eval(w, a, &e.when, None)) else {
        return;
    };
    w.quests.dialog[a].dialogue = d;
    w.quests.dialog[a].npc = npc;
    goto(w, a, entry.node.0);
}

/// Moves to `node`: runs its actions and works out the choices the avatar may pick.
fn goto(w: &mut ZoneWorld, a: usize, node: u8) {
    let d = w.quests.dialog[a].dialogue;
    let Some(n) =
        w.db.dialogues
            .get(usize::from(d))
            .and_then(|def| def.nodes.get(usize::from(node)))
    else {
        close(w, a);
        return;
    };
    w.quests.dialog[a].node = node;
    act::run(w, a as u16, NONE, None, &n.actions);
    // The node's actions may have opened another dialogue.
    if w.quests.dialog[a].dialogue != d || w.quests.dialog[a].node != node {
        return;
    }
    let mut mask = 0u32;
    for (i, c) in n.choices.iter().enumerate().take(32) {
        if cond::eval(w, a, &c.show_if, None) {
            mask |= 1 << i;
        }
    }
    let v = &mut w.quests.dialog[a];
    v.choices = mask;
    v.seq = v.seq.wrapping_add(1);
}

pub(crate) fn close(w: &mut ZoneWorld, a: usize) {
    let v = &mut w.quests.dialog[a];
    if v.is_open() {
        let seq = v.seq.wrapping_add(1);
        *v = DialogueView {
            seq,
            ..DialogueView::CLOSED
        };
    }
}

pub(crate) fn choose(w: &mut ZoneWorld, a: usize, node: u8, choice: u8) {
    let v = w.quests.dialog[a];
    if !v.is_open() || v.node != node || choice >= 32 || v.choices & (1 << choice) == 0 {
        refuse(w, a as u16, NONE, refused::UNKNOWN);
        return;
    }
    if v.npc != NONE {
        let near = w.npcs.list.get(usize::from(v.npc)).is_some_and(|n| {
            let m = &w.avatars.mv[a];
            len2(n.x - m.x, n.z - m.z) <= TALK_RANGE * TALK_RANGE
        });
        if !near {
            close(w, a);
            refuse(w, a as u16, NONE, refused::FAR);
            return;
        }
    }
    let Some(c) =
        w.db.dialogues
            .get(usize::from(v.dialogue))
            .and_then(|d| d.nodes.get(usize::from(node)))
            .and_then(|n| n.choices.get(usize::from(choice)))
    else {
        return;
    };
    // Checked again now: the world may have moved since the node opened.
    if !cond::eval(w, a, &c.show_if, None) {
        refuse(w, a as u16, NONE, refused::REQUIREMENTS);
        return;
    }
    act::run(w, a as u16, NONE, None, &c.actions);
    if w.quests.dialog[a].dialogue != v.dialogue || w.quests.dialog[a].node != node {
        return;
    }
    match c.goto {
        Goto::Node(n) => goto(w, a, n.0),
        Goto::End => close(w, a),
    }
}
