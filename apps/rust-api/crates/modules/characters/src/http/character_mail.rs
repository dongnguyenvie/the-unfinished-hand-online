//! `characterMail`: `GET /v1/mmo/characters/{id}/mail` (§13.7, P21). The unclaimed mail of one
//! of my characters; it is taken in the zone at a mailbox (`Action::MailTake`).

use std::sync::Arc;

use axum::extract::State;
use chrono::{DateTime, Utc};
use rb_game_ticket::mmo::{MailDto, MailKind};
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Serialize;
use utoipa::ToSchema;

use super::schemas::ItemBody;
use crate::app::UseCases;

// One unclaimed mail.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MailBody {
    id: String,
    // market_sale, market_purchase, market_return, refund, season, gm, event_reward
    kind: String,
    gold: u64,
    items: Vec<ItemBody>,
    // A listing id, `hold:<id>`, `trade:<id>` …
    #[schema(required = true)]
    reference: Option<String>,
    expires_at: Option<DateTime<Utc>>,
}

fn kind_name(code: u8) -> &'static str {
    match MailKind::from_code(i16::from(code)) {
        Some(MailKind::MarketSale) => "market_sale",
        Some(MailKind::MarketPurchase) => "market_purchase",
        Some(MailKind::MarketReturn) => "market_return",
        Some(MailKind::Refund) => "refund",
        Some(MailKind::Season) => "season",
        Some(MailKind::Gm) => "gm",
        Some(MailKind::EventReward) | None => "event_reward",
    }
}

impl From<&MailDto> for MailBody {
    fn from(m: &MailDto) -> Self {
        Self {
            id: m.id.clone(),
            kind: kind_name(m.kind).to_owned(),
            gold: m.gold,
            items: m.items.iter().map(Into::into).collect(),
            reference: m.reference.clone(),
            expires_at: i64::try_from(m.expires_unix_ms)
                .ok()
                .and_then(DateTime::from_timestamp_millis),
        }
    }
}

// The unclaimed mail of a character, oldest first.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CharacterMailOutputBody {
    mail: Vec<MailBody>,
}

#[utoipa::path(
    get,
    path = "/mmo/characters/{id}/mail",
    operation_id = "characterMail",
    tag = "characters",
    summary = "Unclaimed mail of one of my characters",
    security(("memberBearer" = [])),
    params(("id" = String, Path, description = "The character id")),
    responses((status = 200, description = "OK", body = CharacterMailOutputBody))
)]
pub(super) async fn character_mail(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(id): Path<String>,
) -> HttpResult<Json<CharacterMailOutputBody>> {
    let mail = cases.mail_of(&member.user_id, &id).await?;
    Ok(Json(CharacterMailOutputBody {
        mail: mail.iter().map(Into::into).collect(),
    }))
}
