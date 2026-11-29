use rb_kernel_core::AppError;

use super::UseCases;

/// How the member can sign in, for the account page (mmo.md §3.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberCredentials {
    /// The username, as typed at sign-up.
    pub username: Option<String>,
    pub has_password: bool,
    /// The verified address a forgotten password is mailed to; `None` means no recovery.
    pub recovery_email: Option<String>,
}

impl UseCases {
    /// The member's username, whether a password is set, and the recovery address.
    pub async fn my_credentials(&self, user_id: &str) -> Result<MemberCredentials, AppError> {
        let credential = self.repo.credential_of(self.db.conn(), user_id).await?;
        let recovery_email = self.recovery_email(user_id).await?;
        Ok(MemberCredentials {
            username: credential.as_ref().and_then(|c| c.username.clone()),
            has_password: credential.is_some_and(|c| c.password_hash.is_some()),
            recovery_email,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::app::testing::Harness;
    use crate::domain::Credential;
    use rb_kernel_core::Clock;

    #[tokio::test]
    async fn username_only_has_no_recovery() {
        let h = Harness::new();
        let now = h.clock.now();
        let c = h.cases.my_credentials("u1").await.unwrap();
        assert_eq!(
            (c.username, c.has_password, c.recovery_email),
            (None, false, None)
        );
        h.repo.credentials.lock().unwrap().push(Credential {
            user_id: "u1".into(),
            username: Some("Ann_92".into()),
            password_hash: Some("$argon2id$x".into()),
            password_changed_at: Some(now),
            created_at: now,
            updated_at: now,
        });
        let c = h.cases.my_credentials("u1").await.unwrap();
        assert_eq!(c.username.as_deref(), Some("Ann_92"));
        assert!(c.has_password);
        assert_eq!(c.recovery_email, None);
    }
}
