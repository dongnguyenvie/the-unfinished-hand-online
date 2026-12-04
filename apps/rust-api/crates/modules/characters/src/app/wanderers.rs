//! The wanderers service's character calls (issue 116, docs/decisions.md): where real players
//! are, a wanderer's setup before it enters, and the reset of its account. The routes are
//! internal (`WANDERERS_KEY`); setup and reset also need the wanderer account's own session, so a
//! leaked key alone changes no player's character.

use rb_game_ticket::mmo::{FILL_AT_LOAD, OwnerKind, ZoneKey};
use rb_infra_events::PublisherExt;
use rb_kernel_core::{AppError, FieldError};
use rb_mod_characters_port::{CharacterRef, DELETED};

use super::{UseCases, uuid_of};
use crate::domain::wanderer::WANDERER_GEAR;
use crate::domain::{CharactersError, WANDERER_LEVEL_MAX, missing_gear, wanderer_items};

/// Metres across one overworld zone (`ZONE_SIZE` of the sim).
const ZONE_SPAN: f32 = 1024.0;
/// Stat points a level gives (§13.3).
const POINTS_PER_LEVEL: u16 = 5;
/// The most players one demand call looks at.
const DEMAND_MAX: i64 = 64;
/// The longest look back of a demand call. A node saves every character every 30 s (600 ticks
/// at 20 Hz) and at entry, so a real player in the world changed its row within the last 30 s.
const WINDOW_MAX_S: u32 = 600;

/// A real player in the world, as the wanderers see it: no id or name.
#[derive(Debug, Clone, PartialEq)]
pub struct WandererDemand {
    pub realm: u16,
    pub level: u16,
    pub zone_key: String,
    pub x: f32,
    pub z: f32,
}

/// Where and at what level a wanderer enters next.
#[derive(Debug, Clone, PartialEq)]
pub struct WandererSetup {
    pub level: u16,
    /// An overworld zone key, `ow:<zx>:<zz>`.
    pub zone_key: String,
    /// World metres, inside the zone.
    pub x: f32,
    pub z: f32,
    /// A Scraper (§11.9): a wanderer of the hostile faction. Off by default, so a later setup
    /// without it makes the character a plain wanderer again.
    pub scraper: bool,
}

fn invalid(field: &str, message: &str) -> AppError {
    AppError::validation([FieldError::new(field, message)])
}

impl UseCases {
    /// `WANDERERS_KEY`, empty when the service is not configured.
    pub fn wanderers_key(&self) -> &str {
        &self.wanderers_key
    }

    /// The real players in the world whose row changed in the last `window_s` seconds.
    pub async fn wanderer_demand(&self, window_s: u32) -> Result<Vec<WandererDemand>, AppError> {
        let window = i64::from(window_s.clamp(1, WINDOW_MAX_S));
        let since = self.clock.now() - chrono::Duration::seconds(window);
        let rows = self
            .store
            .recent_players(self.db.conn(), since, DEMAND_MAX)
            .await?;
        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            if !self.presence.online(r.id).await? {
                continue;
            }
            out.push(WandererDemand {
                realm: r.realm,
                level: r.level,
                zone_key: r.zone_key,
                x: r.pos_x,
                z: r.pos_z,
            });
        }
        Ok(out)
    }

    /// Marks a character of the caller's account as a wanderer and sets where and at what level
    /// it enters, full health, and gear of its level. The lease epoch moves on, so a save of an
    /// earlier session still on its way is refused (§16.2).
    pub async fn wanderer_setup(
        &self,
        user_id: &str,
        character: &str,
        setup: &WandererSetup,
    ) -> Result<(), AppError> {
        let (user, id) = (uuid_of(user_id)?, uuid_of(character)?);
        if !(1..=WANDERER_LEVEL_MAX).contains(&setup.level) {
            return Err(invalid("body.level", "1 to 99"));
        }
        let Some(ZoneKey::Overworld { zx, zz }) = ZoneKey::parse(&setup.zone_key) else {
            return Err(invalid("body.zone", "an overworld zone key, ow:<zx>:<zz>"));
        };
        let (cx, cz) = (zx as f32 * ZONE_SPAN, zz as f32 * ZONE_SPAN);
        let half = ZONE_SPAN / 2.0;
        if !setup.x.is_finite() || (setup.x - cx).abs() > half {
            return Err(invalid("body.x", "outside the zone"));
        }
        if !setup.z.is_finite() || (setup.z - cz).abs() > half {
            return Err(invalid("body.z", "outside the zone"));
        }
        if self.presence.online(id).await? {
            return Err(CharactersError::Online.into());
        }
        // Before the transaction (as a GM gift): the slots in use are only known inside it.
        let uids = self.uids.take(WANDERER_GEAR.len()).await?;
        let mut tx = self.db.begin().await?;
        let Some(row) = self.store.lock(&mut tx, id, user).await? else {
            return Err(CharactersError::NotFound.into());
        };
        self.store.mark_wanderer(&mut tx, id, setup.scraper).await?;
        let epoch = self.store.bump_epoch(&mut tx, id).await?;
        let mut s = row.state;
        let level = setup.level;
        if level > s.level {
            s.stat_points = s
                .stat_points
                .saturating_add((level - s.level) * POINTS_PER_LEVEL);
        } else if level < s.level {
            s.attributes.clear();
            s.stat_points = (level - 1) * POINTS_PER_LEVEL;
        }
        if level != s.level {
            s.level = level;
            s.xp = 0;
        }
        s.zone_key.clone_from(&setup.zone_key);
        s.pos_x = setup.x;
        s.pos_z = setup.z;
        s.hp = FILL_AT_LOAD;
        s.resource = FILL_AT_LOAD;
        if !self.store.write_state(&mut tx, id, epoch, None, &s).await? {
            return Err(CharactersError::NotFound.into());
        }
        let used = self.store.level_equipped(&mut tx, id, level).await?;
        let gear = missing_gear(level, &used);
        if !gear.is_empty() {
            let items = wanderer_items(&gear, level, &uids);
            self.store
                .insert_items(&mut tx, row.realm, OwnerKind::Character, id, &items)
                .await?;
        }
        tx.commit().await?;
        tracing::info!(character_id = %id, level, zone = %setup.zone_key, "wanderer_setup");
        Ok(())
    }

    /// Deletes every character of the caller's account and all they own, so the next ones start
    /// with new names (the reset every few days). Refused while one is in the world. The social
    /// module drops their party, guild and friend rows as for any deleted character. How many
    /// live characters went.
    pub async fn wanderer_reset(&self, user_id: &str) -> Result<u64, AppError> {
        let user = uuid_of(user_id)?;
        let live = self.store.list(self.db.conn(), user).await?;
        for c in &live {
            if self.presence.online(c.id).await? {
                return Err(CharactersError::Online.into());
            }
        }
        let mut tx = self.db.begin().await?;
        for c in &live {
            self.events
                .publish_json(
                    &mut tx,
                    DELETED,
                    &CharacterRef {
                        character_id: c.id.hyphenated().to_string(),
                        user_id: user.hyphenated().to_string(),
                        realm: c.realm,
                    },
                )
                .await
                .map_err(AppError::internal)?;
        }
        let out = self.store.purge_user(&mut tx, user).await?;
        tx.commit().await?;
        tracing::info!(
            user_id,
            characters = out.characters,
            items = out.items,
            "wanderer_reset"
        );
        Ok(live.len() as u64)
    }
}
