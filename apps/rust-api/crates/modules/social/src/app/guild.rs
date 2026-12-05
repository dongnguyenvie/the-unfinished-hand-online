//! Guild use cases (§11.3).

use chrono::Duration;
use rb_kernel_core::AppError;
use rb_kernel_db::Tx;
use rb_mod_social_port::{GuildChanged, GuildInviteNotice, GuildMemberRef};
use uuid::Uuid;

use super::{GuildMemberRow, GuildRow, UseCases, uuid_of};
use crate::domain::{
    GuildRank, House, INVITE_TTL_SECS, SocialError, normalize_guild_name, validate_guild_tag,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuildDetails {
    pub guild: GuildRow,
    pub members: Vec<GuildMemberRow>,
}

fn to_changed(guild: &GuildRow, members: &[GuildMemberRow]) -> GuildChanged {
    GuildChanged {
        id: guild.id.hyphenated().to_string(),
        version: guild.version,
        name: guild.name.clone(),
        tag: guild.tag.clone(),
        faction: guild.faction.map(|f| f as u8),
        leader: guild.leader.hyphenated().to_string(),
        members: members
            .iter()
            .map(|m| GuildMemberRef {
                character_id: m.character_id.hyphenated().to_string(),
                rank: m.rank as u8,
            })
            .collect(),
    }
}

impl UseCases {
    pub async fn create_guild(
        &self,
        user_id: &str,
        character_id: &str,
        name: &str,
        tag: &str,
        house: Option<&str>,
    ) -> Result<GuildDetails, AppError> {
        let user = uuid_of(user_id, "user")?;
        let char_id = uuid_of(character_id, "character")?;
        let (display, name_key) = normalize_guild_name(name)?;
        let tag = validate_guild_tag(tag)?;
        let faction = house.map(House::parse).transpose()?.map(|h| h.id() as i16);

        let mut tx = self.db.begin().await?;
        let Some(ch) = self.chars.find_owned(tx.conn(), char_id, user).await? else {
            return Err(SocialError::NotFound("no such character").into());
        };
        if self
            .store
            .character_guild(tx.conn(), char_id)
            .await?
            .is_some()
        {
            return Err(SocialError::AlreadyInGuild.into());
        }
        if let Some(f) = faction
            && ch.faction != Some(f)
        {
            return Err(SocialError::HouseMismatch.into());
        }

        let now = self.clock.now();
        let guild = GuildRow {
            id: Uuid::now_v7(),
            name: display,
            name_key,
            tag,
            faction,
            leader: char_id,
            version: 1,
            created_at: now,
        };
        if let Err(e) = self.store.insert_guild(&mut tx, &guild).await {
            if matches!(
                e,
                rb_kernel_db::DbError::Constraint {
                    kind: rb_kernel_db::ConstraintKind::Unique,
                    ..
                }
            ) {
                return Err(SocialError::GuildNameTaken.into());
            }
            return Err(e.into());
        }
        self.store
            .insert_guild_member(&mut tx, guild.id, char_id, GuildRank::Leader as i16)
            .await?;
        let members = self.store.list_guild_members(tx.conn(), guild.id).await?;
        tx.commit().await?;

        let changed = to_changed(&guild, &members);
        self.publish_or_warn(
            "guild_changed",
            &changed.id,
            None,
            self.bus.publish_guild(&changed).await,
        );
        let target = char_id.hyphenated().to_string();
        self.publish_or_warn(
            "guild_changed_to",
            &changed.id,
            Some(&target),
            self.bus.publish_guild_to(&target, &changed).await,
        );
        Ok(GuildDetails { guild, members })
    }

    pub async fn get_guild(&self, guild_id: &str) -> Result<GuildDetails, AppError> {
        let gid = uuid_of(guild_id, "no such guild")?;
        let Some(guild) = self.store.get_guild(self.db.conn(), gid).await? else {
            return Err(SocialError::NotFound("no such guild").into());
        };
        let members = self.store.list_guild_members(self.db.conn(), gid).await?;
        Ok(GuildDetails { guild, members })
    }

    pub async fn invite_to_guild(
        &self,
        user_id: &str,
        guild_id: &str,
        inviter_char_id: &str,
        target_name: &str,
    ) -> Result<Uuid, AppError> {
        let user = uuid_of(user_id, "user")?;
        let gid = uuid_of(guild_id, "no such guild")?;
        let inviter_id = uuid_of(inviter_char_id, "character")?;

        let mut tx = self.db.begin().await?;
        let Some(inviter) = self.chars.find_owned(tx.conn(), inviter_id, user).await? else {
            return Err(SocialError::NotFound("no such character").into());
        };
        let Some(guild) = self.store.lock_guild(&mut tx, gid).await? else {
            return Err(SocialError::NotFound("no such guild").into());
        };
        let members = self.store.list_guild_members(tx.conn(), gid).await?;
        let Some(inviter_member) = members.iter().find(|m| m.character_id == inviter_id) else {
            return Err(SocialError::Forbidden("not a member of this guild").into());
        };
        if !GuildRank::from_u8(inviter_member.rank as u8)?.can_invite() {
            return Err(SocialError::Forbidden("insufficient guild rank to invite").into());
        }

        let Some(target) = self.chars.find_by_name(tx.conn(), target_name).await? else {
            return Err(SocialError::NotFound("target character not found").into());
        };
        if self
            .store
            .character_guild(tx.conn(), target.id)
            .await?
            .is_some()
        {
            return Err(SocialError::AlreadyInGuild.into());
        }
        if let Some(f) = guild.faction
            && target.faction != Some(f)
        {
            return Err(SocialError::HouseMismatch.into());
        }

        let now = self.clock.now();
        let invite_id = Uuid::now_v7();
        let inv = super::GuildInviteRow {
            id: invite_id,
            guild_id: gid,
            inviter: inviter_id,
            target_character: target.id,
            expires_at: now + Duration::seconds(INVITE_TTL_SECS),
            created_at: now,
        };
        self.store.insert_guild_invite(&mut tx, &inv).await?;
        tx.commit().await?;

        let target_id = target.id.hyphenated().to_string();
        let notice = GuildInviteNotice {
            invite_id: invite_id.hyphenated().to_string(),
            guild_id: gid.hyphenated().to_string(),
            guild_name: guild.name,
            inviter_id: inviter_id.hyphenated().to_string(),
            inviter_name: inviter.name,
        };
        self.publish_or_warn(
            "guild_invite",
            &notice.guild_id,
            Some(&target_id),
            self.bus.publish_guild_invite(&target_id, &notice).await,
        );
        Ok(invite_id)
    }

    /// The invited character's account turns the invite down: it is deleted, nothing else changes.
    pub async fn decline_guild_invite(
        &self,
        user_id: &str,
        invite_id: &str,
    ) -> Result<(), AppError> {
        let user = uuid_of(user_id, "user")?;
        let iid = uuid_of(invite_id, "no such invite")?;
        let mut tx = self.db.begin().await?;
        let Some(inv) = self.store.take_guild_invite(&mut tx, iid).await? else {
            return Err(SocialError::NotFound("no such guild invite").into());
        };
        if self
            .chars
            .find_owned(tx.conn(), inv.target_character, user)
            .await?
            .is_none()
        {
            // Dropping the transaction keeps the invite.
            return Err(SocialError::Forbidden("invite belongs to another account").into());
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn accept_guild_invite(
        &self,
        user_id: &str,
        invite_id: &str,
    ) -> Result<GuildDetails, AppError> {
        let user = uuid_of(user_id, "user")?;
        let iid = uuid_of(invite_id, "no such invite")?;

        let mut tx = self.db.begin().await?;
        let Some(inv) = self.store.take_guild_invite(&mut tx, iid).await? else {
            return Err(SocialError::NotFound("no such guild invite").into());
        };
        if self.clock.now() > inv.expires_at {
            return Err(SocialError::InviteExpired.into());
        }
        let Some(target) = self
            .chars
            .find_owned(tx.conn(), inv.target_character, user)
            .await?
        else {
            return Err(SocialError::Forbidden("invite belongs to another account").into());
        };
        if self
            .store
            .character_guild(tx.conn(), inv.target_character)
            .await?
            .is_some()
        {
            return Err(SocialError::AlreadyInGuild.into());
        }
        let Some(mut guild) = self.store.lock_guild(&mut tx, inv.guild_id).await? else {
            return Err(SocialError::NotFound("no such guild").into());
        };
        if let Some(f) = guild.faction
            && target.faction != Some(f)
        {
            return Err(SocialError::HouseMismatch.into());
        }

        self.store
            .insert_guild_member(
                &mut tx,
                guild.id,
                inv.target_character,
                GuildRank::Recruit as i16,
            )
            .await?;
        guild.version = self
            .store
            .update_guild(&mut tx, guild.id, guild.leader, guild.faction)
            .await?;
        let members = self.store.list_guild_members(tx.conn(), guild.id).await?;
        tx.commit().await?;

        let changed = to_changed(&guild, &members);
        self.publish_or_warn(
            "guild_changed",
            &changed.id,
            None,
            self.bus.publish_guild(&changed).await,
        );
        let target = inv.target_character.hyphenated().to_string();
        self.publish_or_warn(
            "guild_changed_to",
            &changed.id,
            Some(&target),
            self.bus.publish_guild_to(&target, &changed).await,
        );
        Ok(GuildDetails { guild, members })
    }

    pub async fn leave_guild(
        &self,
        user_id: &str,
        guild_id: &str,
        character_id: &str,
    ) -> Result<(), AppError> {
        let user = uuid_of(user_id, "user")?;
        let gid = uuid_of(guild_id, "no such guild")?;
        let char_id = uuid_of(character_id, "character")?;

        let mut tx = self.db.begin().await?;
        let Some(_) = self.chars.find_owned(tx.conn(), char_id, user).await? else {
            return Err(SocialError::NotFound("no such character").into());
        };
        let changed = self.remove_guild_member_tx(&mut tx, gid, char_id).await?;
        tx.commit().await?;
        if let Some(msg) = changed {
            self.publish_or_warn(
                "guild_changed",
                &msg.id,
                None,
                self.bus.publish_guild(&msg).await,
            );
        }
        Ok(())
    }

    pub async fn kick_from_guild(
        &self,
        user_id: &str,
        guild_id: &str,
        caller_char_id: &str,
        target_char_id: &str,
    ) -> Result<(), AppError> {
        let user = uuid_of(user_id, "user")?;
        let gid = uuid_of(guild_id, "no such guild")?;
        let caller_id = uuid_of(caller_char_id, "character")?;
        let target_id = uuid_of(target_char_id, "target character")?;

        let mut tx = self.db.begin().await?;
        let Some(_) = self.chars.find_owned(tx.conn(), caller_id, user).await? else {
            return Err(SocialError::NotFound("no such character").into());
        };
        let Some(_) = self.store.lock_guild(&mut tx, gid).await? else {
            return Err(SocialError::NotFound("no such guild").into());
        };
        let members = self.store.list_guild_members(tx.conn(), gid).await?;
        let Some(caller_m) = members.iter().find(|m| m.character_id == caller_id) else {
            return Err(SocialError::Forbidden("not a member of this guild").into());
        };
        let Some(target_m) = members.iter().find(|m| m.character_id == target_id) else {
            return Err(SocialError::NotFound("target is not in this guild").into());
        };
        let caller_rank = GuildRank::from_u8(caller_m.rank as u8)?;
        let target_rank = GuildRank::from_u8(target_m.rank as u8)?;
        if !caller_rank.can_kick(target_rank) {
            return Err(SocialError::Forbidden("insufficient guild rank to kick").into());
        }
        let changed = self.remove_guild_member_tx(&mut tx, gid, target_id).await?;
        tx.commit().await?;
        if let Some(msg) = changed {
            self.publish_or_warn(
                "guild_changed",
                &msg.id,
                None,
                self.bus.publish_guild(&msg).await,
            );
        }
        Ok(())
    }

    pub async fn update_guild(
        &self,
        user_id: &str,
        guild_id: &str,
        caller_char_id: &str,
        new_leader: Option<&str>,
        house: Option<&str>,
    ) -> Result<GuildDetails, AppError> {
        let user = uuid_of(user_id, "user")?;
        let gid = uuid_of(guild_id, "no such guild")?;
        let caller_id = uuid_of(caller_char_id, "character")?;
        let new_faction = house.map(House::parse).transpose()?.map(|h| h.id() as i16);

        let mut tx = self.db.begin().await?;
        let Some(_) = self.chars.find_owned(tx.conn(), caller_id, user).await? else {
            return Err(SocialError::NotFound("no such character").into());
        };
        let Some(mut guild) = self.store.lock_guild(&mut tx, gid).await? else {
            return Err(SocialError::NotFound("no such guild").into());
        };
        if guild.leader != caller_id {
            return Err(
                SocialError::Forbidden("only the guild leader can update the guild").into(),
            );
        }
        let members = self.store.list_guild_members(tx.conn(), gid).await?;

        if let Some(f) = new_faction {
            for m in &members {
                let ch = self.chars.find_by_id(tx.conn(), m.character_id).await?;
                if ch.and_then(|c| c.faction) != Some(f) {
                    return Err(SocialError::HouseMismatch.into());
                }
            }
            guild.faction = Some(f);
        }
        if let Some(nl) = new_leader {
            let nl_id = uuid_of(nl, "new leader")?;
            if !members.iter().any(|m| m.character_id == nl_id) {
                return Err(SocialError::NotFound("new leader is not in the guild").into());
            }
            if nl_id != guild.leader {
                self.store
                    .update_guild_member_rank(&mut tx, gid, guild.leader, GuildRank::Officer as i16)
                    .await?;
                self.store
                    .update_guild_member_rank(&mut tx, gid, nl_id, GuildRank::Leader as i16)
                    .await?;
                guild.leader = nl_id;
            }
        }
        guild.version = self
            .store
            .update_guild(&mut tx, gid, guild.leader, guild.faction)
            .await?;
        let members = self.store.list_guild_members(tx.conn(), gid).await?;
        tx.commit().await?;

        let changed = to_changed(&guild, &members);
        self.publish_or_warn(
            "guild_changed",
            &changed.id,
            None,
            self.bus.publish_guild(&changed).await,
        );
        Ok(GuildDetails { guild, members })
    }

    pub async fn set_guild_rank(
        &self,
        user_id: &str,
        guild_id: &str,
        caller_char_id: &str,
        target_char_id: &str,
        rank: u8,
    ) -> Result<GuildDetails, AppError> {
        let user = uuid_of(user_id, "user")?;
        let gid = uuid_of(guild_id, "no such guild")?;
        let caller_id = uuid_of(caller_char_id, "character")?;
        let target_id = uuid_of(target_char_id, "target character")?;
        let new_rank = GuildRank::from_u8(rank)?;
        if new_rank == GuildRank::Leader {
            return Err(SocialError::Validation(
                "body.rank",
                "use PATCH /guilds/{id} to transfer leadership",
            )
            .into());
        }

        let mut tx = self.db.begin().await?;
        let Some(_) = self.chars.find_owned(tx.conn(), caller_id, user).await? else {
            return Err(SocialError::NotFound("no such character").into());
        };
        let Some(mut guild) = self.store.lock_guild(&mut tx, gid).await? else {
            return Err(SocialError::NotFound("no such guild").into());
        };
        if guild.leader != caller_id {
            return Err(SocialError::Forbidden("only the guild leader can change ranks").into());
        }
        if target_id == guild.leader {
            return Err(SocialError::Forbidden("cannot demote the guild leader").into());
        }
        if !self
            .store
            .update_guild_member_rank(&mut tx, gid, target_id, new_rank as i16)
            .await?
        {
            return Err(SocialError::NotFound("target is not in this guild").into());
        }
        guild.version = self
            .store
            .update_guild(&mut tx, gid, guild.leader, guild.faction)
            .await?;
        let members = self.store.list_guild_members(tx.conn(), gid).await?;
        tx.commit().await?;

        let changed = to_changed(&guild, &members);
        self.publish_or_warn(
            "guild_changed",
            &changed.id,
            None,
            self.bus.publish_guild(&changed).await,
        );
        Ok(GuildDetails { guild, members })
    }

    pub(crate) async fn remove_guild_member_tx(
        &self,
        tx: &mut Tx<'_>,
        guild_id: Uuid,
        character_id: Uuid,
    ) -> Result<Option<GuildChanged>, AppError> {
        let Some(mut guild) = self.store.lock_guild(tx, guild_id).await? else {
            return Ok(None);
        };
        if !self
            .store
            .delete_guild_member(tx, guild_id, character_id)
            .await?
        {
            return Err(SocialError::NotFound("character is not in this guild").into());
        }
        let members = self.store.list_guild_members(tx.conn(), guild_id).await?;
        if members.is_empty() {
            self.store.delete_guild(tx, guild_id).await?;
            return Ok(Some(GuildChanged {
                id: guild.id.hyphenated().to_string(),
                version: guild.version + 1,
                name: guild.name,
                tag: guild.tag,
                faction: guild.faction.map(|f| f as u8),
                leader: guild.leader.hyphenated().to_string(),
                members: Vec::new(),
            }));
        }
        if guild.leader == character_id {
            // Promote the highest-ranking remaining member.
            let next_leader = members
                .iter()
                .min_by_key(|m| (m.rank, m.joined_at))
                .map(|m| m.character_id)
                .unwrap_or(members[0].character_id);
            self.store
                .update_guild_member_rank(tx, guild_id, next_leader, GuildRank::Leader as i16)
                .await?;
            guild.leader = next_leader;
        }
        guild.version = self
            .store
            .update_guild(tx, guild_id, guild.leader, guild.faction)
            .await?;
        let members = self.store.list_guild_members(tx.conn(), guild_id).await?;
        Ok(Some(to_changed(&guild, &members)))
    }
}
