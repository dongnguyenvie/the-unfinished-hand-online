//! `rb_mod_characters` consumes party and guild membership from `rb_mod_social` for zone leases.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rb_kernel_core::AppError;
use rb_kernel_db::{Conn, Tx};
use rb_mod_characters::app::SocialMembership;
use rb_mod_social::SocialMembershipProvider;
use rb_mod_social::port::CharacterSocial;
use uuid::Uuid;

pub struct CharactersSocial {
    provider: SocialMembershipProvider,
}

impl CharactersSocial {
    pub fn new() -> Self {
        Self {
            provider: SocialMembershipProvider::new(),
        }
    }
}

impl Default for CharactersSocial {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SocialMembership for CharactersSocial {
    async fn membership(
        &self,
        conn: Conn<'_>,
        character_id: Uuid,
    ) -> Result<CharacterSocial, AppError> {
        self.provider.membership(conn, character_id).await
    }

    async fn set_reputation(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
        house: u8,
        reputation: i32,
        now: DateTime<Utc>,
    ) -> Result<(), AppError> {
        self.provider
            .set_reputation(tx, character_id, house, reputation, now)
            .await
    }

    async fn add_cup_points(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
        points: u32,
        now: DateTime<Utc>,
    ) -> Result<(), AppError> {
        self.provider
            .add_cup_points(tx, character_id, points, now)
            .await
    }

    async fn close_cup(
        &self,
        tx: &mut Tx<'_>,
        season: u16,
        now: DateTime<Utc>,
    ) -> Result<Option<Vec<Uuid>>, AppError> {
        Ok(self
            .provider
            .close_cup(tx, season, now)
            .await?
            .map(|c| c.members))
    }
}
