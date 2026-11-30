//! Shared OpenAPI response schemas for `rb_mod_social`.

use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;

use crate::app::{
    CharacterHouseRow, FriendList, FriendRequestView, FriendView, GuildDetails, HistoryLine,
    HouseCupRow, PartyDetails, ReportRow, SanctionRow, SocialInviteKind, SocialOverview,
};
use crate::domain::{House, RepTier};

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PartyMemberBody {
    pub character_id: String,
    pub slot: u8,
    pub joined_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PartyBody {
    pub id: String,
    pub leader: String,
    pub kind: u8,
    pub loot_rule: u8,
    pub version: i32,
    pub members: Vec<PartyMemberBody>,
    pub created_at: DateTime<Utc>,
}

impl From<PartyDetails> for PartyBody {
    fn from(d: PartyDetails) -> Self {
        Self {
            id: d.party.id.hyphenated().to_string(),
            leader: d.party.leader.hyphenated().to_string(),
            kind: d.party.kind as u8,
            loot_rule: d.party.loot_rule as u8,
            version: d.party.version,
            members: d
                .members
                .into_iter()
                .map(|m| PartyMemberBody {
                    character_id: m.character_id.hyphenated().to_string(),
                    slot: m.slot as u8,
                    joined_at: m.joined_at,
                })
                .collect(),
            created_at: d.party.created_at,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct InviteCreatedBody {
    pub invite_id: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GuildMemberBody {
    pub character_id: String,
    pub rank: u8,
    pub joined_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GuildBody {
    pub id: String,
    pub name: String,
    pub tag: String,
    pub house: Option<String>,
    pub leader: String,
    pub version: i32,
    pub members: Vec<GuildMemberBody>,
    pub created_at: DateTime<Utc>,
}

impl From<GuildDetails> for GuildBody {
    fn from(d: GuildDetails) -> Self {
        Self {
            id: d.guild.id.hyphenated().to_string(),
            name: d.guild.name,
            tag: d.guild.tag,
            house: d
                .guild
                .faction
                .and_then(|f| House::from_u8(f as u8))
                .map(|h| h.key().to_owned()),
            leader: d.guild.leader.hyphenated().to_string(),
            version: d.guild.version,
            members: d
                .members
                .into_iter()
                .map(|m| GuildMemberBody {
                    character_id: m.character_id.hyphenated().to_string(),
                    rank: m.rank as u8,
                    joined_at: m.joined_at,
                })
                .collect(),
            created_at: d.guild.created_at,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CharacterHouseBody {
    pub character_id: String,
    pub house: String,
    pub reputation: i32,
    pub tier: String,
    pub points: i64,
    pub can_change_this_season: bool,
    pub sorted_at: DateTime<Utc>,
}

impl CharacterHouseBody {
    pub fn from_row(r: CharacterHouseRow, current_season: i16) -> Self {
        let house_key = House::from_u8(r.house as u8)
            .map(|h| h.key())
            .unwrap_or("unknown");
        Self {
            character_id: r.character_id.hyphenated().to_string(),
            house: house_key.to_owned(),
            reputation: r.reputation,
            tier: RepTier::from_reputation(r.reputation).as_str().to_owned(),
            points: r.points,
            can_change_this_season: r.changed_season != Some(current_season),
            sorted_at: r.sorted_at,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct HouseCupEntryBody {
    pub house: String,
    pub points: i64,
    pub members: i64,
}

impl From<HouseCupRow> for HouseCupEntryBody {
    fn from(r: HouseCupRow) -> Self {
        let house_key = House::from_u8(r.house as u8)
            .map(|h| h.key())
            .unwrap_or("unknown");
        Self {
            house: house_key.to_owned(),
            points: r.points,
            members: r.members,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct HouseCupBody {
    pub standings: Vec<HouseCupEntryBody>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SocialReportBody {
    pub id: String,
    pub reporter: String,
    pub target_character: String,
    pub reason: u8,
    pub chat_ids: Vec<i64>,
    pub status: u8,
    pub created_at: DateTime<Utc>,
}

impl From<ReportRow> for SocialReportBody {
    fn from(r: ReportRow) -> Self {
        Self {
            id: r.id.hyphenated().to_string(),
            reporter: r.reporter.hyphenated().to_string(),
            target_character: r.target_character.hyphenated().to_string(),
            reason: r.reason as u8,
            chat_ids: r.chat_ids,
            status: r.status as u8,
            created_at: r.created_at,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SocialSanctionBody {
    pub id: String,
    pub user_id: String,
    pub kind: u8,
    pub until: Option<DateTime<Utc>>,
    pub reason: String,
    pub by_admin: String,
    pub created_at: DateTime<Utc>,
}

impl From<SanctionRow> for SocialSanctionBody {
    fn from(r: SanctionRow) -> Self {
        Self {
            id: r.id.hyphenated().to_string(),
            user_id: r.user_id.hyphenated().to_string(),
            kind: r.kind as u8,
            until: r.until,
            reason: r.reason,
            by_admin: r.by_admin.hyphenated().to_string(),
            created_at: r.created_at,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CharacterRefBody {
    pub character_id: String,
    pub name: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SocialMemberBody {
    pub character_id: String,
    pub name: String,
    pub level: u8,
    pub online: bool,
    pub slot: u8,
    /// The class key (`warden`, ...); empty when unknown.
    pub class: String,
    /// The zone of the member's last save; empty when unknown.
    pub zone_key: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SocialPartyBody {
    pub id: String,
    pub leader: String,
    pub kind: u8,
    pub loot_rule: u8,
    pub version: i32,
    pub members: Vec<SocialMemberBody>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SocialGuildBody {
    pub id: String,
    pub name: String,
    pub tag: String,
    pub house: Option<String>,
    pub leader: String,
    pub member_count: u32,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SocialInviteBody {
    pub id: String,
    /// `party` or `guild`: which accept endpoint takes the id.
    pub kind: &'static str,
    pub from_name: String,
    pub guild_name: Option<String>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SocialOverviewBody {
    pub party: Option<SocialPartyBody>,
    pub guild: Option<SocialGuildBody>,
    pub invites: Vec<SocialInviteBody>,
    /// Unclaimed, unexpired mails.
    pub mail: u32,
    /// Friend requests waiting on the character (§11.8).
    pub friend_requests: Vec<FriendRequestBody>,
    /// Friend requests the character sent that still wait.
    pub friend_requests_sent: Vec<FriendRequestBody>,
}

impl From<SocialOverview> for SocialOverviewBody {
    fn from(o: SocialOverview) -> Self {
        let id = |u: uuid::Uuid| u.hyphenated().to_string();
        Self {
            party: o.party.map(|p| SocialPartyBody {
                id: id(p.party.id),
                leader: id(p.party.leader),
                kind: p.party.kind as u8,
                loot_rule: p.party.loot_rule as u8,
                version: p.party.version,
                members: p
                    .members
                    .into_iter()
                    .map(|m| SocialMemberBody {
                        character_id: id(m.character_id),
                        name: m.name,
                        level: m.level as u8,
                        online: m.online,
                        slot: m.slot as u8,
                        class: m.class,
                        zone_key: m.zone_key,
                    })
                    .collect(),
            }),
            guild: o.guild.map(|g| SocialGuildBody {
                id: id(g.id),
                name: g.name,
                tag: g.tag,
                house: g
                    .faction
                    .and_then(|f| House::from_u8(f as u8))
                    .map(|h| h.key().to_string()),
                leader: id(g.leader),
                member_count: u32::try_from(g.member_count).unwrap_or(u32::MAX),
            }),
            invites: o
                .invites
                .into_iter()
                .map(|i| SocialInviteBody {
                    id: id(i.id),
                    kind: match i.kind {
                        SocialInviteKind::Party => "party",
                        SocialInviteKind::Guild => "guild",
                    },
                    from_name: i.from_name,
                    guild_name: i.guild_name,
                    expires_at: i.expires_at,
                })
                .collect(),
            mail: u32::try_from(o.mail).unwrap_or(0),
            friend_requests: o.friend_requests.into_iter().map(Into::into).collect(),
            friend_requests_sent: o.friend_requests_sent.into_iter().map(Into::into).collect(),
        }
    }
}

/// One kept chat line (§11.1). `channel` is the bus name (`zone`, `party`, `guild`, `world`);
/// a `world` line whose `guildTag` is the login marker is a login line and `text` the level.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ChatHistoryLineBody {
    pub channel: String,
    pub from_character: String,
    pub from: String,
    pub guild_tag: String,
    pub text: String,
    /// When it was said, Unix milliseconds.
    pub unix_ms: u64,
}

impl From<HistoryLine> for ChatHistoryLineBody {
    fn from(l: HistoryLine) -> Self {
        Self {
            channel: l.channel,
            from_character: l.from_character,
            from: l.from,
            guild_tag: l.guild_tag,
            text: l.text,
            unix_ms: l.unix_ms,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ChatHistoryBody {
    /// Oldest first.
    pub lines: Vec<ChatHistoryLineBody>,
}

/// One friend (§11.8). `zoneKey` is the zone of the friend's last save (where they are when
/// online).
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FriendBody {
    pub character_id: String,
    pub name: String,
    pub level: u16,
    pub class: String,
    pub zone_key: String,
    pub online: bool,
    pub since: DateTime<Utc>,
}

impl From<FriendView> for FriendBody {
    fn from(f: FriendView) -> Self {
        Self {
            character_id: f.character_id.hyphenated().to_string(),
            name: f.name,
            level: u16::try_from(f.level).unwrap_or(0),
            class: f.class,
            zone_key: f.zone_key,
            online: f.online,
            since: f.since,
        }
    }
}

/// A waiting friend request; `characterId`/`name`/`level` are the other side.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FriendRequestBody {
    pub id: String,
    pub character_id: String,
    pub name: String,
    pub level: u16,
    pub created_at: DateTime<Utc>,
}

impl From<FriendRequestView> for FriendRequestBody {
    fn from(r: FriendRequestView) -> Self {
        Self {
            id: r.id.hyphenated().to_string(),
            character_id: r.character_id.hyphenated().to_string(),
            name: r.name,
            level: u16::try_from(r.level).unwrap_or(0),
            created_at: r.created_at,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FriendListBody {
    /// Online first, then by name.
    pub friends: Vec<FriendBody>,
    /// Requests waiting on the character, oldest first.
    pub incoming: Vec<FriendRequestBody>,
    /// Requests it sent that still wait, oldest first.
    pub outgoing: Vec<FriendRequestBody>,
}

impl From<FriendList> for FriendListBody {
    fn from(l: FriendList) -> Self {
        Self {
            friends: l.friends.into_iter().map(Into::into).collect(),
            incoming: l.incoming.into_iter().map(Into::into).collect(),
            outgoing: l.outgoing.into_iter().map(Into::into).collect(),
        }
    }
}

/// What a sent request did: it waits (`requestId`), or the other side had asked first and the
/// two are friends now (`friends`).
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FriendRequestSentBody {
    pub request_id: Option<String>,
    pub friends: bool,
}
