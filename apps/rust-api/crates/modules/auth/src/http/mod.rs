//! The HTTP layer: one file per operation, named after its `operationId` in snake_case, each with
//! its handler and its query / path / body DTOs. `router` lists them; `rb_app` nests the result
//! under `/v1`.

mod accept_consent;
mod my_credentials;
mod my_sessions;
mod phone_countries;
mod refresh_session;
mod request_email_otp;
mod request_password_reset;
mod request_phone_otp;
mod reset_password;
mod revoke_session;
mod schemas;
mod set_password;
mod sign_in_with_apple;
mod sign_in_with_email_bypass;
mod sign_in_with_facebook;
mod sign_in_with_google;
mod sign_in_with_password;
mod sign_out;
mod sign_out_everywhere;
mod sign_up_with_email;
mod sign_up_with_username;
mod verify_email_otp;
mod verify_phone_otp;
mod wanderer_session;

use std::sync::Arc;

use rb_kernel_http::{ModuleRouter, OpenApiRouter, routes};

use crate::app::UseCases;

/// The module's routes and their contract, the use cases applied as state.
pub fn router(cases: Arc<UseCases>) -> ModuleRouter {
    OpenApiRouter::new()
        .routes(routes!(my_sessions::my_sessions))
        .routes(routes!(refresh_session::refresh_session))
        .routes(routes!(revoke_session::revoke_session))
        .routes(routes!(sign_out::sign_out))
        .routes(routes!(sign_out_everywhere::sign_out_everywhere))
        .routes(routes!(accept_consent::accept_consent))
        .routes(routes!(request_email_otp::request_email_otp))
        .routes(routes!(verify_email_otp::verify_email_otp))
        .routes(routes!(
            sign_in_with_email_bypass::sign_in_with_email_bypass
        ))
        .routes(routes!(sign_up_with_username::sign_up_with_username))
        .routes(routes!(sign_up_with_email::sign_up_with_email))
        .routes(routes!(sign_in_with_password::sign_in_with_password))
        .routes(routes!(request_password_reset::request_password_reset))
        .routes(routes!(reset_password::reset_password))
        .routes(routes!(set_password::set_password))
        .routes(routes!(my_credentials::my_credentials))
        .routes(routes!(phone_countries::phone_countries))
        .routes(routes!(request_phone_otp::request_phone_otp))
        .routes(routes!(verify_phone_otp::verify_phone_otp))
        .routes(routes!(sign_in_with_google::sign_in_with_google))
        .routes(routes!(sign_in_with_apple::sign_in_with_apple))
        .routes(routes!(sign_in_with_facebook::sign_in_with_facebook))
        .routes(routes!(wanderer_session::wanderer_session))
        // gen:operations
        .with_state(cases)
}
