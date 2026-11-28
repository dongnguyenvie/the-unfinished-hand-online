//! Registration of `rb_mod_social` (`docs/specs/mmo.md` §11, P13).

use std::sync::Arc;

use rb_kernel_platform::{Deps, Module};
use rb_mod_social::{Consumers, SocialModule};

use crate::adapters::{SocialAdmin, SocialAuth, SocialCharacters};

pub(super) fn module(deps: &Deps) -> Box<dyn Module> {
    Box::new(SocialModule::new(
        deps,
        Consumers {
            chars: Arc::new(SocialCharacters::new(deps)),
            auth: Arc::new(SocialAuth::new(deps)),
            audit: Arc::new(SocialAdmin::new(deps)),
        },
    ))
}
