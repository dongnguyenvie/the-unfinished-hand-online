//! `rb_mod_zones` consumes the zone-entry lease of `rb_mod_characters` (mmo.md §4.3, M18).

use std::sync::Arc;

use async_trait::async_trait;
use rb_kernel_core::AppError;
use rb_kernel_db::Tx;
use rb_kernel_platform::Deps;
use rb_mod_characters::CharactersProvider;
use rb_mod_characters::app::SaveOutcome;
use rb_mod_zones::app::{CharacterLeases, CharacterSaveDto, Lease};
use uuid::Uuid;

use super::{CharactersAdmin, CharactersSocial};

pub struct ZonesCharacters {
    provider: CharactersProvider,
}

impl ZonesCharacters {
    pub fn new(deps: &Deps) -> Self {
        Self {
            provider: CharactersProvider::with_social(
                deps,
                Arc::new(CharactersSocial::new()),
                Arc::new(CharactersAdmin::new(deps)),
            ),
        }
    }
}

#[async_trait]
impl CharacterLeases for ZonesCharacters {
    async fn supply_uid_spares(&self) -> Result<(), AppError> {
        self.provider.cases.supply_uid_spares().await
    }

    async fn supply_room_uids(&self, instance: Uuid) -> Result<(), AppError> {
        self.provider.cases.supply_room_uids(instance).await
    }

    async fn lease(
        &self,
        tx: &mut Tx<'_>,
        user: Uuid,
        id: Uuid,
        handoff: Option<&CharacterSaveDto>,
    ) -> Result<Lease, AppError> {
        let l = self.provider.cases.lease(tx, user, id, handoff).await?;
        if let Some(SaveOutcome::Rejected(why)) = &l.handoff {
            tracing::warn!(character = %id, ?why, "handoff save rejected at enter");
        }
        Ok(Lease {
            character: l.character,
            handoff_applied: matches!(l.handoff, Some(SaveOutcome::Applied)),
        })
    }
}
