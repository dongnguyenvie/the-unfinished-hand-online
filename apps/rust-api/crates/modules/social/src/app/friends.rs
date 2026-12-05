//! Friend list use cases (§11.7): requests between characters, the friendships they make and
//! the list one character reads. Only the owner of a character acts on its list.

use std::time::Duration;

use chrono::{DateTime, Utc};
use rb_infra_ratelimit::Rule;
use rb_kernel_core::AppError;
use rb_kernel_db::{ConstraintKind, DbError, Tx};
use rb_mod_social_port::FriendNotice;
use uuid::Uuid;

use super::{CharacterCard, CharacterSummary, FriendRequestRow, UseCases, uuid_of};
use crate::domain::{
    FRIEND_REQUEST_RATE, FRIEND_REQUEST_WINDOW_SECS, FRIEND_REQUESTS_IN_MAX,
    FRIEND_REQUESTS_OUT_MAX, FRIENDS_MAX, FriendNoticeKind, SocialError,
};

/// Who a request goes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendFriendTo {
    Name(String),
    Id(String),
}

/// One friend as the list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendView {
    pub character_id: Uuid,
    pub name: String,
    pub level: i16,
    pub class: String,
    /// The zone of the friend's last save.
    pub zone_key: String,
    pub online: bool,
    pub since: DateTime<Utc>,
}

/// One waiting request: `character_*` is the other side (the sender of an incoming request,
/// the target of an outgoing one).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendRequestView {
    pub id: Uuid,
    pub character_id: Uuid,
    pub name: String,
    pub level: i16,
    pub created_at: DateTime<Utc>,
}

/// A character's friends (online first, then by name) and its waiting requests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendList {
    pub friends: Vec<FriendView>,
    pub incoming: Vec<FriendRequestView>,
    pub outgoing: Vec<FriendRequestView>,
}

/// What a sent request did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FriendSent {
    /// It waits for the other side.
    Requested(Uuid),
    /// The other side had asked us already: we are friends now.
    Friends,
}

fn sorted_names(a: &str, b: &str) -> std::cmp::Ordering {
    a.to_lowercase().cmp(&b.to_lowercase())
}

impl UseCases {
    /// The wait before the character's next request when it sent too many (20 per 10 minutes).
    /// A limiter error lets the request through (fail open).
    async fn friend_request_wait(&self, from: Uuid) -> Option<Duration> {
        let limiter = self.limiter.as_ref()?;
        let key = format!("rl:social.friendRequest:char:{}", from.hyphenated());
        let rule = Rule {
            limit: FRIEND_REQUEST_RATE,
            window: Duration::from_secs(FRIEND_REQUEST_WINDOW_SECS),
        };
        match limiter.allow(&key, rule).await {
            Ok(o) if !o.allowed => Some(o.retry_after),
            Ok(_) => None,
            Err(e) => {
                tracing::warn!(error = %e, "social: friend request rate limit skipped");
                None
            }
        }
    }

    /// Both lists have room for one more friend.
    async fn check_friend_room(
        &self,
        tx: &mut Tx<'_>,
        me: Uuid,
        them: Uuid,
    ) -> Result<(), AppError> {
        if self.store.count_friends(tx.conn(), me).await? >= FRIENDS_MAX as i64 {
            return Err(SocialError::FriendLimit(true).into());
        }
        if self.store.count_friends(tx.conn(), them).await? >= FRIENDS_MAX as i64 {
            return Err(SocialError::FriendLimit(false).into());
        }
        Ok(())
    }

    async fn notify_friend(
        &self,
        to: Uuid,
        request: Uuid,
        from: &CharacterSummary,
        kind: FriendNoticeKind,
    ) {
        let target_id = to.hyphenated().to_string();
        let notice = FriendNotice {
            invite_id: request.hyphenated().to_string(),
            from_id: from.id.hyphenated().to_string(),
            from_name: from.name.clone(),
            kind: kind.as_str().to_owned(),
        };
        self.publish_or_warn(
            "friend_notice",
            &notice.invite_id,
            Some(&target_id),
            self.bus.publish_friend(&target_id, &notice).await,
        );
    }

