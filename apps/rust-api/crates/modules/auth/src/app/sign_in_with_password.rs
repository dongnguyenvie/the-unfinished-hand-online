use rb_kernel_core::AppError;
use rb_kernel_core::enums::MemberStatus;
use rb_mod_auth_port::AuthPayload;

use super::UseCases;
use super::sign_in::SignInContext;
use crate::domain::{
    PASSWORD_MAX, PASSWORD_SIGN_IN_PER_IP, assert_sign_in_allowed, invalid_credentials,
    too_many_attempts,
};

/// The method of a password sign-in in the logs and analytics.
const PASSWORD_METHOD: &str = "password";

impl UseCases {
    /// Signs in with a username or an email (one field) and a password (mmo.md §3.1). 20 calls
    /// per client address and 10 minutes; 5 wrong passwords lock the account (or the unknown
    /// name) for 30 s, doubling per further miss up to 15 min. Every miss is the same 401
    /// `INVALID_CREDENTIALS` and costs one Argon2id, whether the account exists, has no password
    /// or the password is wrong, so the answers name no account.
    pub async fn sign_in_with_password(
        &self,
        identifier: &str,
        password: &str,
        sc: &SignInContext,
    ) -> Result<AuthPayload, AppError> {
        self.password_ip_limit(
            "signInWithPassword",
            &sc.meta.ip,
            PASSWORD_SIGN_IN_PER_IP,
            Self::password_window(),
        )
        .await?;
        let who = self.resolve_identifier(identifier).await?;
        self.assert_not_locked_out(&who.lock_subject).await?;
        let stored = match &who.user_id {
            Some(id) => self
                .repo
                .credential_of(self.db.conn(), id)
                .await?
                .and_then(|c| c.password_hash),
            None => None,
        };
        let ok = match &stored {
            // An over-long password is never stored: refused without the cost of a hash.
            _ if password.chars().count() > PASSWORD_MAX => {
                let _ = self.dummy_hash().await?;
                false
            }
            Some(hash) => self.verify_password(password, hash).await?,
            None => {
                let dummy = self.dummy_hash().await?;
                let _ = self.verify_password(password, &dummy).await?;
                false
            }
        };
        let (Some(user_id), true) = (&who.user_id, ok) else {
            tracing::info!(
                email = who.is_email,
                known = who.user_id.is_some(),
                "password_sign_in_failed"
            );
            if let Some(lock) = self.register_password_failure(&who.lock_subject).await? {
                if let Some(id) = &who.user_id {
                    self.audit_lockout(id, lock, sc).await;
                }
                return Err(too_many_attempts().with_retry_after(lock));
            }
            return Err(invalid_credentials());
        };
        self.clear_password_failures(&who.lock_subject).await;
        let Some(member) = self.members.find(self.db.conn(), user_id).await? else {
            return Err(invalid_credentials());
        };
        let now = self.clock.now();
        if member.status == MemberStatus::Deleted.as_str() {
            return Err(self.refuse_deleted(&member, now).await);
        }
        assert_sign_in_allowed(&member, now)?;
        self.open_session(&member, false, PASSWORD_METHOD, sc).await
    }

