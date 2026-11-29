use rb_kernel_core::AppError;
use rb_kernel_core::enums::MemberStatus;
use rb_mod_auth_port::AuthPayload;

use super::UseCases;
use super::otp::OtpKind;
use super::passwords::Revoke;
use super::request_password_reset::parse_reset_value;
use super::sign_in::SignInContext;
use crate::domain::{
    assert_sign_in_allowed, check_password, is_synthetic_email, otp_expired, reset_member_key,
    weak_password,
};

/// The method of a sign-in after a reset.
const RESET_METHOD: &str = "password_reset";

impl UseCases {
    /// Ends a reset (mmo.md §3.1): the mailed `RESET` code and a new password. The password is
    /// checked first (so a weak one spends no code), then the code; the new hash replaces the old
    /// one, every session of the member ends, and a new one opens.
    pub async fn reset_password(
        &self,
        challenge_id: &str,
        code: &str,
        new_password: &str,
        sc: &SignInContext,
    ) -> Result<AuthPayload, AppError> {
        let key = reset_member_key(challenge_id);
        let Some(raw) = self.cache.get(&key).await.map_err(AppError::internal)? else {
            return Err(otp_expired());
        };
        let (user_id, identifier) = parse_reset_value(&raw);
        // The personal words are the identifier typed (known to the caller), then the names of
        // the account once the code proves it.
        check_password(new_password, &[&identifier]).map_err(weak_password)?;
        let member = if user_id.is_empty() {
            None
        } else {
            self.members.find(self.db.conn(), &user_id).await?
        };
        let username = if user_id.is_empty() {
            None
        } else {
            self.repo
                .credential_of(self.db.conn(), &user_id)
                .await?
                .and_then(|c| c.username)
        };
        let email = member
            .as_ref()
            .map(|m| m.email.clone())
            .filter(|e| !is_synthetic_email(e));
        let personal: Vec<&str> = [username.as_deref(), email.as_deref()]
            .into_iter()
            .flatten()
            .collect();
        let personal_problem = check_password(new_password, &personal).err();
        self.verify_otp(OtpKind::Reset, challenge_id, code).await?;
        let _ = self.cache.take(&key).await;
        let Some(member) = member else {
            // A code that was never mailed cannot be right; kept for safety.
            return Err(otp_expired());
        };
        if let Some(p) = personal_problem {
            return Err(weak_password(p));
        }
        let now = self.clock.now();
        if member.status == MemberStatus::Deleted.as_str() {
            return Err(self.refuse_deleted(&member, now).await);
        }
        assert_sign_in_allowed(&member, now)?;
        let hash = self.hash_password(new_password).await?;
        self.store_password(&member.id, &hash, Revoke::All, &sc.meta)
            .await?;
        self.open_session(&member, false, RESET_METHOD, sc).await
    }
}

#[cfg(test)]
mod tests {
    use crate::app::testing::{Harness, member, session_row, sign_in_ctx};
    use crate::domain::{Credential, Identity};
    use rb_kernel_core::Clock;
    use rb_kernel_core::enums::Locale;

    fn account(h: &Harness, id: &str, email: Option<&str>, username: &str) {
        let now = h.clock.now();
        let users_email = email.map_or_else(|| format!("user-{id}@username.invalid"), Into::into);
        h.members.put(member(id, &users_email, "ACTIVE"));
        h.repo.credentials.lock().unwrap().push(Credential {
            user_id: id.into(),
            username: Some(username.into()),
            password_hash: Some("$argon2id$old".into()),
            password_changed_at: Some(now),
            created_at: now,
            updated_at: now,
        });
        if let Some(e) = email {
            h.repo.identities.lock().unwrap().push(Identity {
                id: format!("i-{id}"),
                user_id: id.into(),
                provider: "EMAIL".into(),
                provider_user_id: e.into(),
                email: Some(e.into()),
                email_verified: true,
                refresh_token_enc: None,
                client_id: None,
                created_at: now,
                updated_at: now,
            });
        }
    }

    #[tokio::test]
    async fn mails_only_a_recoverable_account() {
        let h = Harness::new();
        account(&h, "u1", Some("a@x.io"), "Ann_92");
        account(&h, "u2", None, "Bob_7");
        // by username: the code goes to the verified address
        let ch = h
            .cases
            .request_password_reset("ANN_92", Locale::En, "1.1.1.1")
            .await
            .unwrap();
        assert_eq!(h.mail.to("a@x.io").len(), 1);
        // unknown names, a username account without email: the same answer, nothing mailed
        for who in ["bob_7", "nobody_here", "nobody@x.io"] {
            let other = h
                .cases
                .request_password_reset(who, Locale::En, "1.1.1.1")
                .await
                .unwrap();
            assert!(!other.challenge_id.is_empty(), "{who}");
            assert_eq!(other.resend_available_at, ch.resend_available_at, "{who}");
        }
        assert!(h.mail.to("nobody@x.io").is_empty());
        // a wrong code on an unmailed challenge answers like a mailed one
        let unknown = h
            .cases
            .request_password_reset("nobody_2", Locale::En, "1.1.1.1")
            .await
            .unwrap();
        let ctx = sign_in_ctx("d1");
        for id in [&ch.challenge_id, &unknown.challenge_id] {
            let e = h
                .cases
                .reset_password(id, "000000", "brush-and-ink", &ctx)
                .await
                .unwrap_err();
            assert_eq!(e.code(), "OTP_INVALID");
        }
        // a reset code is no sign-in code
        let code = h.mailed_code("a@x.io");
        let e = h
            .cases
            .verify_email_otp(&ch.challenge_id, &code, &ctx)
            .await
            .unwrap_err();
        assert_eq!(e.code(), "OTP_EXPIRED");
        // a weak password spends no code
        let e = h
            .cases
            .reset_password(&ch.challenge_id, &code, "short", &ctx)
            .await
            .unwrap_err();
        assert_eq!(e.code(), "WEAK_PASSWORD");
    }

    #[tokio::test]
    async fn reset_ends_every_session() {
        let Some(h) = Harness::with_db() else {
            return;
        };
        account(&h, "u1", Some("a@x.io"), "Ann_92");
        let s = session_row(&h, "s1", "u1", "d9", "t1");
        h.repo.sessions.lock().unwrap().push(s);
        let ch = h
            .cases
            .request_password_reset("a@x.io", Locale::En, "1.1.1.1")
            .await
            .unwrap();
        let code = h.mailed_code("a@x.io");
        let ctx = sign_in_ctx("d1");
        let p = h
            .cases
            .reset_password(&ch.challenge_id, &code, "brush-and-ink", &ctx)
            .await
            .unwrap();
        assert_eq!(p.user.id, "u1");
        let sessions = h.repo.sessions.lock().unwrap().clone();
        assert!(
            sessions
                .iter()
                .find(|s| s.id == "s1")
                .unwrap()
                .revoked_at
                .is_some()
        );
        assert!(
            h.audit
                .events()
                .iter()
                .any(|e| e.action == "member.password_reset")
        );
        // the new password signs in, the code is spent
        h.cases
            .sign_in_with_password("ann_92", "brush-and-ink", &sign_in_ctx("d2"))
            .await
            .unwrap();
        let e = h
            .cases
            .reset_password(&ch.challenge_id, &code, "brush-and-ink", &ctx)
            .await
            .unwrap_err();
        assert_eq!(e.code(), "OTP_EXPIRED");
    }
}
