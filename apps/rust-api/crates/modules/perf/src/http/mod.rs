//! The HTTP layer: one file per operation, named after its `operationId` in snake_case. `router`
//! lists them; `rb_app` nests the result under `/v1`.

mod admin_perf_summary;
mod perf_report;

use std::sync::Arc;

use rb_kernel_http::{ModuleRouter, OpenApiRouter, routes};

use crate::app::UseCases;

/// The module's routes and their contract, the use cases applied as state.
pub fn router(cases: Arc<UseCases>) -> ModuleRouter {
    OpenApiRouter::new()
        .routes(routes!(perf_report::perf_report))
        .routes(routes!(admin_perf_summary::admin_perf_summary))
        .with_state(cases)
}
