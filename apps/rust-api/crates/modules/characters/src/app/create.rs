//! `POST /v1/mmo/characters`: a new character with its starter kit (§4.1, §20).

use rb_game_ticket::mmo::{LookDto, OwnerKind};
use rb_infra_events::PublisherExt;
use rb_kernel_core::AppError;
use rb_mod_characters_port::{CREATED, CharacterRef};
use uuid::Uuid;

use super::{CharacterRow, NewCharacter, UseCases, uuid_of};
use crate::domain::starter::{class, look_ok, starter_items, starter_state};
use crate::domain::{CharactersError, ETERNAL_REALM, MAX_PER_REALM, name_key, normalize_name};

/// What the member chose.
#[derive(Debug, Clone)]
pub struct CreateCharacter<'a> {
    pub name: &'a str,
    pub class: &'a str,
    pub tunic: &'a str,
    pub hair: &'a str,
    /// Empty for the default face, hair style and no cloak.
    pub face: &'a str,
    pub hair_style: &'a str,
    pub cloak: &'a str,
    /// In the season open now (P26) rather than the eternal realm.
    pub seasonal: bool,
}

/// The advisory lock key of an account's character list: the first 8 bytes of its id.
fn account_lock(user: Uuid) -> i64 {
    let b = user.as_bytes();
    i64::from_be_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
}

impl UseCases {
    pub async fn create(
        &self,
        user_id: &str,
        input: CreateCharacter<'_>,
    ) -> Result<CharacterRow, AppError> {
        let user = uuid_of(user_id)?;
        let name = normalize_name(input.name).map_err(CharactersError::BadName)?;
        let key = name_key(&name);
        let cls = class(input.class);
        #[cfg(feature = "debug-tools")]
        let cls = cls.or_else(|| super::debug_unlock::locked_class(user, input.class));
        let cls = cls.ok_or(CharactersError::UnknownClass)?;
        let optional = |key: &str, kind: &str| key.is_empty() || look_ok(key, kind);
        if !look_ok(input.tunic, "tunic")
            || !look_ok(input.hair, "hair")
            || !optional(input.face, "face")
            || !optional(input.hair_style, "hair_style")
            || !optional(input.cloak, "cloak")
        {
            return Err(CharactersError::UnknownLook.into());
        }
        let look = LookDto {
            tunic: input.tunic.to_owned(),
            hair: input.hair.to_owned(),
            face: input.face.to_owned(),
            hair_style: input.hair_style.to_owned(),
            cloak: input.cloak.to_owned(),
        };
        let state = starter_state(cls);
        // Cyborg begins at the cap (`classes.json` `start_level`).
        #[cfg(feature = "debug-tools")]
        let state = crate::domain::starter::at_start_level(cls, state);
        let uids = self.uids.take(cls.gear.len()).await?;
        let items = starter_items(cls, &uids);
        let id = Uuid::now_v7();

        let mut tx = self.db.begin().await?;
        // One creation per account at a time, so the limit holds under concurrent requests.
        tx.advisory_lock(account_lock(user)).await?;
        let realm = if input.seasonal {
            // The realm of the season running now; none open is a refusal (M16, §14.5). Its
            // row is held until the commit, so the merge cannot close the season without
            // this character, and a season that has been merged is not found.
            let now = self.clock.now();
            match self.store.lock_live_season(&mut tx, now).await? {
                Some(s) => s.id,
                None => return Err(CharactersError::NoSeason.into()),
            }
        } else {
            ETERNAL_REALM
        };
        let live = self.store.count_live(tx.conn(), user, realm).await?;
        if live >= MAX_PER_REALM as i64 {
            return Err(CharactersError::Limit.into());
        }
        let row = NewCharacter {
            id,
            user_id: user,
            name: &name,
            name_key: &key,
            class: cls.id,
            look: &look,
            realm,
            state: &state,
        };
        if let Err(e) = self.store.insert(&mut tx, &row).await {
            return Err(if e.constraint() == Some("characters_name") {
                CharactersError::NameTaken.into()
            } else {
                e.into()
            });
        }
        self.store
            .insert_items(&mut tx, realm, OwnerKind::Character, id, &items)
            .await?;
        self.events
            .publish_json(
                &mut tx,
                CREATED,
                &CharacterRef {
                    character_id: id.hyphenated().to_string(),
                    user_id: user.hyphenated().to_string(),
                    realm,
                },
            )
            .await
            .map_err(AppError::internal)?;
        tx.commit().await?;
        tracing::info!(character_id = %id, class = cls.id, "character_created");
        self.store
            .get(self.db.conn(), id, user)
            .await?
            .ok_or_else(|| CharactersError::NotFound.into())
    }
}
