//! What the password use cases share (docs/specs/mmo.md §3.1): hashing on the bounded Argon2id
//! pool, the dummy hash of unknown accounts, the per-account lockout in the cache, the account an
//! identifier names, the per-address limits and the audit rows.

use std::time::Duration;

use rb_infra_audit::AuditEvent;
use rb_infra_ratelimit::Rule;
use rb_infra_security::HashError;
use rb_kernel_core::{AppError, enums::AuthProvider, validate};
use rb_kernel_db::Tx;
use rb_mod_auth_port::ClientMeta;

use super::UseCases;
use super::otp::hashed;
use super::session_issuer::forget_after_commit;
use crate::domain::{
    FAILURE_WINDOW, PUBLIC_RATE_WINDOW, hasher_busy, is_synthetic_email, lock_for,
    new_opaque_token, otp_rate_limited, password_failures_key, password_lock_key,
    too_many_attempts, username_key,
};

/// Which sessions a new password ends.
pub(crate) enum Revoke {
    /// None (a first password, or one set before the account had any).
    Never,
    /// Every session but the caller's (a change from Settings).
    Others(String),
    /// Every session (a reset: whoever knew the old password is out).
    All,
    /// Every session when the member already had a password (an email code replaced it).
    IfReplacing,
}

/// The entity type of the audit rows: the member.
const AUDIT_ENTITY: &str = "member";

/// The account an identifier names, or the key its failures count under when none.
pub(crate) struct Resolved {
    /// The member, when the identifier names one.
    pub user_id: Option<String>,
    /// `user:<id>`, or `id:<normalized identifier>` for an unknown account: what the lockout
    /// counts, so an unknown name locks like a real one.
    pub lock_subject: String,
    /// The normalized identifier (lower-case email or username key).
    pub normalized: String,
    pub is_email: bool,
}

fn set_or_changed(had: bool) -> &'static str {
    if had {
        "member.password_changed"
    } else {
        "member.password_set"
    }
}

fn cache_err(e: impl std::error::Error + Send + Sync + 'static) -> AppError {
    AppError::internal(e)
}

fn hash_error(e: HashError) -> AppError {
    match e {
        HashError::Busy => hasher_busy(),
        other => AppError::internal(other),
    }
}

impl UseCases {
    /// Argon2id of a new password on the bounded pool; a saturated pool is 503.
    pub(crate) async fn hash_password(&self, password: &str) -> Result<String, AppError> {
        self.hasher.hash(password).await.map_err(hash_error)
    }

    /// Checks a password against a stored hash in constant time; a malformed hash is a mismatch,
    /// a saturated pool 503 (never counted as a failure).
    pub(crate) async fn verify_password(
        &self,
        password: &str,
        hash: &str,
    ) -> Result<bool, AppError> {
        match self.hasher.verify(password, hash).await {
            Ok(ok) => Ok(ok),
            Err(HashError::Hasher(_)) => Ok(false),
            Err(e) => Err(hash_error(e)),
        }
    }

    /// The hash an unknown account (or one without a password) is verified against, so every
    /// answer costs one Argon2id. Made once; a failure (a saturated pool) is not kept.
    pub(crate) async fn dummy_hash(&self) -> Result<String, AppError> {
        self.dummy_hash
            .get_or_try_init(|| async { self.hash_password(&new_opaque_token()).await })
            .await
            .cloned()
    }

    /// The member an identifier names: an address (`@`) through its verified email, otherwise
    /// a username.
    pub(crate) async fn resolve_identifier(&self, raw: &str) -> Result<Resolved, AppError> {
        let raw = raw.trim();
        let is_email = raw.contains('@');
        let normalized = if is_email {
            validate::normalize_email(raw)
        } else {
            username_key(raw)
        };
        let user_id = if normalized.is_empty() {
            None
        } else if is_email {
            self.repo
                .find_identity_by_verified_email(self.db.conn(), &normalized)
                .await?
                .map(|i| i.user_id)
        } else {
            self.repo
                .user_id_by_username(self.db.conn(), &normalized)
                .await?
        };
        let lock_subject = match &user_id {
            Some(id) => format!("user:{id}"),
            None => format!("id:{normalized}"),
        };
        Ok(Resolved {
            user_id,
            lock_subject,
            normalized,
            is_email,
        })
    }

    /// `TOO_MANY_ATTEMPTS` with the wait while the subject is locked out.
    pub(crate) async fn assert_not_locked_out(&self, subject: &str) -> Result<(), AppError> {
        let now = self.clock.now().timestamp();
        if let Some(raw) = self
            .cache
            .get(&password_lock_key(subject))
            .await
            .map_err(cache_err)?
            && let Ok(until) = String::from_utf8_lossy(&raw).parse::<i64>()
            && until > now
        {
            let wait = Duration::from_secs(u64::try_from(until - now).unwrap_or(1));
            return Err(too_many_attempts().with_retry_after(wait));
        }
        Ok(())
    }

    /// Counts one wrong password of the subject; the lockout it starts, if any.
    pub(crate) async fn register_password_failure(
        &self,
        subject: &str,
    ) -> Result<Option<Duration>, AppError> {
        let failures = self
            .cache
            .incr(&password_failures_key(subject), FAILURE_WINDOW)
            .await
            .map_err(cache_err)?;
        let Some(lock) = lock_for(failures) else {
            return Ok(None);
        };
        let until = self.clock.now().timestamp() + i64::try_from(lock.as_secs()).unwrap_or(0);
        self.cache
            .set(
                &password_lock_key(subject),
                until.to_string().as_bytes(),
                lock,
            )
            .await
            .map_err(cache_err)?;
        Ok(Some(lock))
    }

