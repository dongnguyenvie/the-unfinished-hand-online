//! The debug kit's `/debug/*` routes (`docs/debug-kit.md`). Compiled in only with the
//! `debug-tools` cargo feature, served only with `DEBUG_TOOLS=1`, refused at boot when
//! `APP_ENV=production`, answered only to loopback peers, and every call is logged.
//!
//! The routes publish ops on `mmo:gm:<character_id>` (the game server runs them in the zone room
//! the character is in, and only when its own `DEBUG_TOOLS=1` is set) and read the one thing only
//! the API knows: the latest email OTP code of an address.
//!
//! This is separate from the admin GM commands (`/v1/.../gm/*`): those are staff features that ship;
//! these never do.

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use axum::extract::{ConnectInfo, Path, Query, Request, State};
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use rb_infra_cache::Cache;
use rb_infra_pubsub::PubSub;
use rb_infra_security::{hmac_sha256_hex, sha256_hex};
use rb_kernel_config::Config;
use rb_kernel_platform::Deps;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::AppRunError;

/// The op names the game server understands (`DebugOpDto` in `rb_game_ticket::mmo`).
const OPS: &[&str] = &[
    "setLevel",
    "addXp",
    "setGold",
    "giveItem",
    "giveMaterial",
    "dropLoot",
    "setTier",
    "setKeystone",
    "setFlag",
    "setQuest",
    "completeObjective",
    "teleport",
    "teleportArea",
    "zone",
    "dungeon",
    "exitZone",
    "spawn",
    "clearCooldowns",
    "god",
    "reset",
    "build",
    "warp",
    "heal",
    "clearDrops",
    "ageDrops",
];

/// Named seeds: op lists run in order. The character must be online in a zone room.
const PRESETS: &[&str] = &[
    "fresh",
    "ch1-done",
    "lvl30-geared",
    "lvl60-tier3",
    "warden-wall",
    "warden-ledger",
    "warden-cinder",
    "emberwright-kiln",
    "emberwright-frost",
    "emberwright-storm",
    "glossator-guard",
    "glossator-red",
    "glossator-blank",
    "strider-needle",
    "strider-wind",
    "strider-bramble",
    "tamer-pack",
    "tamer-beast",
    "tamer-lash",
];

/// Every quest of chapter 1 (`content/quests/main.json`, `m1_*` and `m2_*`).
const CH1_QUESTS: &[&str] = &[
    "m1_01_wet_ink",
    "m1_02_swept_step",
    "m1_03_pells_page",
    "m1_04_first_line_warden",
    "m1_04_first_line_emberwright",
    "m1_04_first_line_strider",
    "m1_05_the_board",
    "m1_06_odettes_tonics",
    "m1_07_linnets_critique",
    "m1_08_the_stone",
    "m1_09_lines_in_the_plaza",
    "m1_10_the_cellar",
    "m2_01_blots",
    "m2_02_the_herald",
    "m2_03_through_the_keyhole",
    "m2_04_what_the_inkbound_are",
    "m2_05_heat_writing",
    "m2_06_gall_night_watch",
    "m2_06_plumb_tracing",
    "m2_06_whiting_bench",
    "m2_07_into_the_cellar",
    "m2_08_heart_of_the_cellar",
    "m2_09_the_mending",
    "m2_10_ask_your_master",
];

/// One worn item per slot (`content/item_bases.json`): a sword, a shield and the armour.
const GEAR: &[&str] = &[
    "sword", "shield", "hood", "plating", "gloves", "breeches", "boots", "amulet", "ring",
];

/// `DEBUG_TOOLS=1` on this process.
fn flag_on() -> bool {
    std::env::var("DEBUG_TOOLS").is_ok_and(|v| matches!(v.trim(), "1" | "true" | "on"))
}

/// Whether the routes are served: the env flag, refused in production.
pub fn check(cfg: &Config) -> Result<bool, AppRunError> {
    if !flag_on() {
        return Ok(false);
    }
    if cfg.is_production() {
        return Err(AppRunError::Build(
            "DEBUG_TOOLS=1 with APP_ENV=production: the debug kit never runs in production".into(),
        ));
    }
    tracing::warn!("DEBUG_TOOLS=1: /debug/* routes are ON (loopback only)");
    Ok(true)
}

struct Kit {
    pool: PgPool,
    cache: Arc<dyn Cache>,
    pubsub: Arc<dyn PubSub>,
    otp_secret: String,
}

type Shared = Arc<Kit>;
type Fail = (StatusCode, Json<Value>);
type Out = Result<Json<Value>, Fail>;

