//! GM commands on one character (§16.4, P31): give by mail, teleport and kick. Each is
//! audited with the admin's reason. A mute is the social module's sanction.

use rb_game_ticket::mmo::{GmTeleportDto, MailKind, OwnerKind};
use rb_kernel_core::{AppError, FieldError};
use rb_mod_social_port::KickNotice;
use serde_json::json;
use uuid::Uuid;

use super::staff::{ENTITY_CHARACTER, Staff};
use super::{CharacterRow, UseCases, uuid_of};
use crate::domain::{CharactersError, GiftItem, gift_items, validate_gift};

/// The longest reason of a GM command.
const REASON_MAX: usize = 500;
/// The farthest coordinate a teleport may name, in metres; the room clamps to its zone.
const COORD_MAX: i32 = 100_000;

fn invalid(field: &str, message: &str) -> AppError {
    AppError::validation([FieldError::new(field, message)])
}

fn check_reason(reason: &str) -> Result<(), AppError> {
    let n = reason.trim().chars().count();
    if n == 0 || n > REASON_MAX {
        return Err(invalid("body.reason", "1 to 500 characters"));
    }
    Ok(())
}

impl UseCases {
    async fn gm_target(&self, id: &str, reason: &str) -> Result<CharacterRow, AppError> {
        check_reason(reason)?;
        let id = uuid_of(id)?;
        self.store
            .get_by_id(self.db.conn(), id)
            .await?
            .ok_or_else(|| CharactersError::NotFound.into())
    }

    /// Gold and plain items by mail (kind `gm`). The mail, its item rows and the audit row
    /// commit together; the node of an online character is told after. The mail id.
    pub async fn gm_give(
        &self,
        staff: &Staff,
        character: &str,
        gold: u64,
        items: &[GiftItem],
        reason: &str,
    ) -> Result<Uuid, AppError> {
        validate_gift(gold, items).map_err(|(field, why)| invalid(field, why))?;
        let row = self.gm_target(character, reason).await?;
        let uids = if items.is_empty() {
            Vec::new()
        } else {
            self.uids.take(items.len()).await?
        };
        let items = gift_items(items, &uids);
        let mut tx = self.db.begin().await?;
        let mail = self.new_mail(row.realm, row.id, MailKind::Gm, gold, "gm");
        let mail_id = mail.id;
        self.store.insert_mail(&mut tx, &mail).await?;
        if !items.is_empty() {
            self.store
                .insert_items(&mut tx, row.realm, OwnerKind::Mail, mail_id, &items)
                .await?;
        }
        let given: Vec<_> = items
            .iter()
            .map(|i| json!({ "uid": i.uid, "base": i.base, "ilvl": i.ilvl }))
            .collect();
        let mut audit = staff.action(
            "character.gm_give",
            ENTITY_CHARACTER,
            &row.id.hyphenated().to_string(),
        );
        audit.target_user_id = Some(row.user_id.hyphenated().to_string());
        audit.after = Some(json!({
            "mail_id": mail_id.hyphenated().to_string(),
            "gold": gold,
            "items": given,
            "reason": reason,
        }));
        self.audit_required(&mut tx, audit).await?;
        self.notify_after_commit(&mut tx, vec![(row.id, mail_id)]);
        tx.commit().await?;
        Ok(mail_id)
    }

    /// Moves an online character inside the zone it is in. At most once: the node that holds
    /// the character gets the command, and a character changing zones just then misses it.
    pub async fn gm_teleport(
        &self,
        staff: &Staff,
        character: &str,
        x: i32,
        z: i32,
        reason: &str,
    ) -> Result<(), AppError> {
        if x.unsigned_abs() > COORD_MAX.unsigned_abs() {
            return Err(invalid("body.x", "out of range"));
        }
        if z.unsigned_abs() > COORD_MAX.unsigned_abs() {
            return Err(invalid("body.z", "out of range"));
        }
        let row = self.gm_target(character, reason).await?;
        if !self.presence.online(row.id).await? {
            return Err(CharactersError::Offline.into());
        }
        let mut tx = self.db.begin().await?;
        let mut audit = staff.action(
            "character.gm_teleport",
            ENTITY_CHARACTER,
            &row.id.hyphenated().to_string(),
        );
        audit.target_user_id = Some(row.user_id.hyphenated().to_string());
        audit.after = Some(json!({ "x": x, "z": z, "reason": reason }));
        self.audit_required(&mut tx, audit).await?;
        tx.commit().await?;
        self.gm_bus.teleport(row.id, &GmTeleportDto { x, z }).await
    }

    /// Closes the character's connection; it may enter again (a ban is a sanction).
    pub async fn gm_kick(
        &self,
        staff: &Staff,
        character: &str,
        reason: &str,
    ) -> Result<(), AppError> {
        let row = self.gm_target(character, reason).await?;
        if !self.presence.online(row.id).await? {
            return Err(CharactersError::Offline.into());
        }
        let id = row.id.hyphenated().to_string();
        let mut tx = self.db.begin().await?;
        let mut audit = staff.action("character.gm_kick", ENTITY_CHARACTER, &id);
        audit.target_user_id = Some(row.user_id.hyphenated().to_string());
        audit.after = Some(json!({ "reason": reason }));
        self.audit_required(&mut tx, audit).await?;
        tx.commit().await?;
        let notice = KickNotice {
            character_id: id,
            reason: reason.to_owned(),
        };
        self.gm_bus.kick(row.id, &notice).await
    }
}
