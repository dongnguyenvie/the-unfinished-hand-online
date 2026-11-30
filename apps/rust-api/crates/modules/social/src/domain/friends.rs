//! Friend list rules (`docs/specs/mmo.md` §11.7).

/// The most friends one character keeps.
pub const FRIENDS_MAX: usize = 100;

/// The most requests one character may have waiting on others.
pub const FRIEND_REQUESTS_OUT_MAX: usize = 20;

/// The most requests waiting on one character; more are refused until they answer some.
pub const FRIEND_REQUESTS_IN_MAX: usize = 50;

/// Requests one character may send in [`FRIEND_REQUEST_WINDOW_SECS`].
pub const FRIEND_REQUEST_RATE: u32 = 20;

/// The window of [`FRIEND_REQUEST_RATE`], in seconds.
pub const FRIEND_REQUEST_WINDOW_SECS: u64 = 600;

/// What a friend notice on the whisper topic tells its reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FriendNoticeKind {
    /// A request arrived.
    Request,
    /// The other side accepted our request.
    Accepted,
}

impl FriendNoticeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Request => "request",
            Self::Accepted => "accepted",
        }
    }
}