    /// The audit row of a lockout; a failed write is logged, never answered.
    async fn audit_lockout(&self, user_id: &str, lock: std::time::Duration, sc: &SignInContext) {
        let res: Result<(), AppError> = async {
            let mut tx = self.db.begin().await?;
            self.audit_member(
                &mut tx,
                "member.password_lockout",
                user_id,
                &sc.meta,
                Some(serde_json::json!({ "lockSeconds": lock.as_secs() })),
            )
            .await?;
            tx.commit().await?;
            Ok(())
        }
        .await;
        if let Err(e) = res {
            tracing::warn!(user_id, error = %e, "auth: lockout not audited");
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::testing::{Harness, member, sign_in_ctx};
    use crate::domain::{Credential, Identity};
    use chrono::Utc;

    async fn with_password(h: &Harness, id: &str, email: &str, username: Option<&str>, pw: &str) {
        let now = Utc::now();
        h.members.put(member(id, email, "ACTIVE"));
        let hash = h.cases.hash_password(pw).await.unwrap();
        h.repo.credentials.lock().unwrap().push(Credential {
            user_id: id.into(),
            username: username.map(Into::into),
            password_hash: Some(hash),
            password_changed_at: Some(now),
            created_at: now,
            updated_at: now,
        });
        if !email.ends_with(".invalid") {
            h.repo.identities.lock().unwrap().push(Identity {
                id: format!("i-{id}"),
                user_id: id.into(),
                provider: "EMAIL".into(),
                provider_user_id: email.into(),
                email: Some(email.into()),
                email_verified: true,
                refresh_token_enc: None,
                client_id: None,
                created_at: now,
                updated_at: now,
            });
        }
    }

    #[tokio::test]
    async fn misses_look_alike_and_lock() {
        let h = Harness::new();
        let ctx = sign_in_ctx("d1");
        with_password(
            &h,
            "u1",
            "user-u1@username.invalid",
            Some("Ann_92"),
            "pencil-and-ink",
        )
        .await;
        h.members.put(member("u2", "b@x.io", "ACTIVE"));
        // wrong password, unknown name, unknown email, account without a password: one answer
        for (who, pw) in [
            ("ann_92", "wrong-password"),
            ("nobody_here", "pencil-and-ink"),
            ("nobody@x.io", "pencil-and-ink"),
            ("b@x.io", "pencil-and-ink"),
        ] {
            let e = h
                .cases
                .sign_in_with_password(who, pw, &ctx)
                .await
                .unwrap_err();
            assert_eq!(
                (e.status(), e.code()),
                (401, "INVALID_CREDENTIALS"),
                "{who}"
            );
            assert_eq!(e.message(), "wrong username, email or password");
        }
        // 5 misses lock the name (an unknown one like a real one: the lockout of a real account
        // writes an audit row, so it is covered by the database test)
        for _ in 0..3 {
            let e = h
                .cases
                .sign_in_with_password("NOBODY_HERE", "wrong-password", &ctx)
                .await
                .unwrap_err();
            assert_eq!(e.code(), "INVALID_CREDENTIALS");
        }
        let e = h
            .cases
            .sign_in_with_password("nobody_here", "wrong-password", &ctx)
            .await
            .unwrap_err();
        assert_eq!((e.status(), e.code()), (429, "TOO_MANY_ATTEMPTS"));
        assert_eq!(e.extra().get("retryAfterSeconds"), Some(&30.into()));
        // locked: refused before any hash, whatever the password
        let e = h
            .cases
            .sign_in_with_password("nobody_here", "pencil-and-ink", &ctx)
            .await
            .unwrap_err();
        assert_eq!(e.code(), "TOO_MANY_ATTEMPTS");
        // the account's own count is apart
        let e = h
            .cases
            .sign_in_with_password("ann_92", "wrong-password", &ctx)
            .await
            .unwrap_err();
        assert_eq!(e.code(), "INVALID_CREDENTIALS");
    }

    #[tokio::test]
    async fn per_address_limit() {
        let h = Harness::new();
        let ctx = sign_in_ctx("d1");
        for i in 0..20 {
            let _ = h
                .cases
                .sign_in_with_password(&format!("name_{i}"), "pencil-and-ink", &ctx)
                .await;
        }
        let e = h
            .cases
            .sign_in_with_password("name_x", "pencil-and-ink", &ctx)
            .await
            .unwrap_err();
        assert_eq!(e.code(), "RATE_LIMITED");
    }

    #[tokio::test]
    async fn signs_in_by_name_or_email() {
        let Some(h) = Harness::with_db() else {
            return;
        };
        let ctx = sign_in_ctx("d1");
        with_password(
            &h,
            "u1",
            "user-u1@username.invalid",
            Some("Ann_92"),
            "pencil-and-ink",
        )
        .await;
        with_password(&h, "u2", "b@x.io", None, "brush-and-ink").await;
        let p = h
            .cases
            .sign_in_with_password(" ann_92 ", "pencil-and-ink", &ctx)
            .await
            .unwrap();
        assert_eq!((p.user.id.as_str(), p.is_new_user), ("u1", false));
        assert_eq!(p.user.email, None);
        let p = h
            .cases
            .sign_in_with_password("B@X.io", "brush-and-ink", &ctx)
            .await
            .unwrap();
        assert_eq!(p.user.id, "u2");
        // a right password clears the misses
        for _ in 0..4 {
            let _ = h
                .cases
                .sign_in_with_password("ann_92", "nope-nope-nope", &ctx)
                .await;
        }
        h.cases
            .sign_in_with_password("ann_92", "pencil-and-ink", &ctx)
            .await
            .unwrap();
        let e = h
            .cases
            .sign_in_with_password("ann_92", "nope-nope-nope", &ctx)
            .await
            .unwrap_err();
        assert_eq!(e.code(), "INVALID_CREDENTIALS");
        // 4 more misses (5 in all) lock the account, with an audit row; the right password waits
        for _ in 0..4 {
            let _ = h
                .cases
                .sign_in_with_password("ann_92", "nope-nope-nope", &ctx)
                .await;
        }
        let e = h
            .cases
            .sign_in_with_password("ann_92", "pencil-and-ink", &ctx)
            .await
            .unwrap_err();
        assert_eq!(e.code(), "TOO_MANY_ATTEMPTS");
        assert!(
            h.audit
                .events()
                .iter()
                .any(|e| e.action == "member.password_lockout")
        );
        // a banned member is refused after the right password
        with_password(&h, "u3", "c@x.io", None, "brush-and-ink").await;
        for m in h.members.rows.lock().unwrap().iter_mut() {
            if m.id == "u3" {
                m.status = "BANNED".into();
            }
        }
        let e = h
            .cases
            .sign_in_with_password("c@x.io", "brush-and-ink", &ctx)
            .await
            .unwrap_err();
        assert_eq!(e.code(), "ACCOUNT_BANNED");
    }
}
