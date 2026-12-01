//! Chat lines (mmo.md §9.1, §11.1): `ChatSend` (C→S) and `Chat` (S→C), postcard control
//! messages. Text is UTF-8, at most [`CHAT_TEXT_CHARS`] characters and [`CHAT_TEXT_BYTES`]
//! bytes; the node checks both, normalises it and strips control characters.

use serde::{Deserialize, Serialize};

use crate::msg::{Control, MsgTag};

/// Characters of one line (§9.1).
pub const CHAT_TEXT_CHARS: usize = 200;
/// Bytes of one line: 200 characters of up to 4 bytes.
pub const CHAT_TEXT_BYTES: usize = 4 * CHAT_TEXT_CHARS;
/// Bytes of a speaker name in `Chat`.
pub const CHAT_FROM_MAX: usize = 32;
/// Bytes of a guild tag in `Chat`.
pub const CHAT_TAG_MAX: usize = 8;
/// The largest `ChatSend`: tag, channel, target, text and its length varint, and a location
/// (two zigzag varints of up to 5 bytes).
pub const CHAT_SEND_MAX: usize = 1 + 1 + 17 + 2 + CHAT_TEXT_BYTES + 3 + 1 + 5 + 5;
/// Bytes kept free in a line's text for the location token the node writes (issue 305).
pub const CHAT_SHARE_BYTES: usize = 48;
/// The first character of a location token in `Chat.text` (a control character: no player can
/// type it, `clean_text` strips them). The token is `\u{2}loc:<zx>:<zz>:<x>:<z>:<instance>\u{3}`
/// and comes before the player's words.
pub const CHAT_SHARE_OPEN: char = '\u{2}';
/// The last character of a location token.
pub const CHAT_SHARE_CLOSE: char = '\u{3}';
/// The largest `Chat`.
pub const CHAT_MAX: usize =
    1 + 1 + 16 + 1 + CHAT_FROM_MAX + 1 + CHAT_TAG_MAX + 2 + CHAT_TEXT_BYTES + 4;

/// The channels of §11.1. Postcard varints in declaration order: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChatChannel {
    /// 30 units around the speaker; room only.
    Say,
    /// The zone instance; room only.
    Yell,
    /// Every channel of the zone key (`mmo:chat:zone:<key>`).
    Zone,
    /// The party (`mmo:party:<id>`).
    Party,
    /// The raid; carried on the party channel until raids exist.
    Raid,
    /// The guild (`mmo:guild:<id>`).
    Guild,
    /// The academy house (`mmo:faction:<id>`).
    Faction,
    /// One character (`mmo:whisper:<character_id>`).
    Whisper,
    /// API and GM announcements; never sent by a client.
    System,
    /// World events (`mmo:world`); never sent by a client.
    World,
    /// S→C only: the whisper target `from_character` is not online. The client words it.
    Offline,
}

impl ChatChannel {
    /// A client may send on this channel.
    pub const fn client_may_send(self) -> bool {
        !matches!(self, Self::System | Self::World | Self::Offline)
    }
}

/// A shared location (issue 305): the hero's world position in whole metres. The node takes the
/// zone from the sender's own session, clamps the point to that zone and writes the token.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatLoc {
    pub x: i32,
    pub z: i32,
}

/// C→S. `target` is the whisper target's character id (other channels: `None`). `loc` shares
/// the sender's position; the text may then be empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatSend<'a> {
    pub channel: ChatChannel,
    pub target: Option<[u8; 16]>,
    #[serde(borrow)]
    pub text: &'a str,
    pub loc: Option<ChatLoc>,
}

/// S→C. `from_character` is zero for system lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chat<'a> {
    pub channel: ChatChannel,
    pub from_character: [u8; 16],
    #[serde(borrow)]
    pub from: &'a str,
    #[serde(borrow)]
    pub guild_tag: &'a str,
    #[serde(borrow)]
    pub text: &'a str,
}

impl Control for ChatSend<'_> {
    const TAG: MsgTag = MsgTag::ChatSend;
}
impl Control for Chat<'_> {
    const TAG: MsgTag = MsgTag::Chat;
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::{decode_control, encode_control};

    #[test]
    fn the_longest_lines_fit() {
        let text: String = core::iter::repeat_n('\u{1F600}', CHAT_TEXT_CHARS).collect();
        assert_eq!(text.len(), CHAT_TEXT_BYTES);
        let mut buf = [0u8; CHAT_MAX];
        let send = ChatSend {
            channel: ChatChannel::Whisper,
            target: Some([0xFF; 16]),
            text: &text,
            loc: Some(ChatLoc {
                x: i32::MIN,
                z: i32::MIN,
            }),
        };
        let n = encode_control(&send, &mut buf[..CHAT_SEND_MAX]).unwrap();
        assert_eq!(decode_control::<ChatSend<'_>>(&buf[..n]).unwrap(), send);
        let from: String = core::iter::repeat_n('w', CHAT_FROM_MAX).collect();
        let tag: String = core::iter::repeat_n('t', CHAT_TAG_MAX).collect();
        let chat = Chat {
            channel: ChatChannel::Offline,
            from_character: [0xFF; 16],
            from: &from,
            guild_tag: &tag,
            text: &text,
        };
        let n = encode_control(&chat, &mut buf).unwrap();
        assert_eq!(decode_control::<Chat<'_>>(&buf[..n]).unwrap(), chat);
    }
}
