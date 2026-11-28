//! The HTTP layer: one file per operation, named after its `operationId` in snake_case.

mod character;
mod character_mail;
mod character_name_availability;
mod create_character;
mod delete_character;
mod list_characters;
mod market;
mod schemas;

use std::sync::Arc;

use rb_kernel_http::{ModuleRouter, OpenApiRouter, routes};

use crate::app::UseCases;

/// The module's routes and their contract, the use cases applied as state.
pub fn router(cases: Arc<UseCases>) -> ModuleRouter {
    OpenApiRouter::new()
        .routes(routes!(
            list_characters::list_characters,
            create_character::create_character
        ))
        .routes(routes!(
            character::character,
            delete_character::delete_character
        ))
        .routes(routes!(
            character_name_availability::character_name_availability
        ))
        .routes(routes!(character_mail::character_mail))
        .routes(routes!(market::market))
        // gen:operations
        .with_state(cases)
}
