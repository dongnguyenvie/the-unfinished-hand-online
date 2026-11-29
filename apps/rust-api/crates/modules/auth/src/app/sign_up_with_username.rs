use rb_kernel_core::enums::MemberStatus;
use rb_kernel_core::{AppError, ids};
use rb_kernel_db::ConstraintKind;
use rb_mod_auth_port::{AuthPayload, SignedUp};
use rb_mod_users_port::{AuthMember, CreateAuthMemberError};

use super::UseCases;
use super::otp::HOUR;
use super::sign_in::{SignInContext, consent_rows};
use crate::domain::{
    Credential, SIGN_UPS_PER_IP_PER_HOUR, check_password, check_username, consent_required,
    invalid_username, username_key, username_taken, username_user_email, weak_password,
};

/// The method of the `auth.signedUp` event and the analytics.
pub(crate) const USERNAME_METHOD: &str = "username";

impl UseCases {
    /// Signs up with a username and a password, no email (mmo.md §3.1): the username is checked
    /// (shape, reserved, blocked) and must be free case-insensitively; the member, its credential
    /// and its consents are written in one transaction with an audit row, then a session opens.
    /// Such an account cannot be recovered until it adds an email.
    pub async fn sign_up_with_username(
        &self,
        raw_username: &str,
        password: &str,
        sc: &SignInContext,
    ) -> Result<AuthPayload, AppError> {
        self.password_ip_limit(
            "signUpWithUsername",
            &sc.meta.ip,
            SIGN_UPS_PER_IP_PER_HOUR,
            HOUR,
        )
        .await?;
        let username = check_username(raw_username).map_err(invalid_username)?;
        check_password(password, &[&username]).map_err(weak_password)?;
        self.consents.assert_current(sc.consent.as_ref()).await?;
        let Some(versions) = sc.consent.as_ref() else {
            return Err(consent_required());
        };
        // A taken name answers before the hash; the unique index is the real guard.
        if self
            .repo
            .user_id_by_username(self.db.conn(), &username_key(&username))
            .await?
            .is_some()
        {
            return Err(username_taken());
        }
        let hash = self.hash_password(password).await?;

        let now = self.clock.now();
        let id = ids::new_string();
        let member = AuthMember {
            id: id.clone(),
            email: username_user_email(&id),
            phone: None,
            name: Some(username.clone()),
            status: MemberStatus::Onboarding.as_str().to_owned(),
            suspended_until: None,
            deleted_at: None,
            purge_after: None,
            purged_at: None,
            onboarding_completed_at: None,
            created_at: now,
            updated_at: now,
        };
        let credential = Credential {
            user_id: id.clone(),
            username: Some(username.clone()),
            password_hash: Some(hash),
            password_changed_at: Some(now),
            created_at: now,
            updated_at: now,
        };
        let rows = consent_rows(&id, versions, sc, now);

        let mut tx = self.db.begin().await?;
        self.members
            .create(tx.conn(), &member)
            .await
            .map_err(|e| match e {
                CreateAuthMemberError::Conflict => username_taken(),
                CreateAuthMemberError::Other(e) => e,
            })?;
        self.repo
            .insert_credential(tx.conn(), &credential)
            .await
            .map_err(|e| {
                if e.constraint_kind() == Some(ConstraintKind::Unique) {
                    username_taken()
                } else {
                    e.into()
                }
            })?;
        self.repo.create_consents(tx.conn(), &rows).await?;
        self.audit_member(
            &mut tx,
            "member.signed_up_username",
            &id,
            &sc.meta,
            Some(serde_json::json!({ "username": username })),
        )
        .await?;
        let event = SignedUp {
            user_id: id.clone(),
            method: USERNAME_METHOD.to_owned(),
        };
        if let Err(e) = self.publish_in_savepoint(&mut tx, &event).await {
            tracing::error!(user_id = %id, error = %e, "auth: auth.signedUp not stored");
        }
        tx.commit().await?;
        self.open_session(&member, true, USERNAME_METHOD, sc).await
    }
}

#[cfg(test)]
mod tests {
    use crate::app::testing::{Harness, sign_in_ctx};

    #[tokio::test]
    async fn rules_before_any_write() {
        let h = Harness::new();
        let ctx = sign_in_ctx("d1");
        let c = &h.cases;
        let e = c
            .sign_up_with_username("ab", "pencil-and-ink", &ctx)
            .await
            .unwrap_err();
        assert_eq!(e.code(), "INVALID_USERNAME");
        let e = c
            .sign_up_with_username("Admin", "pencil-and-ink", &ctx)
            .await
            .unwrap_err();
        assert_eq!(e.code(), "INVALID_USERNAME");
        let e = c
            .sign_up_with_username("ann_92", "password1", &ctx)
            .await
            .unwrap_err();
        assert_eq!(e.code(), "WEAK_PASSWORD");
        let e = c
            .sign_up_with_username("ann_92", "ann_92", &ctx)
            .await
            .unwrap_err();
        assert_eq!(e.code(), "WEAK_PASSWORD");
        let mut none = sign_in_ctx("d1");
        none.consent = None;
        let e = c
            .sign_up_with_username("ann_92", "pencil-and-ink", &none)
            .await
            .unwrap_err();
        assert_eq!(e.code(), "CONSENT_REQUIRED");
        assert!(h.members.rows.lock().unwrap().is_empty());
        assert!(h.repo.credentials.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn sign_up_then_taken() {
        let Some(h) = Harness::with_db() else {
            return;
        };
        let ctx = sign_in_ctx("d1");
        let p = h
            .cases
            .sign_up_with_username(" Ann_92 ", "pencil-and-ink", &ctx)
            .await
            .unwrap();
        assert!(p.is_new_user);
        assert!(!p.needs_consent);
        // the synthetic email is never shown
        assert_eq!(p.user.email, None);
        assert_eq!(p.user.name.as_deref(), Some("Ann_92"));
        let rows = h.members.rows.lock().unwrap().clone();
        assert!(rows[0].email.ends_with("@username.invalid"));
        let creds = h.repo.credentials.lock().unwrap().clone();
        assert_eq!(creds[0].username.as_deref(), Some("Ann_92"));
        assert!(
            creds[0]
                .password_hash
                .as_deref()
                .unwrap()
                .starts_with("$argon2id$")
        );
        assert_eq!(h.repo.consents.lock().unwrap().len(), 2);
        assert_eq!(h.repo.sessions.lock().unwrap().len(), 1);
        assert!(h.repo.identities.lock().unwrap().is_empty());
        let audit = h.audit.events();
        assert_eq!(audit[0].action, "member.signed_up_username");
        assert!(!format!("{:?}", audit[0].after_state).contains("pencil"));
        // the same name in another case is taken
        let e = h
            .cases
            .sign_up_with_username("ANN_92", "another-pencil", &ctx)
            .await
            .unwrap_err();
        assert_eq!((e.status(), e.code()), (409, "USERNAME_TAKEN"));
    }
}
