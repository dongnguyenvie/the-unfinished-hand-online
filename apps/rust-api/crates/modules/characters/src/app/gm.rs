//! GM commands on one character (§16.4, P31): give by mail, teleport and kick; and, on a character
//! that is not in the world, set its level and its saved zone (playtest follow-up). Each is
//! audited with the admin's reason. A mute is the social module's sanction.

use rb_game_ticket::mmo::{CharacterStateDto, GmTeleportDto, MailKind, OwnerKind, ZoneKey};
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
/// Metres across one overworld zone (`ZONE_SIZE` of the sim).
const ZONE_SPAN: i32 = 1024;
/// The level cap (`validate_save`: 1 to 99).
const LEVEL_MAX: u16 = 99;
/// Stat points a level gives (§13.3).
const POINTS_PER_LEVEL: u16 = 5;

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

    /// Gold and plain items by mail (kind `gm`), in the realm the character is in when they
    /// are written. The mail, its item rows and the audit row commit together; the node of an
    /// online character is told after. The mail id.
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
        // A season merge may have moved the character since it was looked up. Under its row
        // lock either this gift commits first and the merge moves it, or the merge did and
        // the gift follows (§14.5).
        let realm = self
            .store
            .lock_lease(&mut tx, row.id)
            .await?
            .ok_or(CharactersError::NotFound)?
            .realm;
        let mail = self.new_mail(realm, row.id, MailKind::Gm, gold, "gm");
        let mail_id = mail.id;
        self.store.insert_mail(&mut tx, &mail).await?;
        if !items.is_empty() {
            self.store
                .insert_items(&mut tx, realm, OwnerKind::Mail, mail_id, &items)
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

    /// Sets the saved level of a character that is not in the world: xp restarts at 0 and a
    /// raise gives the stat points of the new levels. Its next entry loads it.
    pub async fn gm_set_level(
        &self,
        staff: &Staff,
        character: &str,
        level: u16,
        reason: &str,
    ) -> Result<(), AppError> {
        if !(1..=LEVEL_MAX).contains(&level) {
            return Err(invalid("body.level", "1 to 99"));
        }
        let row = self.gm_target(character, reason).await?;
        let after = json!({ "level": level, "reason": reason });
        let change = move |s: &mut CharacterStateDto| {
            let before = json!({ "level": s.level });
            if level > s.level {
                s.stat_points = s
                    .stat_points
                    .saturating_add((level - s.level) * POINTS_PER_LEVEL);
            } else {
                // A lowered level keeps what it can pay for: the points go back to the pool.
                s.attributes.clear();
                s.stat_points = (level - 1) * POINTS_PER_LEVEL;
            }
            s.level = level;
            s.xp = 0;
            before
        };
        self.gm_edit_state(staff, row.id, "character.gm_level", after, change)
            .await
    }

    /// Sets the overworld zone a character that is not in the world enters in, at `(x, z)`
    /// world metres. Dungeons, rifts and the like are not placed this way.
    pub async fn gm_set_zone(
        &self,
        staff: &Staff,
        character: &str,
        zone: &str,
        x: Option<i32>,
        z: Option<i32>,
        reason: &str,
    ) -> Result<(), AppError> {
        let Some(ZoneKey::Overworld { zx, zz }) = ZoneKey::parse(zone) else {
            return Err(invalid("body.zone", "an overworld zone key, ow:<zx>:<zz>"));
        };
        // World metres (a zone is `ZONE_SPAN` wide, centred on `zone * ZONE_SPAN`); the default is the centre.
        let (cx, cz) = (zx.saturating_mul(ZONE_SPAN), zz.saturating_mul(ZONE_SPAN));
        let (x, z) = (x.unwrap_or(cx), z.unwrap_or(cz));
        if x.abs_diff(cx) > ZONE_SPAN as u32 / 2 {
            return Err(invalid("body.x", "outside the zone"));
        }
        if z.abs_diff(cz) > ZONE_SPAN as u32 / 2 {
            return Err(invalid("body.z", "outside the zone"));
        }
        let row = self.gm_target(character, reason).await?;
        let after = json!({ "zone": zone, "x": x, "z": z, "reason": reason });
        let zone = zone.to_owned();
        let change = move |s: &mut CharacterStateDto| {
            let before = json!({ "zone": s.zone_key, "x": s.pos_x, "z": s.pos_z });
            s.zone_key.clone_from(&zone);
            s.pos_x = x as f32;
            s.pos_z = z as f32;
            before
        };
        self.gm_edit_state(staff, row.id, "character.gm_zone", after, change)
            .await
    }

    /// One audited edit of the saved state of a character no node holds: under the lease's row
    /// lock, with the audit row in the same transaction. `change` returns what the row held.
    ///
    /// The edit takes no save seq. A node clears presence before the queue has applied its
    /// leave save, so a save of this epoch may still be on its way: it applies after the edit
    /// and wins (the admin then edits again), where an edit counted as the next save would
    /// make it stale and lose it.
    async fn gm_edit_state(
        &self,
        staff: &Staff,
        id: Uuid,
        action: &str,
        after: serde_json::Value,
        change: impl FnOnce(&mut CharacterStateDto) -> serde_json::Value,
    ) -> Result<(), AppError> {
        if self.presence.online(id).await? {
            return Err(CharactersError::Online.into());
        }
        let mut tx = self.db.begin().await?;
        let lease = self
            .store
            .lock_lease(&mut tx, id)
            .await?
            .ok_or(CharactersError::NotFound)?;
        // Read under the lock: a save may have applied since the request came in.
        let row = self
            .store
            .get_by_id(tx.conn(), id)
            .await?
            .ok_or(CharactersError::NotFound)?;
        let mut state = row.state;
        let before = change(&mut state);
        if !self
            .store
            .write_state(&mut tx, id, lease.lease_epoch, None, &state)
            .await?
        {
            return Err(CharactersError::NotFound.into());
        }
        let mut audit = staff.action(action, ENTITY_CHARACTER, &id.hyphenated().to_string());
        audit.target_user_id = Some(row.user_id.hyphenated().to_string());
        audit.before = Some(before);
        audit.after = Some(after);
        self.audit_required(&mut tx, audit).await?;
        tx.commit().await?;
        Ok(())
    }
}
