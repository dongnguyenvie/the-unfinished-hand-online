//! The HTTP layer: one file per operation, named after its `operationId` in snake_case.

mod admin_character_flags;
mod admin_flagged_characters;
mod admin_gm_give;
mod admin_gm_kick;
mod admin_gm_level;
mod admin_gm_teleport;
mod admin_gm_zone;
mod admin_review_character_flags;
mod character;
mod character_mail;
mod character_name_availability;
mod character_season;
mod claim_season_goal;
mod create_character;
mod current_season;
mod delete_character;
mod ladder;
mod list_characters;
mod market;
mod schemas;
mod wanderer_demand;
mod wanderer_reset;
mod wanderer_setup;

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
        .routes(routes!(ladder::ladder))
        .routes(routes!(current_season::current_season))
        .routes(routes!(character_season::character_season))
        .routes(routes!(claim_season_goal::claim_season_goal))
        .routes(routes!(admin_flagged_characters::admin_flagged_characters))
        .routes(routes!(admin_character_flags::admin_character_flags))
        .routes(routes!(
            admin_review_character_flags::admin_review_character_flags
        ))
        .routes(routes!(admin_gm_give::admin_gm_give))
        .routes(routes!(admin_gm_teleport::admin_gm_teleport))
        .routes(routes!(admin_gm_kick::admin_gm_kick))
        .routes(routes!(admin_gm_level::admin_gm_level))
        .routes(routes!(admin_gm_zone::admin_gm_zone))
        .routes(routes!(wanderer_demand::wanderer_demand))
        .routes(routes!(wanderer_setup::wanderer_setup))
        .routes(routes!(wanderer_reset::wanderer_reset))
        // gen:operations
        .with_state(cases)
}
