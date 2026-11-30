//! What one character's social UI needs in one read (P30): party, guild, pending invites, the
//! waiting friend requests and the unclaimed mail count. The client polls it; nothing here changes state.

use chrono::{DateTime, Utc};
use rb_kernel_core::AppError;
use uuid::Uuid;

use super::{FriendRequestView, PartyRow, UseCases, uuid_of};
use crate::domain::SocialError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartyMemberSummary {
    pub character_id: Uuid,
    pub name: String,
    pub level: i16,
    pub online: bool,
    pub slot: i16,
    /// The class key; empty when the directory does not know it.
    pub class: String,
    /// The zone of the member's last save (the HUD's party frame says "other zone" from it).
    pub zone_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocialParty {
    pub party: PartyRow,
    pub members: Vec<PartyMemberSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocialGuild {
    pub id: Uuid,
    pub name: String,
    pub tag: String,
    pub faction: Option<i16>,
    pub leader: Uuid,
    pub member_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocialInviteKind {
    Party,
    Guild,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InviteSummary {
    pub id: Uuid,
    pub kind: SocialInviteKind,
    pub from_name: String,
    pub guild_name: Option<String>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocialOverview {
    pub party: Option<SocialParty>,
    pub guild: Option<SocialGuild>,
    pub invites: Vec<InviteSummary>,
    pub mail: i64,
    /// Friend requests waiting on the character (§11.8).
    pub friend_requests: Vec<FriendRequestView>,
    /// Friend requests the character sent that still wait.
    pub friend_requests_sent: Vec<FriendRequestView>,
}

impl UseCases {
    /// `GET /v1/mmo/characters/{id}/social`, for the character's owner only.
    pub async fn social_overview(
        &self,
        user_id: &str,
        character_id: &str,
    ) -> Result<SocialOverview, AppError> {
        let user = uuid_of(user_id, "user")?;
        let id = uuid_of(character_id, "no such character")?;
        if self
            .chars
            .find_owned(self.db.conn(), id, user)
            .await?
            .is_none()
        {
            return Err(SocialError::NotFound("no such character").into());
        }
        let now = self.clock.now();
        let party = self.party_of(id).await?;
        let guild = self.guild_of(id).await?;

        let mut invites = Vec::new();
        let waiting = self
            .store
            .pending_party_invites(self.db.conn(), id, now)
            .await?;
        for inv in waiting {
            invites.push(InviteSummary {
                id: inv.id,
                kind: SocialInviteKind::Party,
                from_name: self.name_of(inv.inviter).await?,
                guild_name: None,
                expires_at: inv.expires_at,
            });
        }
        let waiting = self
            .store
            .pending_guild_invites(self.db.conn(), id, now)
            .await?;
        for inv in waiting {
            let guild_name = self
                .store
                .get_guild(self.db.conn(), inv.guild_id)
                .await?
                .map(|g| g.name);
            invites.push(InviteSummary {
                id: inv.id,
                kind: SocialInviteKind::Guild,
                from_name: self.name_of(inv.inviter).await?,
                guild_name,
                expires_at: inv.expires_at,
            });
        }

        let mail = self.chars.unclaimed_mail(self.db.conn(), id).await?;
        let (friend_requests, friend_requests_sent) = self.friend_requests_of(id).await?;
        Ok(SocialOverview {
            party,
            guild,
            invites,
            mail,
            friend_requests,
            friend_requests_sent,
        })
    }

    /// `GET /v1/mmo/social/lookup`: the id behind a character name, for whispers.
    pub async fn lookup_character(&self, name: &str) -> Result<(Uuid, String), AppError> {
        self.chars
            .find_by_name(self.db.conn(), name)
            .await?
            .map(|c| (c.id, c.name))
            .ok_or_else(|| SocialError::NotFound("no such character").into())
    }

    async fn name_of(&self, id: Uuid) -> Result<String, AppError> {
        Ok(self
            .chars
            .find_by_id(self.db.conn(), id)
            .await?
            .map(|c| c.name)
            .unwrap_or_default())
    }

    async fn party_of(&self, id: Uuid) -> Result<Option<SocialParty>, AppError> {
        let Some(pid) = self.store.character_party(self.db.conn(), id).await? else {
            return Ok(None);
        };
        let Some(party) = self.store.get_party(self.db.conn(), pid).await? else {
            return Ok(None);
        };
        let rows = self.store.list_party_members(self.db.conn(), pid).await?;
        // One read for the names, levels, classes and zones (the HUD frame polls this).
        let ids: Vec<Uuid> = rows.iter().map(|m| m.character_id).collect();
        let cards = self.chars.cards(self.db.conn(), &ids).await?;
        let mut members = Vec::with_capacity(rows.len());
        for m in rows {
            let Some(c) = cards.iter().find(|c| c.id == m.character_id) else {
                continue;
            };
            members.push(PartyMemberSummary {
                character_id: c.id,
                name: c.name.clone(),
                level: c.level,
                online: self.chars.is_online(c.id).await?,
                slot: m.slot,
                class: c.class.clone(),
                zone_key: c.zone_key.clone(),
            });
        }
        Ok(Some(SocialParty { party, members }))
    }

    async fn guild_of(&self, id: Uuid) -> Result<Option<SocialGuild>, AppError> {
        let Some(gid) = self.store.character_guild(self.db.conn(), id).await? else {
            return Ok(None);
        };
        let Some(g) = self.store.get_guild(self.db.conn(), gid).await? else {
            return Ok(None);
        };
        let members = self.store.list_guild_members(self.db.conn(), gid).await?;
        Ok(Some(SocialGuild {
            id: g.id,
            name: g.name,
            tag: g.tag,
            faction: g.faction,
            leader: g.leader,
            member_count: members.len(),
        }))
    }
}