    /// `POST /mmo/characters/{id}/friends/requests`: asks a character (by name or id) to be
    /// friends. When they had asked us already, the two become friends at once.
    pub async fn send_friend_request(
        &self,
        user_id: &str,
        character_id: &str,
        to: SendFriendTo,
    ) -> Result<FriendSent, AppError> {
        let user = uuid_of(user_id, "user")?;
        let me_id = uuid_of(character_id, "no such character")?;
        if let Some(wait) = self.friend_request_wait(me_id).await {
            return Err(AppError::rate_limited_for(wait));
        }

        let mut tx = self.db.begin().await?;
        let Some(me) = self.chars.find_owned(tx.conn(), me_id, user).await? else {
            return Err(SocialError::NotFound("no such character").into());
        };
        let target = match &to {
            SendFriendTo::Name(name) => self.chars.find_by_name(tx.conn(), name).await?,
            SendFriendTo::Id(id) => match Uuid::parse_str(id) {
                Ok(id) => self.chars.find_by_id(tx.conn(), id).await?,
                Err(_) => None,
            },
        };
        let Some(target) = target else {
            return Err(SocialError::NotFound("target character not found").into());
        };
        if target.id == me.id {
            let field = match to {
                SendFriendTo::Name(_) => "body.characterName",
                SendFriendTo::Id(_) => "body.characterId",
            };
            return Err(
                SocialError::Validation(field, "a character cannot befriend itself").into(),
            );
        }
        // M16: realms never meet.
        if target.realm != me.realm {
            return Err(SocialError::RealmMismatch.into());
        }

        self.store
            .lock_friend_lists(&mut tx, me.id, target.id)
            .await?;
        if self.store.are_friends(tx.conn(), me.id, target.id).await? {
            return Err(SocialError::AlreadyFriends.into());
        }
        if let Some(theirs) = self
            .store
            .friend_request_between(tx.conn(), target.id, me.id)
            .await?
        {
            // They asked first: this is a yes.
            self.check_friend_room(&mut tx, me.id, target.id).await?;
            self.store
                .insert_friendship(&mut tx, me.id, target.id)
                .await?;
            self.store
                .delete_friend_requests_between(&mut tx, me.id, target.id)
                .await?;
            tx.commit().await?;
            self.notify_friend(target.id, theirs.id, &me, FriendNoticeKind::Accepted)
                .await;
            return Ok(FriendSent::Friends);
        }
        if self
            .store
            .friend_request_between(tx.conn(), me.id, target.id)
            .await?
            .is_some()
        {
            return Err(SocialError::FriendRequestPending.into());
        }
        self.check_friend_room(&mut tx, me.id, target.id).await?;
        if self
            .store
            .count_friend_requests_from(tx.conn(), me.id)
            .await?
            >= FRIEND_REQUESTS_OUT_MAX as i64
            || self
                .store
                .count_friend_requests_to(tx.conn(), target.id)
                .await?
                >= FRIEND_REQUESTS_IN_MAX as i64
        {
            return Err(SocialError::FriendRequestsFull.into());
        }

        let row = FriendRequestRow {
            id: Uuid::now_v7(),
            from_character: me.id,
            to_character: target.id,
            created_at: self.clock.now(),
        };
        if let Err(e) = self.store.insert_friend_request(&mut tx, &row).await {
            if matches!(
                e,
                DbError::Constraint {
                    kind: ConstraintKind::Unique,
                    ..
                }
            ) {
                return Err(SocialError::FriendRequestPending.into());
            }
            return Err(e.into());
        }
        tx.commit().await?;
        self.notify_friend(target.id, row.id, &me, FriendNoticeKind::Request)
            .await;
        Ok(FriendSent::Requested(row.id))
    }

    /// The account of the request's target says yes: both lists gain the other.
    pub async fn accept_friend_request(
        &self,
        user_id: &str,
        request_id: &str,
    ) -> Result<(), AppError> {
        let user = uuid_of(user_id, "user")?;
        let rid = uuid_of(request_id, "no such friend request")?;
        let mut tx = self.db.begin().await?;
        let Some(req) = self.store.take_friend_request(&mut tx, rid).await? else {
            return Err(SocialError::NotFound("no such friend request").into());
        };
        let Some(me) = self
            .chars
            .find_owned(tx.conn(), req.to_character, user)
            .await?
        else {
            // Dropping the transaction keeps the request.
            return Err(SocialError::Forbidden("request belongs to another account").into());
        };
        self.store
            .lock_friend_lists(&mut tx, req.from_character, req.to_character)
            .await?;
        if !self
            .store
            .are_friends(tx.conn(), req.from_character, req.to_character)
            .await?
        {
            self.check_friend_room(&mut tx, req.to_character, req.from_character)
                .await?;
            self.store
                .insert_friendship(&mut tx, req.from_character, req.to_character)
                .await?;
        }
        self.store
            .delete_friend_requests_between(&mut tx, req.from_character, req.to_character)
            .await?;
        tx.commit().await?;
        self.notify_friend(req.from_character, req.id, &me, FriendNoticeKind::Accepted)
            .await;
        Ok(())
    }

    /// The target's account says no: the request is deleted, the sender is not told.
    pub async fn decline_friend_request(
        &self,
        user_id: &str,
        request_id: &str,
    ) -> Result<(), AppError> {
        self.drop_friend_request(user_id, request_id, false).await
    }

    /// The sender's account takes its request back.
    pub async fn cancel_friend_request(
        &self,
        user_id: &str,
        request_id: &str,
    ) -> Result<(), AppError> {
        self.drop_friend_request(user_id, request_id, true).await
    }

    async fn drop_friend_request(
        &self,
        user_id: &str,
        request_id: &str,
        sender: bool,
    ) -> Result<(), AppError> {
        let user = uuid_of(user_id, "user")?;
        let rid = uuid_of(request_id, "no such friend request")?;
        let mut tx = self.db.begin().await?;
        let Some(req) = self.store.take_friend_request(&mut tx, rid).await? else {
            return Err(SocialError::NotFound("no such friend request").into());
        };
        let owner = if sender {
            req.from_character
        } else {
            req.to_character
        };
        if self
            .chars
            .find_owned(tx.conn(), owner, user)
            .await?
            .is_none()
        {
            return Err(SocialError::Forbidden("request belongs to another account").into());
        }
        tx.commit().await?;
        Ok(())
    }

