//! Academy houses: sorting, house change, reputation, and house cup (§11.4, §20.2).

use rb_kernel_core::AppError;

use super::{CharacterHouseRow, HouseCupRow, UseCases, uuid_of};
use crate::domain::{HOUSE_CHANGE_COST, HOUSE_MIN_LEVEL, House, SocialError};

impl UseCases {
    /// Sorts a character (level >= 10, unsorted) into one of the 3 Studios (Sepia/Graphite/Chalk).
    pub async fn sort_house(
        &self,
        user_id: &str,
        character_id: &str,
        house_key: &str,
    ) -> Result<CharacterHouseRow, AppError> {
        let user = uuid_of(user_id, "user")?;
        let char_id = uuid_of(character_id, "character")?;
        let house = House::parse(house_key)?;

        let mut tx = self.db.begin().await?;
        let Some(ch) = self.chars.find_owned(tx.conn(), char_id, user).await? else {
            return Err(SocialError::NotFound("no such character").into());
        };
        if ch.level < i16::from(HOUSE_MIN_LEVEL) {
            return Err(SocialError::HouseLevelTooLow.into());
        }
        if ch.faction.is_some() || self.store.lock_house(&mut tx, char_id).await?.is_some() {
            return Err(SocialError::HouseAlreadySorted.into());
        }

        let now = self.clock.now();
        let row = self
            .store
            .insert_house(&mut tx, char_id, house.id() as i16, now)
            .await?;
        self.chars
            .set_faction(&mut tx, char_id, Some(house.id() as i16))
            .await?;
        tx.commit().await?;
        Ok(row)
    }

    /// Changes house: once per season, at a gold cost and a reset of house reputation (§11.4).
    pub async fn change_house(
        &self,
        user_id: &str,
        character_id: &str,
        house_key: &str,
    ) -> Result<CharacterHouseRow, AppError> {
        let user = uuid_of(user_id, "user")?;
        let char_id = uuid_of(character_id, "character")?;
        let target = House::parse(house_key)?;
        let target_i16 = target.id() as i16;

        if self.chars.is_online(char_id).await? {
            return Err(SocialError::CharacterOnline.into());
        }

        let mut tx = self.db.begin().await?;
        let Some(_) = self.chars.find_owned(tx.conn(), char_id, user).await? else {
            return Err(SocialError::NotFound("no such character").into());
        };
        let Some(current) = self.store.lock_house(&mut tx, char_id).await? else {
            return Err(SocialError::HouseNotSorted.into());
        };
        if current.house == target_i16 {
            return Err(SocialError::Validation(
                "body.house",
                "character is already in this house",
            )
            .into());
        }

        // Cannot change to a house that conflicts with the character's current guild's declared house.
        if let Some(gid) = self.store.character_guild(tx.conn(), char_id).await?
            && let Some(guild) = self.store.get_guild(tx.conn(), gid).await?
            && let Some(gf) = guild.faction
            && gf != target_i16
        {
            return Err(SocialError::HouseMismatch.into());
        }

        let now = self.clock.now();
        let season = self.store.current_season(tx.conn(), now).await?;
        if current.changed_season == Some(season) {
            return Err(SocialError::HouseChangeCooldown.into());
        }

        if !self
            .chars
            .deduct_gold_offline(&mut tx, char_id, HOUSE_CHANGE_COST)
            .await?
        {
            return Err(SocialError::InsufficientGold.into());
        }

        let row = self
            .store
            .change_house(&mut tx, char_id, target_i16, season, now)
            .await?;
        self.chars
            .set_faction(&mut tx, char_id, Some(target_i16))
            .await?;
        tx.commit().await?;
        Ok(row)
    }

    pub async fn get_character_house(
        &self,
        character_id: &str,
    ) -> Result<(Option<CharacterHouseRow>, i16), AppError> {
        let char_id = uuid_of(character_id, "no such character")?;
        let row = self.store.get_house(self.db.conn(), char_id).await?;
        let season = self
            .store
            .current_season(self.db.conn(), self.clock.now())
            .await?;
        Ok((row, season))
    }

    pub async fn add_house_reputation(
        &self,
        character_id: &str,
        rep_delta: i32,
        points_delta: i64,
    ) -> Result<Option<CharacterHouseRow>, AppError> {
        let char_id = uuid_of(character_id, "no such character")?;
        let mut tx = self.db.begin().await?;
        let row = self
            .store
            .add_house_reputation(&mut tx, char_id, rep_delta, points_delta, self.clock.now())
            .await?;
        tx.commit().await?;
        Ok(row)
    }

    pub async fn house_cup_standings(&self) -> Result<Vec<HouseCupRow>, AppError> {
        let rows = self.store.house_cup_standings(self.db.conn()).await?;
        Ok(rows)
    }
}
