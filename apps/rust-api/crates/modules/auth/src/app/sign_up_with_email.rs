use rb_kernel_core::enums::Locale;
use rb_kernel_core::{AppError, validate};
use rb_mod_auth_port::OtpChallenge;

use super::UseCases;
use super::otp::OTP_TTL;
use crate::domain::{check_password, invalid_email, pending_password_key, weak_password};

impl UseCases {
    /// Signs up with an email and a password (mmo.md §3.1): the password is checked and hashed,
    /// then the address gets the usual code, and the hash waits for that challenge (as long as the
    /// code lives). `verifyEmailOtp` on the challenge signs in (or up) and sets the password. The
    /// answer is the same for a new and a known address, so it tells nobody which addresses have
    /// an account; for a known one, the verified code is proof enough to replace its password.
    pub async fn sign_up_with_email(
        &self,
        raw_email: &str,
        password: &str,
        locale: Locale,
        ip: &str,
    ) -> Result<OtpChallenge, AppError> {
        let email = validate::normalize_email(raw_email);
        if !validate::email(&email) {
            return Err(invalid_email());
        }
        check_password(password, &[&email]).map_err(weak_password)?;
        // Hashed before the code goes out, so a saturated pool spends no cooldown.
        let hash = self.hash_password(password).await?;
        let limits = Self::email_otp_limits(&email, ip);
        let challenge = self
            .issue_otp(&email, &limits, |id, code| self.mail_code(id, code, locale))
            .await?;
        self.cache
            .set(
                &pending_password_key(&challenge.challenge_id),
                hash.as_bytes(),
                OTP_TTL,
            )
            .await
            .map_err(AppError::internal)?;
        Ok(challenge)
    }
}

#[cfg(test)]
mod tests {
    use crate::app::testing::{Harness, sign_in_ctx};
    use crate::domain::pending_password_key;
    use rb_infra_cache::Cache;
    use rb_kernel_core::enums::Locale;

    #[tokio::test]
    async fn checks_then_mails_and_waits() {
        let h = Harness::new();
        let c = &h.cases;
        let e = c
            .sign_up_with_email("nope", "pencil-and-ink", Locale::En, "1.1.1.1")
            .await
            .unwrap_err();
        assert_eq!(e.code(), "INVALID_EMAIL");
        let e = c
            .sign_up_with_email("a@x.io", "short", Locale::En, "1.1.1.1")
            .await
            .unwrap_err();
        assert_eq!(e.code(), "WEAK_PASSWORD");
        // a weak password mails nothing
        assert!(h.mail.to("a@x.io").is_empty());
        let ch = c
            .sign_up_with_email(" A@X.io ", "pencil-and-ink", Locale::En, "1.1.1.1")
            .await
            .unwrap();
        assert_eq!(h.mail.to("a@x.io").len(), 1);
        let pending = h
            .cache
            .get(&pending_password_key(&ch.challenge_id))
            .await
            .unwrap()
            .unwrap();
        assert!(String::from_utf8_lossy(&pending).starts_with("$argon2id$"));
    }

    #[tokio::test]
    async fn verify_sets_the_password() {
        let Some(h) = Harness::with_db() else {
            return;
        };
        let ctx = sign_in_ctx("d1");
        let ch = h
            .cases
            .sign_up_with_email("a@x.io", "pencil-and-ink", Locale::En, "1.1.1.1")
            .await
            .unwrap();
        let code = h.mailed_code("a@x.io");
        let p = h
            .cases
            .verify_email_otp(&ch.challenge_id, &code, &ctx)
            .await
            .unwrap();
        assert!(p.is_new_user);
        let creds = h.repo.credentials.lock().unwrap().clone();
        assert_eq!(creds.len(), 1);
        assert_eq!(creds[0].user_id, p.user.id);
        assert_eq!(creds[0].username, None);
        assert!(
            h.audit
                .events()
                .iter()
                .any(|e| e.action == "member.password_set")
        );
        // the password now signs in
        let again = h
            .cases
            .sign_in_with_password("A@x.io", "pencil-and-ink", &sign_in_ctx("d2"))
            .await
            .unwrap();
        assert_eq!(again.user.id, p.user.id);
        // the hash was taken: no second use
        assert!(
            h.cache
                .get(&pending_password_key(&ch.challenge_id))
                .await
                .unwrap()
                .is_none()
        );
    }
}
