//! `rb_mod_social` consumes session revocation from `rb_mod_auth` when banning a user.

use std::sync::{Arc, OnceLock};

use async_trait::async_trait;
use rb_kernel_core::AppError;
use rb_kernel_platform::Deps;
use rb_mod_auth::AccountsProvider;
use rb_mod_social::app::SessionRevoker;

use super::{AuthAppConfig, AuthUsers};

pub struct SocialAuth {
    deps: Deps,
    accounts: OnceLock<Arc<AccountsProvider>>,
}

impl SocialAuth {
    pub fn new(deps: &Deps) -> Self {
        Self {
            deps: deps.clone(),
            accounts: OnceLock::new(),
        }
    }

    fn accounts(&self) -> &Arc<AccountsProvider> {
        self.accounts.get_or_init(|| {
            rb_mod_auth::accounts_provider(
                &self.deps,
                rb_mod_auth::Consumers {
                    members: Arc::new(AuthUsers::new(&self.deps)),
                    legal: Arc::new(AuthAppConfig::new(&self.deps)),
                },
            )
        })
    }
}

#[async_trait]
impl SessionRevoker for SocialAuth {
    async fn revoke_all_sessions(&self, user_id: &str) -> Result<(), AppError> {
        self.accounts().revoke_all_sessions(user_id).await
    }
}