fn fail(code: StatusCode, msg: impl Into<String>) -> Fail {
    (code, Json(json!({ "error": msg.into() })))
}

fn internal(what: &str, e: impl std::fmt::Display) -> Fail {
    tracing::warn!(target: "debug_kit", what, error = %e, "debug route failed");
    fail(StatusCode::INTERNAL_SERVER_ERROR, format!("{what}: {e}"))
}

/// The router: merged into the app by [`crate::run`].
pub fn router(deps: &Deps) -> Router {
    let kit = Arc::new(Kit {
        pool: deps.db.pool().clone(),
        cache: Arc::clone(&deps.cache),
        pubsub: Arc::clone(&deps.pubsub),
        otp_secret: deps
            .config
            .auth
            .otp_secret
            .as_ref()
            .map(|s| s.expose().clone())
            .unwrap_or_default(),
    });
    Router::new()
        .route("/debug/ping", get(ping))
        .route("/debug/otp", get(otp))
        .route("/debug/otp/cooldown", post(otp_cooldown))
        .route("/debug/characters", get(characters))
        .route("/debug/characters/{id}/ops", post(ops))
        .route("/debug/characters/{id}/op/{name}", post(op))
        .route("/debug/characters/{id}/preset/{name}", post(preset))
        .route("/debug/unlock", post(unlock))
        .layer(middleware::from_fn(guard))
        .with_state(kit)
}

/// Loopback peers only; every call logged with its answer.
async fn guard(req: Request, next: Next) -> Response {
    let peer = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|c| c.0);
    let (method, path) = (req.method().clone(), req.uri().path().to_owned());
    if !peer.is_some_and(|p| p.ip().is_loopback()) {
        tracing::warn!(target: "debug_kit", ?peer, %method, %path, "debug call refused: not loopback");
        return fail(StatusCode::FORBIDDEN, "debug routes answer loopback only").into_response();
    }
    let res = next.run(req).await;
    tracing::info!(target: "debug_kit", %method, %path, status = res.status().as_u16(), "debug call");
    res
}

async fn ping() -> Json<Value> {
    Json(json!({ "debug": true, "ops": OPS, "presets": PRESETS }))
}

#[derive(Deserialize)]
struct EmailQuery {
    email: String,
}

/// The latest OTP code of an email: the cache holds only HMAC(secret, challengeId + code), so the
/// six digits are searched (a million hashes).
async fn otp(State(kit): State<Shared>, Query(q): Query<EmailQuery>) -> Out {
    let subject = q.email.trim().to_lowercase();
    let active = format!("otp:active:{}", sha256_hex(subject.as_bytes()));
    let id = kit
        .cache
        .get(&active)
        .await
        .map_err(|e| internal("cache", e))?
        .ok_or_else(|| fail(StatusCode::NOT_FOUND, "no open code for that email"))?;
    let id = String::from_utf8_lossy(&id).into_owned();
    let raw = kit
        .cache
        .get(&format!("otp:ch:{id}"))
        .await
        .map_err(|e| internal("cache", e))?
        .ok_or_else(|| fail(StatusCode::NOT_FOUND, "the challenge expired"))?;
    let stored: Value = serde_json::from_slice(&raw).map_err(|e| internal("challenge", e))?;
    let hash = stored["hash"].as_str().unwrap_or_default().to_owned();
    if kit.otp_secret.is_empty() {
        return Err(fail(StatusCode::CONFLICT, "AUTH_OTP_SECRET is not set"));
    }
    let secret = kit.otp_secret.clone();
    let cid = id.clone();
    let code = tokio::task::spawn_blocking(move || search_code(&secret, &cid, &hash))
        .await
        .map_err(|e| internal("search", e))?
        .ok_or_else(|| fail(StatusCode::NOT_FOUND, "no code matches the challenge"))?;
    Ok(Json(
        json!({ "email": subject, "challengeId": id, "code": code }),
    ))
}

/// `POST /debug/otp/cooldown {email}`: lifts the one-code-a-minute resend cooldown of an address, so a flow that signs
/// the same address in twice does not wait a minute between the codes (the cooldown's own rule is the API's and stays).
async fn otp_cooldown(State(kit): State<Shared>, Json(body): Json<EmailQuery>) -> Out {
    let subject = body.email.trim().to_lowercase();
    let hash = sha256_hex(subject.as_bytes());
    let (gate, at) = (format!("otp:cd:{hash}"), format!("otp:cdat:{hash}"));
    kit.cache
        .delete(&[gate.as_str(), at.as_str()])
        .await
        .map_err(|e| internal("cache", e))?;
    Ok(Json(json!({ "email": subject, "cleared": true })))
}

