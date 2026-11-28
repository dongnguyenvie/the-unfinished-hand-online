//! Registration of `rb_mod_zones` (`docs/specs/mmo.md` §4.3, §6.4, P9).

use std::sync::Arc;

use rb_kernel_platform::{Deps, Module};
use rb_mod_zones::{Consumers, ZonesModule};

use crate::adapters::{ZonesCharacters, ZonesSocial};

pub(super) fn module(deps: &Deps) -> Box<dyn Module> {
    Box::new(ZonesModule::new(
        deps,
        Consumers {
            leases: Arc::new(ZonesCharacters::new(deps)),
            cup: Arc::new(ZonesSocial::new()),
        },
    ))
}