    /// Forgets the failures and the lockout of the subject (a right password, a reset).
    pub(crate) async fn clear_password_failures(&self, subject: &str) {
        let (f, l) = (password_failures_key(subject), password_lock_key(subject));
        if let Err(e) = self.cache.delete(&[f.as_str(), l.as_str()]).await {
            tracing::warn!(error = %e, "auth: password failures not cleared");
        }
    }

    /// Counts a call of a public password operation from the client address (key
    /// `rl:member.<op>:ip:<sha256>`): `RATE_LIMITED` with the wait when refused. A limiter error
    /// lets the call through (fail open), like the OTP limits.
    pub(crate) async fn password_ip_limit(
        &self,
        operation: &str,
        ip: &str,
        limit: u32,
        window: Duration,
    ) -> Result<(), AppError> {
        let key = format!("rl:member.{operation}:ip:{}", hashed(ip));
        match self.limiter.allow(&key, Rule { limit, window }).await {
            Ok(o) if !o.allowed => Err(otp_rate_limited().with_retry_after(o.retry_after)),
            Ok(_) => Ok(()),
            Err(e) => {
                tracing::warn!(error = %e, "auth: password rate limit skipped");
                Ok(())
            }
        }
    }

    /// The default window of [`Self::password_ip_limit`].
    pub(crate) const fn password_window() -> Duration {
        PUBLIC_RATE_WINDOW
    }

    /// The verified address mail can reach for the member: the EMAIL identity, else any verified
    /// identity email, else a real `users.email`; `None` for a username or phone account without
    /// one.
    pub(crate) async fn recovery_email(&self, user_id: &str) -> Result<Option<String>, AppError> {
        let identities = self.repo.list_identities(self.db.conn(), user_id).await?;
        let email = AuthProvider::Email.as_str();
        let pick = identities
            .iter()
            .filter(|i| i.email_verified)
            .find(|i| i.provider == email)
            .or_else(|| identities.iter().find(|i| i.email_verified))
            .and_then(|i| i.email.clone())
            .filter(|e| !is_synthetic_email(e));
        Ok(pick)
    }

    /// Stores a new password hash for the member in one transaction with the sessions it ends
    /// (their cached checks dropped after the commit) and its audit row: `member.password_set`
    /// for a first password, `member.password_changed` for a change, `member.password_reset`
    /// when `revoke` is [`Revoke::All`] or a replacing [`Revoke::IfReplacing`].
    pub(crate) async fn store_password(
        &self,
        user_id: &str,
        hash: &str,
        revoke: Revoke,
        meta: &ClientMeta,
    ) -> Result<(), AppError> {
        let now = self.clock.now();
        let mut owned = self.db.begin().await?;
        let tx = &mut owned;
        let res: Result<(), AppError> = async {
            let had = self
                .repo
                .credential_of(tx.conn(), user_id)
                .await?
                .is_some_and(|c| c.password_hash.is_some());
            self.repo
                .set_password_hash(tx.conn(), user_id, hash, now)
                .await?;
            let (revoked, action) = match revoke {
                Revoke::Never => (Vec::new(), set_or_changed(had)),
                Revoke::IfReplacing if !had => (Vec::new(), "member.password_set"),
                Revoke::All | Revoke::IfReplacing => (
                    self.repo
                        .revoke_all_sessions(tx.conn(), user_id, now)
                        .await?,
                    "member.password_reset",
                ),
                Revoke::Others(keep) => {
                    let mut ids = Vec::new();
                    for s in self
                        .repo
                        .list_active_sessions(tx.conn(), user_id, now)
                        .await?
                    {
                        if s.id != keep {
                            self.repo.revoke_session(tx.conn(), &s.id, now).await?;
                            ids.push(s.id);
                        }
                    }
                    (ids, set_or_changed(had))
                }
            };
            let ended = revoked.len();
            forget_after_commit(tx, self.cache.clone(), revoked);
            self.audit_member(
                tx,
                action,
                user_id,
                meta,
                Some(serde_json::json!({ "sessionsEnded": ended })),
            )
            .await
        }
        .await;
        match res {
            Ok(()) => {
                owned.commit().await?;
                self.clear_password_failures(&format!("user:{user_id}"))
                    .await;
                Ok(())
            }
            Err(e) => {
                let _ = owned.rollback().await;
                Err(e)
            }
        }
    }

    /// One audit row of an account change of the member, in the caller's transaction.
    pub(crate) async fn audit_member(
        &self,
        tx: &mut Tx<'_>,
        action: &str,
        user_id: &str,
        meta: &ClientMeta,
        after: Option<serde_json::Value>,
    ) -> Result<(), AppError> {
        let target = uuid::Uuid::parse_str(user_id).ok();
        self.audit
            .write(
                tx,
                AuditEvent {
                    action: action.to_owned(),
                    entity_type: AUDIT_ENTITY.to_owned(),
                    entity_id: Some(user_id.to_owned()),
                    target_user_id: target,
                    after_state: after,
                    actor_ip: Some(meta.ip.clone()).filter(|s| !s.is_empty()),
                    user_agent: Some(meta.user_agent.clone()).filter(|s| !s.is_empty()),
                    created_at: Some(self.clock.now()),
                    ..AuditEvent::default()
                },
            )
            .await
            .map_err(AppError::internal)
    }
}