/// The six-digit code whose `HMAC(secret, challengeId + code)` is `hash`: the million candidates are split between the
/// machine's cores (a debug build hashes slowly, and every e2e sign-in waits for this).
fn search_code(secret: &str, cid: &str, hash: &str) -> Option<String> {
    const CODES: u32 = 1_000_000;
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get().min(16)) as u32;
    let found = AtomicU32::new(CODES);
    std::thread::scope(|scope| {
        for first in 0..threads {
            let found = &found;
            scope.spawn(move || {
                let mut n = first;
                while n < CODES && found.load(Ordering::Relaxed) == CODES {
                    let msg = format!("{cid}{n:06}");
                    if hmac_sha256_hex(secret.as_bytes(), msg.as_bytes()) == hash {
                        found.store(n, Ordering::Relaxed);
                        return;
                    }
                    n += threads;
                }
            });
        }
    });
    let n = found.load(Ordering::Relaxed);
    (n < CODES).then(|| format!("{n:06}"))
}

#[derive(Deserialize)]
struct Unlock {
    email: String,
    class: String,
}

/// `POST /debug/unlock {email, class}`: opens a locked class (Cyborg) to an account, for as long
/// as this process runs.
async fn unlock(State(kit): State<Shared>, Json(body): Json<Unlock>) -> Out {
    let row = sqlx::query("SELECT id FROM users WHERE lower(email) = lower($1)")
        .bind(body.email.trim())
        .fetch_optional(&kit.pool)
        .await
        .map_err(|e| internal("database", e))?
        .ok_or_else(|| fail(StatusCode::NOT_FOUND, "no account with that email"))?;
    let user: Uuid = row.get("id");
    if !rb_mod_characters::debug_unlock_class(user, &body.class) {
        return Err(fail(StatusCode::BAD_REQUEST, "not a locked class"));
    }
    Ok(Json(json!({ "unlocked": body.class })))
}

/// The live characters of an account.
async fn characters(State(kit): State<Shared>, Query(q): Query<EmailQuery>) -> Out {
    let rows = sqlx::query(
        "SELECT c.id, c.name, c.class, c.level, c.xp, c.gold, c.zone_key, c.world_tier, c.realm, \
                (SELECT coalesce(json_agg(json_build_object('quest', q.quest, 'state', q.state, 'stage', q.stage) ORDER BY q.quest), '[]'::json) \
                   FROM character_quests q WHERE q.character_id = c.id)::text AS quests, \
                (SELECT count(*) FROM items i WHERE i.owner_kind = 0 AND i.owner_id = c.id) AS items \
         FROM characters c JOIN users u ON u.id = c.user_id \
         WHERE lower(u.email) = lower($1) AND c.deleted_at IS NULL ORDER BY c.created_at",
    )
    .bind(q.email.trim())
    .fetch_all(&kit.pool)
    .await
    .map_err(|e| internal("database", e))?;
    let list: Vec<Value> = rows
        .iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id"),
                "name": r.get::<String, _>("name"),
                "class": r.get::<String, _>("class"),
                "level": r.get::<i16, _>("level"),
                "xp": r.get::<i64, _>("xp"),
                "gold": r.get::<i64, _>("gold"),
                "quests": serde_json::from_str::<Value>(&r.get::<String, _>("quests")).unwrap_or(Value::Null),
                "items": r.get::<i64, _>("items"),
                "zoneKey": r.get::<String, _>("zone_key"),
                "worldTier": r.get::<i16, _>("world_tier"),
                "realm": r.get::<i16, _>("realm"),
            })
        })
        .collect();
    Ok(Json(json!({ "characters": list })))
}

fn character_id(raw: &str) -> Result<Uuid, Fail> {
    Uuid::parse_str(raw).map_err(|_| fail(StatusCode::BAD_REQUEST, "not a character id"))
}

/// An op object with a known name.
fn check_op(v: &Value) -> Result<(), Fail> {
    let name = v.get("op").and_then(Value::as_str).unwrap_or_default();
    if OPS.contains(&name) {
        Ok(())
    } else {
        Err(fail(
            StatusCode::BAD_REQUEST,
            format!("unknown op {name:?} (known: {})", OPS.join(", ")),
        ))
    }
}

/// Publishes `ops` in order on the character's GM channel.
async fn send(kit: &Kit, id: Uuid, ops: &[Value]) -> Out {
    let channel = format!("mmo:gm:{}", id.hyphenated());
    for op in ops {
        let bytes =
            serde_json::to_vec(&json!({ "debug": op })).map_err(|e| internal("encode", e))?;
        kit.pubsub
            .publish(&channel, &bytes)
            .await
            .map_err(|e| internal("publish", e))?;
        tracing::info!(target: "debug_kit", character = %id, op = %op, "debug op sent");
    }
    Ok(Json(json!({ "sent": ops.len(), "channel": channel })))
}

