//! Registration of `rb_mod_characters` (`docs/specs/mmo.md` §4).

use std::sync::Arc;

use rb_kernel_platform::{Deps, Module};
use rb_mod_characters::CharactersModule;

use crate::adapters::{CharactersAdmin, CharactersSocial};

pub(super) fn module(deps: &Deps) -> Box<dyn Module> {
    Box::new(CharactersModule::with_social(
        deps,
        Arc::new(CharactersSocial::new()),
        Arc::new(CharactersAdmin::new(deps)),
    ))
}
