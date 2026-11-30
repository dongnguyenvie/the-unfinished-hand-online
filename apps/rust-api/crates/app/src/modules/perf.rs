//! Registration of `rb_mod_perf`: the audit of its refused staff reads goes through the admin
//! module's provider.

use std::sync::Arc;

use rb_kernel_platform::{Deps, Module};
use rb_mod_perf::PerfModule;

use crate::adapters::PerfAdmin;

pub(super) fn module(deps: &Deps) -> Box<dyn Module> {
    Box::new(PerfModule::new(deps, Arc::new(PerfAdmin::new(deps))))
}