/// `POST /debug/characters/{id}/ops`: one op object, or `{"ops": [..]}`.
async fn ops(State(kit): State<Shared>, Path(id): Path<String>, Json(body): Json<Value>) -> Out {
    let id = character_id(&id)?;
    let list = match body.get("ops") {
        Some(Value::Array(a)) => a.clone(),
        _ => vec![body],
    };
    list.iter().try_for_each(check_op)?;
    send(&kit, id, &list).await
}

/// `POST /debug/characters/{id}/op/{name}`: the body's fields are the op's, the name is in the path.
async fn op(
    State(kit): State<Shared>,
    Path((id, name)): Path<(String, String)>,
    body: Option<Json<Value>>,
) -> Out {
    let id = character_id(&id)?;
    let mut v = body.map_or_else(|| json!({}), |Json(v)| v);
    let Some(obj) = v.as_object_mut() else {
        return Err(fail(StatusCode::BAD_REQUEST, "the body is a JSON object"));
    };
    obj.insert("op".into(), Value::String(name));
    check_op(&v)?;
    send(&kit, id, &[v]).await
}

fn preset_ops(name: &str) -> Option<Vec<Value>> {
    let mut v = vec![json!({"op": "reset"})];
    let ch1 = |v: &mut Vec<Value>| {
        v.push(json!({"op": "setFlag", "flag": "first_term_done", "on": true}));
        for q in CH1_QUESTS {
            v.push(json!({"op": "setQuest", "quest": q, "state": "done"}));
        }
    };
    let gear = |v: &mut Vec<Value>, ilvl: u16, rarity: u8| {
        for b in GEAR {
            v.push(
                json!({"op": "giveItem", "base": b, "ilvl": ilvl, "rarity": rarity, "equip": true}),
            );
        }
    };
    match name {
        "fresh" => {}
        "ch1-done" => {
            v.push(json!({"op": "setLevel", "level": 10}));
            ch1(&mut v);
            v.push(json!({"op": "setGold", "gold": 500}));
        }
        "lvl30-geared" => {
            v.push(json!({"op": "setLevel", "level": 30}));
            ch1(&mut v);
            v.push(json!({"op": "setFlag", "flag": "chapter_2", "on": true}));
            gear(&mut v, 30, 3);
            v.push(json!({"op": "setGold", "gold": 5000}));
        }
        // The others are the same hero with a finished build on it (`BUILDS` in the sim's debug kit).
        "lvl60-tier3" | "warden-wall" | "warden-ledger" | "warden-cinder" | "emberwright-kiln"
        | "emberwright-frost" | "emberwright-storm" | "strider-needle" | "strider-wind"
        | "strider-bramble" | "tamer-pack" | "tamer-beast" | "tamer-lash" | "glossator-guard"
        | "glossator-red" | "glossator-blank" => {
            v.push(json!({"op": "setLevel", "level": 60}));
            ch1(&mut v);
            for f in ["chapter_2", "chapter_3"] {
                v.push(json!({"op": "setFlag", "flag": f, "on": true}));
            }
            v.push(json!({"op": "setTier", "tier": 3}));
            gear(&mut v, 60, 4);
            v.push(json!({"op": "setGold", "gold": 50000}));
            if name != "lvl60-tier3" {
                v.push(json!({"op": "build", "build": name}));
            }
        }
        _ => return None,
    }
    v.push(json!({"op": "heal"}));
    Some(v)
}

/// `POST /debug/characters/{id}/preset/{name}`.
async fn preset(State(kit): State<Shared>, Path((id, name)): Path<(String, String)>) -> Out {
    let id = character_id(&id)?;
    let list = preset_ops(&name).ok_or_else(|| {
        fail(
            StatusCode::NOT_FOUND,
            format!("unknown preset {name:?} (known: {})", PRESETS.join(", ")),
        )
    })?;
    send(&kit, id, &list).await
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::{OPS, PRESETS, check_op, preset_ops};

    #[test]
    fn every_preset_is_made_of_known_ops() {
        for p in PRESETS {
            let ops = preset_ops(p).expect("preset exists");
            assert!(ops.iter().all(|o| check_op(o).is_ok()), "{p}");
        }
        assert!(preset_ops("nope").is_none());
        assert!(OPS.contains(&"warp"));
    }
}