    /// `DELETE /mmo/characters/{id}/friends/{friendId}`: ends a friendship on both lists.
    pub async fn remove_friend(
        &self,
        user_id: &str,
        character_id: &str,
        friend_id: &str,
    ) -> Result<(), AppError> {
        let user = uuid_of(user_id, "user")?;
        let me = uuid_of(character_id, "no such character")?;
        let friend = uuid_of(friend_id, "not friends")?;
        let mut tx = self.db.begin().await?;
        if self.chars.find_owned(tx.conn(), me, user).await?.is_none() {
            return Err(SocialError::NotFound("no such character").into());
        }
        self.store.lock_friend_lists(&mut tx, me, friend).await?;
        if !self.store.delete_friendship(&mut tx, me, friend).await? {
            return Err(SocialError::NotFound("not friends").into());
        }
        tx.commit().await?;
        Ok(())
    }

    /// `GET /mmo/characters/{id}/friends`: the friends with their online flag, level and last
    /// zone, and the requests waiting both ways.
    pub async fn friend_list(
        &self,
        user_id: &str,
        character_id: &str,
    ) -> Result<FriendList, AppError> {
        let user = uuid_of(user_id, "user")?;
        let me = uuid_of(character_id, "no such character")?;
        if self
            .chars
            .find_owned(self.db.conn(), me, user)
            .await?
            .is_none()
        {
            return Err(SocialError::NotFound("no such character").into());
        }
        let rows = self.store.list_friends(self.db.conn(), me).await?;
        let incoming = self
            .store
            .friend_requests_to(self.db.conn(), me, FRIEND_REQUESTS_IN_MAX as i64)
            .await?;
        let outgoing = self
            .store
            .friend_requests_from(self.db.conn(), me, FRIEND_REQUESTS_OUT_MAX as i64)
            .await?;

        let mut ids: Vec<Uuid> = rows.iter().map(|r| r.friend_id).collect();
        ids.extend(incoming.iter().map(|r| r.from_character));
        ids.extend(outgoing.iter().map(|r| r.to_character));
        let cards = self.chars.cards(self.db.conn(), &ids).await?;
        let card = |id: Uuid| cards.iter().find(|c| c.id == id);

        let friend_ids: Vec<Uuid> = rows
            .iter()
            .map(|r| r.friend_id)
            .filter(|id| card(*id).is_some())
            .collect();
        let online = self.chars.online_many(&friend_ids).await?;
        let mut friends: Vec<FriendView> = Vec::with_capacity(friend_ids.len());
        for (id, on) in friend_ids.iter().zip(online) {
            let (Some(c), Some(r)) = (card(*id), rows.iter().find(|r| r.friend_id == *id)) else {
                continue;
            };
            friends.push(FriendView {
                character_id: c.id,
                name: c.name.clone(),
                level: c.level,
                class: c.class.clone(),
                zone_key: c.zone_key.clone(),
                online: on,
                since: r.created_at,
            });
        }
        friends.sort_by(|a, b| {
            b.online
                .cmp(&a.online)
                .then_with(|| sorted_names(&a.name, &b.name))
        });

        Ok(FriendList {
            friends,
            incoming: request_views(&incoming, &cards, true),
            outgoing: request_views(&outgoing, &cards, false),
        })
    }

    /// The requests waiting on `id` and those it sent (for the social overview, which the client
    /// reads when a notice arrives).
    pub(crate) async fn friend_requests_of(
        &self,
        id: Uuid,
    ) -> Result<(Vec<FriendRequestView>, Vec<FriendRequestView>), AppError> {
        let incoming = self
            .store
            .friend_requests_to(self.db.conn(), id, FRIEND_REQUESTS_IN_MAX as i64)
            .await?;
        let outgoing = self
            .store
            .friend_requests_from(self.db.conn(), id, FRIEND_REQUESTS_OUT_MAX as i64)
            .await?;
        let mut ids: Vec<Uuid> = incoming.iter().map(|r| r.from_character).collect();
        ids.extend(outgoing.iter().map(|r| r.to_character));
        let cards = self.chars.cards(self.db.conn(), &ids).await?;
        Ok((
            request_views(&incoming, &cards, true),
            request_views(&outgoing, &cards, false),
        ))
    }
}

/// The views of `rows` whose other side (the sender when `incoming`) still lives.
fn request_views(
    rows: &[FriendRequestRow],
    cards: &[CharacterCard],
    incoming: bool,
) -> Vec<FriendRequestView> {
    rows.iter()
        .filter_map(|r| {
            let other = if incoming {
                r.from_character
            } else {
                r.to_character
            };
            cards
                .iter()
                .find(|c| c.id == other)
                .map(|c| FriendRequestView {
                    id: r.id,
                    character_id: c.id,
                    name: c.name.clone(),
                    level: c.level,
                    created_at: r.created_at,
                })
        })
        .collect()
}
