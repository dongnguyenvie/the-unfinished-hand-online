//! `adminGmGive`: `POST /v1/admin/characters/{id}/gm/give` (mmo.md §16.4, P31). Gold and plain items by mail; audited.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_core::enums::PermissionKey;
use rb_kernel_http::{AdminAuth, HttpResult, Json, Path, RequestContext};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::schemas::staff;
use crate::app::UseCases;
use crate::domain::GiftItem;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AdminGmGiveItem {
    // An `item_bases` key.
    pub base: String,
    // 1 to 60.
    pub ilvl: u16,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AdminGmGiveInput {
    #[serde(default)]
    pub gold: u64,
    // At most 8; common, without affixes.
    #[serde(default)]
    pub items: Vec<AdminGmGiveItem>,
    // For the audit log.
    pub reason: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AdminGmGiveOutputBody {
    mail_id: String,
}

#[utoipa::path(
    post,
    path = "/admin/characters/{id}/gm/give",
    operation_id = "adminGmGive",
    tag = "admin-characters",
    summary = "Give a character gold and items by mail",
    security(("adminBearer" = [])),
    params(("id" = String, Path, description = "The character id")),
    request_body = AdminGmGiveInput,
    responses((status = 201, description = "Created", body = AdminGmGiveOutputBody))
)]
pub(super) async fn admin_gm_give(
    State(cases): State<Arc<UseCases>>,
    AdminAuth(admin): AdminAuth,
    ctx: RequestContext,
    Path(id): Path<String>,
    Json(body): Json<AdminGmGiveInput>,
) -> HttpResult<(StatusCode, Json<AdminGmGiveOutputBody>)> {
    let staff = staff(&admin, ctx);
    cases
        .require(&admin, &staff, "adminGmGive", PermissionKey::AdminWrite)
        .await?;
    let items: Vec<GiftItem> = body
        .items
        .into_iter()
        .map(|i| GiftItem {
            base: i.base,
            ilvl: i.ilvl,
        })
        .collect();
    let mail = cases
        .gm_give(&staff, &id, body.gold, &items, &body.reason)
        .await?;
    let mail_id = mail.hyphenated().to_string();
    Ok((StatusCode::CREATED, Json(AdminGmGiveOutputBody { mail_id })))
}
