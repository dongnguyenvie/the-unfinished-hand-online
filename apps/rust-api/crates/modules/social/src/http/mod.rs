//! The HTTP layer: one file per operation, named after its `operationId` in snake_case.

mod accept_friend_request;
mod accept_guild_invite;
mod accept_party_invite;
mod admin_create_sanction;
mod admin_lift_sanction;
mod admin_resolve_report;
mod admin_social_reports;
mod admin_social_sanctions;
mod cancel_friend_request;
mod change_house;
mod character_chat_history;
mod character_friends;
mod character_house;
mod character_social;
mod create_guild;
mod create_party;
mod create_report;
mod decline_friend_request;
mod decline_guild_invite;
mod decline_party_invite;
mod get_guild;
mod get_party;
mod house_cup;
mod invite_guild;
mod invite_party;
mod kick_guild;
mod kick_party;
mod leave_guild;
mod leave_party;
mod lookup_character;
mod remove_friend;
mod schemas;
mod send_friend_request;
mod set_guild_rank;
mod sort_house;
mod update_guild;
mod update_party;

use std::sync::Arc;

use rb_kernel_http::{ModuleRouter, OpenApiRouter, routes};

use crate::app::UseCases;

/// The module's routes and their contract, the use cases applied as state.
pub fn router(cases: Arc<UseCases>) -> ModuleRouter {
    OpenApiRouter::new()
        .routes(routes!(create_party::create_party))
        .routes(routes!(get_party::get_party, update_party::update_party))
        .routes(routes!(invite_party::invite_party))
        .routes(routes!(accept_party_invite::accept_party_invite))
        .routes(routes!(decline_party_invite::decline_party_invite))
        .routes(routes!(leave_party::leave_party))
        .routes(routes!(kick_party::kick_party))
        .routes(routes!(create_guild::create_guild))
        .routes(routes!(get_guild::get_guild, update_guild::update_guild))
        .routes(routes!(invite_guild::invite_guild))
        .routes(routes!(accept_guild_invite::accept_guild_invite))
        .routes(routes!(decline_guild_invite::decline_guild_invite))
        .routes(routes!(leave_guild::leave_guild))
        .routes(routes!(kick_guild::kick_guild))
        .routes(routes!(set_guild_rank::set_guild_rank))
        .routes(routes!(sort_house::sort_house))
        .routes(routes!(change_house::change_house))
        .routes(routes!(character_house::character_house))
        .routes(routes!(house_cup::house_cup))
        .routes(routes!(create_report::create_report))
        .routes(routes!(admin_social_reports::admin_social_reports))
        .routes(routes!(admin_resolve_report::admin_resolve_report))
        .routes(routes!(
            admin_social_sanctions::admin_social_sanctions,
            admin_create_sanction::admin_create_sanction
        ))
        .routes(routes!(admin_lift_sanction::admin_lift_sanction))
        .routes(routes!(character_social::character_social))
        .routes(routes!(character_chat_history::character_chat_history))
        .routes(routes!(lookup_character::lookup_character))
        .routes(routes!(character_friends::character_friends))
        .routes(routes!(send_friend_request::send_friend_request))
        .routes(routes!(accept_friend_request::accept_friend_request))
        .routes(routes!(decline_friend_request::decline_friend_request))
        .routes(routes!(cancel_friend_request::cancel_friend_request))
        .routes(routes!(remove_friend::remove_friend))
        // gen:operations
        .with_state(cases)
}
