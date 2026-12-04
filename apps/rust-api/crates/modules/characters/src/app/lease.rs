//! The lease at zone entry (§4.3 steps 1, 3 and 4; M7, M18): lock the character, apply the
//! handoff save when it is newer than the last applied one, bump the epoch and build the
//! [`CharacterDto`] the node loads. `rb_mod_zones` (P9) calls it inside its `/enter` and
//! `/transfer` transaction, then writes `mmo:char:<id>:<epoch>` and mints the ticket.

use rb_game_ticket::mmo::{CharacterDto, CharacterSaveDto, QuestState};
use rb_kernel_core::AppError;
use rb_kernel_db::{Conn, Tx};
use uuid::Uuid;

use super::{CharacterRow, SaveOutcome, UseCases};
use crate::domain::{CharactersError, ETERNAL_REALM};

/// A lease: the record for the node and what happened to the handoff save.
#[derive(Debug, Clone)]
pub struct Leased {
    pub character: CharacterDto,
    /// `None` when there was no handoff record for this character.
    pub handoff: Option<SaveOutcome>,
}

impl UseCases {
    /// Tops up the spare item uid blocks of the game nodes (§8.6); not part of any transaction.
    pub async fn supply_uid_spares(&self) -> Result<(), AppError> {
        self.uids.supply_spares().await
    }

    /// The block of the room of `instance` (§8.6); not part of any transaction.
    pub async fn supply_room_uids(&self, instance: Uuid) -> Result<(), AppError> {
        self.uids.supply_room(instance).await
    }

    /// The lease in `tx` (the caller commits).
    pub async fn lease(
        &self,
        tx: &mut Tx<'_>,
        user: Uuid,
        id: Uuid,
        handoff: Option<&CharacterSaveDto>,
    ) -> Result<Leased, AppError> {
        let Some(row) = self.store.lock(tx, id, user).await? else {
            return Err(CharactersError::NotFound.into());
        };
        if row.realm != ETERNAL_REALM {
            // A season past its end takes no one in (§14.5, P26): its characters wait for
            // `season.merge`, which needs them out of the world.
            let season = self.store.season(tx.conn(), row.realm).await?;
            let now = self.clock.now();
            if season.is_some_and(|s| s.ends_at <= now || s.merged_at.is_some()) {
                return Err(CharactersError::SeasonEnded.into());
            }
        }
        let handoff = match handoff.filter(|h| h.character_id == row.id.hyphenated().to_string()) {
            Some(h) if h.epoch == row.lease_epoch && h.seq > row.save_seq => {
                let out = self.apply_in(tx, h).await?;
                self.count(h, &out);
                if out == SaveOutcome::Waiting {
                    // An earlier save of this lease is still queued: bumping the epoch now
                    // would void it (a trade, and the partner's side with it; or market
                    // ops and claims this handoff already shows). The client retries
                    // `/enter`; the handoff record expires after `HAND_TTL_S` if that save
                    // never lands (a crash before it was queued), and then the character
                    // loads as it was before it.
                    return Err(CharactersError::SavePending.into());
                }
                Some(out)
            }
            Some(_) => Some(SaveOutcome::Stale),
            None => None,
        };
        let epoch = self.store.bump_epoch(tx, id).await?;
        let row = self
            .store
            .get(tx.conn(), id, user)
            .await?
            .ok_or(CharactersError::NotFound)?;
        let character = self.character_dto(tx.conn(), &row, epoch).await?;
        // The row's copy of the house may have been erased (a save of a server that still wrote
        // it, during a release): the one `rb_mod_social` owns wins.
        if character.state.faction != row.state.faction {
            let house = character.state.faction.map(i16::from);
            self.store.set_faction(tx, id, house).await?;
        }
        Ok(Leased { character, handoff })
    }

    /// [`Self::lease`] in its own transaction.
    pub async fn lease_alone(
        &self,
        user: Uuid,
        id: Uuid,
        handoff: Option<&CharacterSaveDto>,
    ) -> Result<Leased, AppError> {
        let mut tx = self.db.begin().await?;
        let out = self.lease(&mut tx, user, id, handoff).await?;
        tx.commit().await?;
        Ok(out)
    }

    async fn character_dto(
        &self,
        mut conn: Conn<'_>,
        row: &CharacterRow,
        epoch: u64,
    ) -> Result<CharacterDto, AppError> {
        let items = self.store.items_of(reborrow(&mut conn), row.id).await?;
        let stash = self
            .store
            .stash_of(reborrow(&mut conn), row.user_id, row.realm)
            .await?;
        let all = self.store.quests_of(reborrow(&mut conn), row.id).await?;
        let mail = self.store.open_mail(reborrow(&mut conn), row.id).await?;
        let vendettas = self.store.vendettas_of(reborrow(&mut conn), row.id).await?;
        let done_quests = all
            .iter()
            .filter(|q| q.state == QuestState::Done)
            .map(|q| q.quest.clone())
            .collect();
        let quests = all
            .into_iter()
            .filter(|q| q.state != QuestState::Done || q.available_unix_ms.is_some())
            .collect();
        let account_max_level = self
            .store
            .max_level(reborrow(&mut conn), row.user_id, row.realm)
            .await?;
        let social = self.social.membership(reborrow(&mut conn), row.id).await?;
        let market_open = self
            .store
            .open_listings(reborrow(&mut conn), row.id)
            .await?;
        let mut state = row.state.clone();
        state.faction = social.house.or(state.faction);
        Ok(CharacterDto {
            character_id: row.id.hyphenated().to_string(),
            user_id: row.user_id.hyphenated().to_string(),
            name: row.name.clone(),
            class: row.class.clone(),
            look: row.look.clone(),
            realm: row.realm,
            account_max_level,
            lease_epoch: epoch,
            state,
            items,
            stash,
            quests,
            done_quests,
            vendettas,
            party_id: social.party_id,
            guild_id: social.guild_id,
            guild_house: social.guild_house,
            reputation: social.reputation,
            guild_rank: social.guild_rank,
            mail,
            market_open,
            entry: None,
            announce_login: false,
            wanderer: row.wanderer,
            // The column comes with the Scrapers' setup (§11.9).
            scraper: false,
        })
    }
}

/// A shorter borrow of the same connection.
fn reborrow<'a>(conn: &'a mut Conn<'_>) -> Conn<'a> {
    match conn {
        Conn::Pool(p) => Conn::Pool(p),
        Conn::Tx(c) => Conn::Tx(c),
    }
}
