//! Panics a shard test arms on a room (feature `fault-injection`, which only the
//! dev-dependencies of `rb_game_shard` turn on): a leave, a drain and an adoption reach nothing
//! a test can break from outside. No production build compiles them.

/// Where the armed panic fires.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// A shard takes the room.
    Adopt,
    /// After the room let a session go.
    Leave,
    /// After the room started to drain (zone rooms only).
    Drain,
}
