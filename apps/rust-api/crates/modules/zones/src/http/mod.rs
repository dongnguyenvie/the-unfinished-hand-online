//! The HTTP layer: one file per operation, named after its `operationId` in snake_case.

mod enter_zone;
mod transfer_zone;

use std::sync::Arc;

use rb_kernel_http::{ModuleRouter, OpenApiRouter, routes};

use crate::app::UseCases;

/// The module's routes and their contract, the use cases applied as state.
pub fn router(cases: Arc<UseCases>) -> ModuleRouter {
    OpenApiRouter::new()
        .routes(routes!(enter_zone::enter_zone))
        .routes(routes!(transfer_zone::transfer_zone))
        // gen:operations
        .with_state(cases)
}
