//! `characters.json` of the account data export (§3): every character (deleted ones too until
//! the purge), its items, quest log and PK history, and the account stash per realm.

use std::collections::BTreeSet;

use rb_kernel_core::AppError;
use serde_json::{Value, json};

use super::{UseCases, uuid_of};

impl UseCases {
    pub async fn export_member(&self, user_id: &str) -> Result<Value, AppError> {
        let user = uuid_of(user_id)?;
        let rows = self.store.all_of(self.db.conn(), user).await?;
        let mut characters = Vec::with_capacity(rows.len());
        let mut realms = BTreeSet::new();
        for r in &rows {
            realms.insert(r.realm);
            let items = self.store.items_of(self.db.conn(), r.id).await?;
            let quests = self.store.quests_of(self.db.conn(), r.id).await?;
            let pk = self.store.pk_history(self.db.conn(), r.id).await?;
            characters.push(json!({
                "id": r.id.hyphenated().to_string(),
                "name": r.name,
                "class": r.class,
                "look": r.look,
                "realm": r.realm,
                "createdAt": r.created_at,
                "deletedAt": r.deleted_at,
                "state": r.state,
                "items": items,
                "quests": quests,
                "pkKills": pk,
            }));
        }
        let mut stash = Vec::with_capacity(realms.len());
        for realm in realms {
            let items = self.store.stash_of(self.db.conn(), user, realm).await?;
            stash.push(json!({ "realm": realm, "items": items }));
        }
        Ok(json!({ "characters": characters, "stash": stash }))
    }
}
