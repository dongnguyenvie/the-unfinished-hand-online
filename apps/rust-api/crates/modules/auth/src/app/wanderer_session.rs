//! The wanderers service's sign-in (issue 116, docs/decisions.md): one account per wanderer slot,
//! found by a reserved username (`wanderer.<slot>`, a shape [`crate::domain::check_username`]
//! refuses, so no player can take or sign in with it) and created on first use with the current
//! consent pair, no password and no analytics event.

use rb_kernel_core::enums::MemberStatus;
use rb_kernel_core::{AppError, ids};
use rb_mod_auth_port::AuthPayload;
use rb_mod_users_port::{AuthMember, CreateAuthMemberError};

use super::UseCases;
use super::sign_in::{SignInContext, consent_rows};
use crate::domain::{Credential, username_key, username_user_email};

/// The method of the session log line.
const WANDERER_METHOD: &str = "wanderer";

/// The highest slot the service may ask for.
pub const WANDERER_SLOTS: u16 = 512;

impl UseCases {
    /// `WANDERERS_KEY`, empty when the service is not configured.
    pub fn wanderers_key(&self) -> &str {
        &self.settings.wanderers_key
    }

    /// Opens a session for wanderer `slot`, creating its account the first time.
    pub async fn wanderer_session(
        &self,
        slot: u16,
        mut sc: SignInContext,
    ) -> Result<AuthPayload, AppError> {
        if self.settings.wanderers_key.is_empty() {
            return Err(AppError::not_found("not found"));
        }
        if slot >= WANDERER_SLOTS {
            return Err(AppError::bad_request("BAD_REQUEST", "slot out of range"));
        }
        let username = format!("wanderer.{slot:04}");
        let key = username_key(&username);
        if let Some(user_id) = self.repo.user_id_by_username(self.db.conn(), &key).await?
            && let Some(member) = self.members.find(self.db.conn(), &user_id).await?
        {
            return self
                .open_session(&member, false, WANDERER_METHOD, &sc)
                .await;
        }
        if sc.consent.is_none() {
            sc.consent = Some(self.consents.current().await?);
        }
        let Some(versions) = sc.consent.as_ref() else {
            return Err(AppError::internal("wanderers: no consent pair"));
        };
        let now = self.clock.now();
        let id = ids::new_string();
        let member = AuthMember {
            id: id.clone(),
            email: username_user_email(&id),
            phone: None,
            name: None,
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
            password_hash: None,
            password_changed_at: None,
            created_at: now,
            updated_at: now,
        };
        let rows = consent_rows(&id, versions, &sc, now);
        let mut tx = self.db.begin().await?;
        self.members
            .create(tx.conn(), &member)
            .await
            .map_err(|e| match e {
                CreateAuthMemberError::Conflict => {
                    AppError::conflict("CONFLICT", "wanderer account exists")
                }
                CreateAuthMemberError::Other(e) => e,
            })?;
        self.repo.insert_credential(tx.conn(), &credential).await?;
        self.repo.create_consents(tx.conn(), &rows).await?;
        self.audit_member(
            &mut tx,
            "member.wanderer_created",
            &id,
            &sc.meta,
            Some(serde_json::json!({ "slot": slot })),
        )
        .await?;
        tx.commit().await?;
        self.open_session(&member, false, WANDERER_METHOD, &sc)
            .await
    }
}
