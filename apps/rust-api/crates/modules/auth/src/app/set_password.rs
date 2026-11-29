use rb_kernel_core::AppError;
use rb_mod_auth_port::ClientMeta;

use super::UseCases;
use super::passwords::Revoke;
use crate::domain::{
    PASSWORD_MAX, check_password, is_synthetic_email, too_many_attempts, weak_password,
    wrong_current_password,
};

impl UseCases {
    /// Sets or changes the member's password from Settings (mmo.md §3.1). A member who has one
    /// must give it (wrong answers count towards the same lockout as sign-in); a member without
    /// one (an email-code or social account) adds it with the session alone. Every other session
    /// of the member ends.
    pub async fn set_password(
        &self,
        user_id: &str,
        session_id: &str,
        current: Option<&str>,
        new_password: &str,
        meta: &ClientMeta,
    ) -> Result<(), AppError> {
        let subject = format!("user:{user_id}");
        let credential = self.repo.credential_of(self.db.conn(), user_id).await?;
        if let Some(hash) = credential.as_ref().and_then(|c| c.password_hash.as_deref()) {
            self.assert_not_locked_out(&subject).await?;
            let given = current.unwrap_or_default();
            let ok = !given.is_empty()
                && given.chars().count() <= PASSWORD_MAX
                && self.verify_password(given, hash).await?;
            if !ok {
                if let Some(lock) = self.register_password_failure(&subject).await? {
                    return Err(too_many_attempts().with_retry_after(lock));
                }
                return Err(wrong_current_password());
            }
        }
        let username = credential.as_ref().and_then(|c| c.username.clone());
        let email = self
            .members
            .find(self.db.conn(), user_id)
            .await?
            .map(|m| m.email)
            .filter(|e| !is_synthetic_email(e));
        let personal: Vec<&str> = [username.as_deref(), email.as_deref()]
            .into_iter()
            .flatten()
            .collect();
        check_password(new_password, &personal).map_err(weak_password)?;
        let hash = self.hash_password(new_password).await?;
        self.store_password(user_id, &hash, Revoke::Others(session_id.to_owned()), meta)
            .await
    }
}

#[cfg(test)]
mod tests {
    use crate::app::testing::{Harness, member, session_row};
    use crate::domain::Credential;
    use rb_kernel_core::Clock;
    use rb_mod_auth_port::ClientMeta;

    fn meta() -> ClientMeta {
        ClientMeta {
            ip: "1.1.1.1".into(),
            user_agent: "test".into(),
        }
    }

    #[tokio::test]
    async fn needs_the_current_password() {
        let h = Harness::new();
        let now = h.clock.now();
        h.members.put(member("u1", "a@x.io", "ACTIVE"));
        let hash = h.cases.hash_password("pencil-and-ink").await.unwrap();
        h.repo.credentials.lock().unwrap().push(Credential {
            user_id: "u1".into(),
            username: Some("Ann_92".into()),
            password_hash: Some(hash),
            password_changed_at: Some(now),
            created_at: now,
            updated_at: now,
        });
        for current in [None, Some(""), Some("wrong-one-here")] {
            let e = h
                .cases
                .set_password("u1", "s1", current, "brush-and-ink", &meta())
                .await
                .unwrap_err();
            assert_eq!((e.status(), e.code()), (400, "INVALID_CREDENTIALS"));
        }
        // the new password is checked against the names of the account
        let e = h
            .cases
            .set_password("u1", "s1", Some("pencil-and-ink"), "a@x.io", &meta())
            .await
            .unwrap_err();
        assert_eq!(e.code(), "WEAK_PASSWORD");
        // two more misses lock (5 in all)
        for _ in 0..2 {
            let _ = h
                .cases
                .set_password("u1", "s1", Some("nope-nope"), "brush-and-ink", &meta())
                .await;
        }
        let e = h
            .cases
            .set_password("u1", "s1", Some("pencil-and-ink"), "brush-and-ink", &meta())
            .await
            .unwrap_err();
        assert_eq!(e.code(), "TOO_MANY_ATTEMPTS");
    }

    #[tokio::test]
    async fn adds_then_changes_and_ends_other_sessions() {
        let Some(h) = Harness::with_db() else {
            return;
        };
        h.members.put(member("u1", "a@x.io", "ACTIVE"));
        let keep = session_row(&h, "s1", "u1", "d1", "t1");
        let other = session_row(&h, "s2", "u1", "d2", "t2");
        h.repo.sessions.lock().unwrap().extend([keep, other]);
        // no password yet: the session is enough
        h.cases
            .set_password("u1", "s1", None, "pencil-and-ink", &meta())
            .await
            .unwrap();
        let actions: Vec<String> = h.audit.events().iter().map(|e| e.action.clone()).collect();
        assert_eq!(actions, ["member.password_set"]);
        h.cases
            .set_password("u1", "s1", Some("pencil-and-ink"), "brush-and-ink", &meta())
            .await
            .unwrap();
        assert_eq!(h.audit.events()[1].action, "member.password_changed");
        let sessions = h.repo.sessions.lock().unwrap().clone();
        let live: Vec<&str> = sessions
            .iter()
            .filter(|s| s.revoked_at.is_none())
            .map(|s| s.id.as_str())
            .collect();
        assert_eq!(live, ["s1"]);
    }
}
