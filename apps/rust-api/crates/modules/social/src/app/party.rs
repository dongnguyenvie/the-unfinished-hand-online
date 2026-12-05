//! Party and raid use cases (§11.2).

use chrono::Duration;
use rb_kernel_core::AppError;
use rb_kernel_db::Tx;
use rb_mod_social_port::{PartyChanged, PartyInviteNotice, PartyMemberRef};
use uuid::Uuid;

use super::{PartyMemberRow, PartyRow, UseCases, uuid_of};
use crate::domain::{INVITE_TTL_SECS, LootRule, PartyKind, SocialError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartyDetails {
    pub party: PartyRow,
    pub members: Vec<PartyMemberRow>,
}

fn to_changed(party: &PartyRow, members: &[PartyMemberRow]) -> PartyChanged {
    PartyChanged {
        id: party.id.hyphenated().to_string(),
        version: party.version,
        kind: party.kind as u8,
        loot_rule: party.loot_rule as u8,
        leader: party.leader.hyphenated().to_string(),
        members: members
            .iter()
            .map(|m| PartyMemberRef {
                character_id: m.character_id.hyphenated().to_string(),
                slot: m.slot as u8,
            })
            .collect(),
    }
}

impl UseCases {
    pub async fn create_party(
        &self,
        user_id: &str,
        character_id: &str,
        kind: u8,
        loot_rule: u8,
    ) -> Result<PartyDetails, AppError> {
        let user = uuid_of(user_id, "user")?;
        let char_id = uuid_of(character_id, "character")?;
        let kind = PartyKind::from_u8(kind)?;
        let loot_rule = LootRule::from_u8(loot_rule)?;

        let mut tx = self.db.begin().await?;
        let Some(_) = self.chars.find_owned(tx.conn(), char_id, user).await? else {
            return Err(SocialError::NotFound("no such character").into());
        };
        if self
            .store
            .character_party(tx.conn(), char_id)
            .await?
            .is_some()
        {
            return Err(SocialError::AlreadyInParty.into());
        }

        let now = self.clock.now();
        let party = PartyRow {
            id: Uuid::now_v7(),
            leader: char_id,
            kind: kind as i16,
            loot_rule: loot_rule as i16,
            version: 1,
            created_at: now,
        };
        self.store.insert_party(&mut tx, &party).await?;
        self.store
            .insert_party_member(&mut tx, party.id, char_id, 0)
            .await?;
        let members = self.store.list_party_members(tx.conn(), party.id).await?;
        tx.commit().await?;

        let changed = to_changed(&party, &members);
        self.publish_or_warn(
            "party_changed",
            &changed.id,
            None,
            self.bus.publish_party(&changed).await,
        );
        Ok(PartyDetails { party, members })
    }

    pub async fn get_party(&self, party_id: &str) -> Result<PartyDetails, AppError> {
        let pid = uuid_of(party_id, "no such party")?;
        let Some(party) = self.store.get_party(self.db.conn(), pid).await? else {
            return Err(SocialError::NotFound("no such party").into());
        };
        let members = self.store.list_party_members(self.db.conn(), pid).await?;
        Ok(PartyDetails { party, members })
    }

    pub async fn invite_to_party(
        &self,
        user_id: &str,
        party_id: &str,
        inviter_char_id: &str,
        target_name: &str,
    ) -> Result<Uuid, AppError> {
        let user = uuid_of(user_id, "user")?;
        let pid = uuid_of(party_id, "no such party")?;
        let inviter_id = uuid_of(inviter_char_id, "character")?;

        let mut tx = self.db.begin().await?;
        let Some(inviter) = self.chars.find_owned(tx.conn(), inviter_id, user).await? else {
            return Err(SocialError::NotFound("no such character").into());
        };
        let Some(party) = self.store.lock_party(&mut tx, pid).await? else {
            return Err(SocialError::NotFound("no such party").into());
        };
        let members = self.store.list_party_members(tx.conn(), pid).await?;
        if !members.iter().any(|m| m.character_id == inviter_id) {
            return Err(SocialError::Forbidden("not a member of this party").into());
        }
        let kind = PartyKind::from_u8(party.kind as u8)?;
        if members.len() >= kind.max_members() {
            return Err(SocialError::PartyFull.into());
        }

        let Some(target) = self.chars.find_by_name(tx.conn(), target_name).await? else {
            return Err(SocialError::NotFound("target character not found").into());
        };
        if self
            .store
            .character_party(tx.conn(), target.id)
            .await?
            .is_some()
        {
            return Err(SocialError::AlreadyInParty.into());
        }
        // M16: realms never meet.
        if target.realm != inviter.realm {
            return Err(SocialError::RealmMismatch.into());
        }

        let now = self.clock.now();
        let invite_id = Uuid::now_v7();
        let inv = super::PartyInviteRow {
            id: invite_id,
            party_id: pid,
            inviter: inviter_id,
            target_character: target.id,
            expires_at: now + Duration::seconds(INVITE_TTL_SECS),
            created_at: now,
        };
        self.store.insert_party_invite(&mut tx, &inv).await?;
        tx.commit().await?;

        let target_id = target.id.hyphenated().to_string();
        let notice = PartyInviteNotice {
            invite_id: invite_id.hyphenated().to_string(),
            party_id: pid.hyphenated().to_string(),
            inviter_id: inviter_id.hyphenated().to_string(),
            inviter_name: inviter.name,
        };
        self.publish_or_warn(
            "party_invite",
            &notice.party_id,
            Some(&target_id),
            self.bus.publish_party_invite(&target_id, &notice).await,
        );
        Ok(invite_id)
    }

    /// The invited character's account turns the invite down: it is deleted, nothing else changes.
    pub async fn decline_party_invite(
        &self,
        user_id: &str,
        invite_id: &str,
    ) -> Result<(), AppError> {
        let user = uuid_of(user_id, "user")?;
        let iid = uuid_of(invite_id, "no such invite")?;
        let mut tx = self.db.begin().await?;
        let Some(inv) = self.store.take_party_invite(&mut tx, iid).await? else {
            return Err(SocialError::NotFound("no such party invite").into());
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

    pub async fn accept_party_invite(
        &self,
        user_id: &str,
        invite_id: &str,
    ) -> Result<PartyDetails, AppError> {
        let user = uuid_of(user_id, "user")?;
        let iid = uuid_of(invite_id, "no such invite")?;

        let mut tx = self.db.begin().await?;
        let Some(inv) = self.store.take_party_invite(&mut tx, iid).await? else {
            return Err(SocialError::NotFound("no such party invite").into());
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
            .character_party(tx.conn(), inv.target_character)
            .await?
            .is_some()
        {
            return Err(SocialError::AlreadyInParty.into());
        }
        let Some(mut party) = self.store.lock_party(&mut tx, inv.party_id).await? else {
            return Err(SocialError::NotFound("no such party").into());
        };
        let members = self.store.list_party_members(tx.conn(), party.id).await?;
        let kind = PartyKind::from_u8(party.kind as u8)?;
        if members.len() >= kind.max_members() {
            return Err(SocialError::PartyFull.into());
        }
        // M16: the party is of one realm (its first member's; a season may have ended since
        // the invite).
        if let Some(first) = members.first() {
            let realm = self.chars.find_by_id(tx.conn(), first.character_id).await?;
            if realm.is_some_and(|c| c.realm != target.realm) {
                return Err(SocialError::RealmMismatch.into());
            }
        }
        let next_slot = (0..kind.max_members() as i16)
            .find(|s| !members.iter().any(|m| m.slot == *s))
            .unwrap_or(members.len() as i16);
        self.store
            .insert_party_member(&mut tx, party.id, inv.target_character, next_slot)
            .await?;
        party.version = self
            .store
            .update_party(&mut tx, party.id, party.leader, party.kind, party.loot_rule)
            .await?;
        let members = self.store.list_party_members(tx.conn(), party.id).await?;
        tx.commit().await?;

        let changed = to_changed(&party, &members);
        self.publish_or_warn(
            "party_changed",
            &changed.id,
            None,
            self.bus.publish_party(&changed).await,
        );
        Ok(PartyDetails { party, members })
    }

    pub async fn leave_party(
        &self,
        user_id: &str,
        party_id: &str,
        character_id: &str,
    ) -> Result<(), AppError> {
        let user = uuid_of(user_id, "user")?;
        let pid = uuid_of(party_id, "no such party")?;
        let char_id = uuid_of(character_id, "character")?;

        let mut tx = self.db.begin().await?;
        let Some(_) = self.chars.find_owned(tx.conn(), char_id, user).await? else {
            return Err(SocialError::NotFound("no such character").into());
        };
        let changed = self.remove_party_member_tx(&mut tx, pid, char_id).await?;
        tx.commit().await?;
        if let Some(msg) = changed {
            self.publish_or_warn(
                "party_changed",
                &msg.id,
                None,
                self.bus.publish_party(&msg).await,
            );
        }
        Ok(())
    }

    pub async fn kick_from_party(
        &self,
        user_id: &str,
        party_id: &str,
        leader_char_id: &str,
        target_char_id: &str,
    ) -> Result<(), AppError> {
        let user = uuid_of(user_id, "user")?;
        let pid = uuid_of(party_id, "no such party")?;
        let leader_id = uuid_of(leader_char_id, "character")?;
        let target_id = uuid_of(target_char_id, "target character")?;

        if leader_id == target_id {
            return Err(
                SocialError::Validation("body.targetCharacterId", "cannot kick yourself").into(),
            );
        }

        let mut tx = self.db.begin().await?;
        let Some(_) = self.chars.find_owned(tx.conn(), leader_id, user).await? else {
            return Err(SocialError::NotFound("no such character").into());
        };
        let Some(party) = self.store.lock_party(&mut tx, pid).await? else {
            return Err(SocialError::NotFound("no such party").into());
        };
        if party.leader != leader_id {
            return Err(SocialError::Forbidden("only the party leader can kick").into());
        }
        let changed = self.remove_party_member_tx(&mut tx, pid, target_id).await?;
        tx.commit().await?;
        if let Some(msg) = changed {
            self.publish_or_warn(
                "party_changed",
                &msg.id,
                None,
                self.bus.publish_party(&msg).await,
            );
        }
        Ok(())
    }

    pub async fn update_party(
        &self,
        user_id: &str,
        party_id: &str,
        leader_char_id: &str,
        new_leader: Option<&str>,
        loot_rule: Option<u8>,
        kind: Option<u8>,
    ) -> Result<PartyDetails, AppError> {
        let user = uuid_of(user_id, "user")?;
        let pid = uuid_of(party_id, "no such party")?;
        let caller_id = uuid_of(leader_char_id, "character")?;

        let mut tx = self.db.begin().await?;
        let Some(_) = self.chars.find_owned(tx.conn(), caller_id, user).await? else {
            return Err(SocialError::NotFound("no such character").into());
        };
        let Some(mut party) = self.store.lock_party(&mut tx, pid).await? else {
            return Err(SocialError::NotFound("no such party").into());
        };
        if party.leader != caller_id {
            return Err(
                SocialError::Forbidden("only the party leader can update the party").into(),
            );
        }
        let members = self.store.list_party_members(tx.conn(), pid).await?;

        if let Some(nl) = new_leader {
            let nl_id = uuid_of(nl, "new leader")?;
            if !members.iter().any(|m| m.character_id == nl_id) {
                return Err(SocialError::NotFound("new leader is not in the party").into());
            }
            party.leader = nl_id;
        }
        if let Some(lr) = loot_rule {
            party.loot_rule = LootRule::from_u8(lr)? as i16;
        }
        if let Some(k) = kind {
            let pk = PartyKind::from_u8(k)?;
            if members.len() > pk.max_members() {
                return Err(SocialError::PartyFull.into());
            }
            party.kind = pk as i16;
        }
        party.version = self
            .store
            .update_party(&mut tx, pid, party.leader, party.kind, party.loot_rule)
            .await?;
        tx.commit().await?;

        let changed = to_changed(&party, &members);
        self.publish_or_warn(
            "party_changed",
            &changed.id,
            None,
            self.bus.publish_party(&changed).await,
        );
        Ok(PartyDetails { party, members })
    }

    pub(crate) async fn remove_party_member_tx(
        &self,
        tx: &mut Tx<'_>,
        party_id: Uuid,
        character_id: Uuid,
    ) -> Result<Option<PartyChanged>, AppError> {
        let Some(mut party) = self.store.lock_party(tx, party_id).await? else {
            return Ok(None);
        };
        if !self
            .store
            .delete_party_member(tx, party_id, character_id)
            .await?
        {
            return Err(SocialError::NotFound("character is not in this party").into());
        }
        let members = self.store.list_party_members(tx.conn(), party_id).await?;
        if members.is_empty() {
            self.store.delete_party(tx, party_id).await?;
            return Ok(Some(PartyChanged {
                id: party.id.hyphenated().to_string(),
                version: party.version + 1,
                kind: party.kind as u8,
                loot_rule: party.loot_rule as u8,
                leader: party.leader.hyphenated().to_string(),
                members: Vec::new(),
            }));
        }
        if party.leader == character_id {
            party.leader = members[0].character_id;
        }
        party.version = self
            .store
            .update_party(tx, party_id, party.leader, party.kind, party.loot_rule)
            .await?;
        Ok(Some(to_changed(&party, &members)))
    }
}
