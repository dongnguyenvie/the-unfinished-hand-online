//! Registration of `rb_mod_characters` (`docs/specs/mmo.md` §4).

use rb_kernel_platform::{Deps, Module};
use rb_mod_characters::CharactersModule;

pub(super) fn module(deps: &Deps) -> Box<dyn Module> {
    Box::new(CharactersModule::new(deps))
}
