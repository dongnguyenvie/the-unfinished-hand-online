use rb_kernel_core::AppError;
use rb_kernel_core::enums::Locale;
use rb_mod_auth_port::OtpChallenge;

use super::UseCases;
use super::otp::{OTP_TTL, OtpKind, hashed};
use crate::domain::reset_member_key;

/// What a reset challenge remembers: the member (empty for an unknown or unrecoverable
/// account, whose code is never mailed) and the identifier typed, a personal word of the new
/// password.
pub(crate) fn reset_value(user_id: &str, identifier: &str) -> String {
    format!("{user_id}\n{identifier}")
}

/// The member and the identifier of a stored reset value.
pub(crate) fn parse_reset_value(raw: &[u8]) -> (String, String) {
    let s = String::from_utf8_lossy(raw);
    let (user, ident) = s.split_once('\n').unwrap_or((&s, ""));
    (user.to_owned(), ident.to_owned())
}

impl UseCases {
    /// Starts a forgotten-password reset (mmo.md §3.1): a username or an email in one field. A
    /// member with a verified recovery address gets a `RESET` code there; any other identifier
    /// (unknown, or a username account without an email) gets the same challenge answer with no
    /// mail, so the answer names no account. The limits and cooldown are those of the email code.
    pub async fn request_password_reset(
        &self,
        identifier: &str,
        locale: Locale,
        ip: &str,
    ) -> Result<OtpChallenge, AppError> {
        let who = self.resolve_identifier(identifier).await?;
        let email = match &who.user_id {
            Some(id) => self.recovery_email(id).await?,
            None => None,
        };
        let (subject, user_id) = match (&email, &who.user_id) {
            (Some(e), Some(id)) => (e.clone(), id.clone()),
            _ if who.is_email => (who.normalized.clone(), String::new()),
            _ => (
                format!("reset-{}@unknown.invalid", hashed(&who.normalized)),
                String::new(),
            ),
        };
        let limits = Self::email_otp_limits(&subject, ip);
        let mail = email.is_some();
        let challenge = self
            .issue_otp_of(OtpKind::Reset, &subject, &limits, |id, code| async move {
                if mail {
                    self.mail_code(id, code, locale).await
                } else {
                    Ok(())
                }
            })
            .await?;
        self.cache
            .set(
                &reset_member_key(&challenge.challenge_id),
                reset_value(&user_id, &who.normalized).as_bytes(),
                OTP_TTL,
            )
            .await
            .map_err(AppError::internal)?;
        tracing::info!(mailed = mail, "password_reset_requested");
        Ok(challenge)
    }
}
