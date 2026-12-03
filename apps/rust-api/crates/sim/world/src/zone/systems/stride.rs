//! Statuses that pay by the metre (`StatusDef::stride`, `docs/specs/mmo.md` §15.14, issue #403): while the
//! avatar holds one, every so many metres it runs loose a free shot at the nearest foe or give it a status.
//!
//! Metres are those walked on foot, stick or pursuit. A dash, a pull or a teleport is none, so nothing a stride
//! sets off can be a stride.

use rb_sim_content::ids::StatusId;

use crate::StateHasher;
use crate::zone::systems::{behaviors, status};
use crate::zone::world::ZoneWorld;

/// Statuses with a stride an avatar runs at once; more of them wait.
const STRIDES: usize = 2;

/// The way run under one status.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Way {
    status: StatusId,
    metres: f32,
    done: u8,
    /// The time the status had left a tick ago: more now is a new one, and the count starts again.
    left: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Strides([Option<Way>; STRIDES]);

impl Strides {
    pub(crate) const NONE: Self = Self([None; STRIDES]);

    pub(crate) fn hash(&self, h: &mut StateHasher) {
        for y in self.0.iter().flatten() {
            h.u32(u32::from(y.status.0) << 8 | u32::from(y.done));
            h.f32(y.metres);
        }
    }
}

/// Avatar `a` walked `moved` metres this tick.
pub(crate) fn run(w: &mut ZoneWorld, a: usize, moved: f32) {
    let db = w.db;
    let held = w.avatars.statuses[a];
    let mut ways = w.skills.avatars[a].strides.0;
    for y in &mut ways {
        if y.is_some_and(|y| !held.has(y.status)) {
            *y = None;
        }
    }
    let stride = |id: StatusId| db.statuses.get(id.index()).and_then(|d| d.stride);
    for st in held.as_slice() {
        let Some(def) = stride(st.id) else {
            continue;
        };
        let at = ways
            .iter()
            .position(|y| y.is_some_and(|y| y.status == st.id))
            .or_else(|| ways.iter().position(Option::is_none));
        let Some(at) = at else {
            continue;
        };
        let mut y = ways[at].filter(|y| st.left <= y.left).unwrap_or(Way {
            status: st.id,
            metres: 0.0,
            done: 0,
            left: 0.0,
        });
        y.left = st.left;
        if y.done < def.max {
            y.metres += moved;
            if y.metres >= def.every {
                y.metres -= def.every;
                let shot = def.cast.is_some_and(|s| behaviors::loose_nearest(w, a, s));
                if let Some(g) = def.gives {
                    status::apply_avatar(w, a, g.status, g.duration, 0.0, 1);
                }
                // A shot with no foe in range is not counted, its metres are gone.
                y.done += u8::from(shot || def.gives.is_some());
            }
        }
        ways[at] = Some(y);
    }
    w.skills.avatars[a].strides.0 = ways;
}
