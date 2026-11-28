//! `createCharacter`: `POST /v1/mmo/characters`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{HttpResult, Json, MemberAuth};
use serde::Deserialize;
use utoipa::ToSchema;

use super::schemas::CharacterBody;
use crate::app::{CreateCharacter, UseCases};

// The look of a new character: content keys of the `looks` table.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateCharacterLookInput {
    tunic: String,
    hair: String,
    // A `looks` key of kind face; leave out for the first face.
    #[serde(default)]
    face: String,
    // A `looks` key of kind hair_style; leave out for the classic cut.
    #[serde(default)]
    hair_style: String,
    // A creatable `looks` key of kind cloak; leave out for none.
    #[serde(default)]
    cloak: String,
}

// A new character: name, class, look and realm. It starts in Hearthmere with its class's kit.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateCharacterInput {
    // 3–16 letters; one space, ' or - may join two letters. Unique, ignoring case.
    name: String,
    // A creatable `classes` key (`warden`).
    class: String,
    look: CreateCharacterLookInput,
    // True: the character starts in the season open now (its realm) instead of the eternal
    // realm, and moves to the eternal realm when the season ends. NO_SEASON when none is open.
    #[serde(default)]
    seasonal: bool,
}

#[utoipa::path(
    post,
    path = "/mmo/characters",
    operation_id = "createCharacter",
    tag = "characters",
    summary = "Create a character",
    security(("memberBearer" = [])),
    request_body = CreateCharacterInput,
    responses((status = 201, description = "Created", body = CharacterBody))
)]
pub(super) async fn create_character(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Json(body): Json<CreateCharacterInput>,
) -> HttpResult<(StatusCode, Json<CharacterBody>)> {
    let row = cases
        .create(
            &member.user_id,
            CreateCharacter {
                name: &body.name,
                class: &body.class,
                tunic: &body.look.tunic,
                hair: &body.look.hair,
                face: &body.look.face,
                hair_style: &body.look.hair_style,
                cloak: &body.look.cloak,
                seasonal: body.seasonal,
            },
        )
        .await?;
    Ok((StatusCode::CREATED, Json(row.into())))
}
