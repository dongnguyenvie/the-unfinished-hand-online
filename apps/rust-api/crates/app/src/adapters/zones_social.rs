//! `rb_mod_zones` consumes the house cup of `rb_mod_social` (mmo.md §11.4, §15.7).

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rb_kernel_core::AppError;
use rb_kernel_db::Tx;
use rb_mod_social::SocialMembershipProvider;
use rb_mod_zones::app::HouseCup;

pub struct ZonesSocial {
    provider: SocialMembershipProvider,
}

impl ZonesSocial {
    pub fn new() -> Self {
        Self {
            provider: SocialMembershipProvider::new(),
        }
    }
}

impl Default for ZonesSocial {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl HouseCup for ZonesSocial {
    async fn award(
        &self,
        tx: &mut Tx<'_>,
        house: u8,
        points: i64,
        source: &str,
        now: DateTime<Utc>,
    ) -> Result<(), AppError> {
        self.provider
            .award_cup(tx, house, points, source, now)
            .await
    }
}
