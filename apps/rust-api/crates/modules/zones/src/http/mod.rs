//! The HTTP layer: one file per operation, named after its `operationId` in snake_case.

mod arena_enter;
mod enter_zone;
mod list_online;
mod list_territories;
mod server_version;
mod transfer_zone;

use std::sync::Arc;

use rb_kernel_http::{ModuleRouter, OpenApiRouter, routes};

use crate::app::UseCases;

/// The module's routes and their contract, the use cases applied as state.
pub fn router(cases: Arc<UseCases>) -> ModuleRouter {
    OpenApiRouter::new()
        .routes(routes!(enter_zone::enter_zone))
        .routes(routes!(transfer_zone::transfer_zone))
        .routes(routes!(arena_enter::enter_arena))
        .routes(routes!(list_territories::list_territories))
        .routes(routes!(list_online::list_online))
        .routes(routes!(server_version::server_version))
        // gen:operations
        .with_state(cases)
}
