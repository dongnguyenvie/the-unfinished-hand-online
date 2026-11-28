//! `market`: `GET /v1/mmo/market` (§13.7, P21). Read-only, served from memory for 5 s; buying
//! and listing happen in the zone at a market clerk.

use std::sync::Arc;

use axum::extract::State;
use chrono::{DateTime, Utc};
use rb_kernel_core::{AppError, FieldError};
use rb_kernel_http::{HttpResult, Json, MemberAuth, Query};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use super::schemas::ItemBody;
use crate::app::{ListingView, MarketQuery, MarketSort, UseCases};

const LIMIT_MAX: u16 = 100;
const OFFSET_MAX: u32 = 10_000;

// The filters of `market`; a filter left out matches everything.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct MarketParams {
    /// 0 eternal, n season n
    #[serde(default)]
    realm: u16,
    /// Equipment slot kind: the `BaseSlot` index of the item base
    #[serde(default)]
    slot: Option<u8>,
    /// 0 common … 4 unique
    #[serde(default)]
    #[param(maximum = 4)]
    rarity: Option<u8>,
    #[serde(default)]
    ilvl_min: Option<u16>,
    /// An affix key the item must have
    #[serde(default)]
    #[param(max_length = 64)]
    affix: Option<String>,
    /// A `classes` key the item is for
    #[serde(default)]
    #[param(max_length = 32)]
    class: Option<String>,
    /// new (default), price_asc, price_desc, power
    #[serde(default)]
    sort: Option<String>,
    #[serde(default = "default_limit")]
    #[param(minimum = 1, maximum = 100, default = 50)]
    limit: u16,
    #[serde(default)]
    #[param(maximum = 10000)]
    offset: u32,
}

fn default_limit() -> u16 {
    50
}

fn invalid(location: &str, message: &str) -> AppError {
    AppError::validation([FieldError::new(location, message)])
}

fn filter(v: Option<String>, location: &str, max: usize) -> Result<Option<String>, AppError> {
    match v.filter(|s| !s.is_empty()) {
        Some(s) if s.len() > max => Err(invalid(location, "too long")),
        other => Ok(other),
    }
}

impl MarketParams {
    fn query(self) -> Result<MarketQuery, AppError> {
        let sort = match self.sort.as_deref().unwrap_or("new") {
            "new" => MarketSort::New,
            "price_asc" => MarketSort::PriceAsc,
            "price_desc" => MarketSort::PriceDesc,
            "power" => MarketSort::Power,
            _ => {
                return Err(invalid(
                    "query.sort",
                    "one of new, price_asc, price_desc, power",
                ));
            }
        };
        if self.rarity.is_some_and(|r| r > 4) {
            return Err(invalid("query.rarity", "0 to 4"));
        }
        if self.limit == 0 || self.limit > LIMIT_MAX {
            return Err(invalid("query.limit", "1 to 100"));
        }
        if self.offset > OFFSET_MAX {
            return Err(invalid("query.offset", "at most 10000"));
        }
        Ok(MarketQuery {
            realm: self.realm,
            slot_kind: self.slot,
            rarity: self.rarity,
            ilvl_min: self.ilvl_min,
            affix: filter(self.affix, "query.affix", 64)?,
            class: filter(self.class, "query.class", 32)?,
            sort,
            limit: self.limit,
            offset: self.offset,
        })
    }
}

// One open listing.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ListingBody {
    // The listing id: what `Action::Market{Buy}` names.
    id: String,
    seller: String,
    price: u64,
    power: u32,
    // The `BaseSlot` index of the item base.
    slot_kind: u8,
    item: ItemBody,
    expires_at: DateTime<Utc>,
}

impl From<&ListingView> for ListingBody {
    fn from(l: &ListingView) -> Self {
        Self {
            id: l.id.hyphenated().to_string(),
            seller: l.seller_name.clone(),
            price: l.price,
            power: l.power,
            slot_kind: l.slot_kind,
            item: (&l.item).into(),
            expires_at: l.expires_at,
        }
    }
}

// A page of open listings.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MarketOutputBody {
    listings: Vec<ListingBody>,
}

#[utoipa::path(
    get,
    path = "/mmo/market",
    operation_id = "market",
    tag = "characters",
    summary = "Browse the marketplace of a realm",
    security(("memberBearer" = [])),
    params(MarketParams),
    responses((status = 200, description = "OK", body = MarketOutputBody))
)]
pub(super) async fn market(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(_member): MemberAuth,
    Query(params): Query<MarketParams>,
) -> HttpResult<Json<MarketOutputBody>> {
    let page = cases.browse_market(&params.query()?).await?;
    Ok(Json(MarketOutputBody {
        listings: page.iter().map(Into::into).collect(),
    }))
}
