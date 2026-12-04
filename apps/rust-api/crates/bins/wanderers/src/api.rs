//! The REST side of a wanderer: the service routes (`/v1/internal/wanderers/*`, with
//! `X-Wanderers-Key`) and the calls a player's client makes (`/v1/mmo/characters`, `/mmo/enter`,
//! `/mmo/transfer`), as in `rb_bin_loadbot`.

use std::time::Duration;

use base64::Engine as _;
use serde_json::{Value, json};

/// `rb_kernel_http::SERVICE_KEY_HEADER` (this bin is on the game side and does not link it).
const KEY_HEADER: &str = "x-wanderers-key";

/// One REST call that did not answer 2xx (or did not answer).
#[derive(Debug)]
pub struct ApiError {
    pub status: u16,
    pub what: String,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.what, self.status)
    }
}

pub type Result<T> = std::result::Result<T, ApiError>;

/// A ticket from `/mmo/enter` or `/mmo/transfer`.
#[derive(Clone, Debug)]
pub struct Entry {
    pub server_url: String,
    pub ticket: Vec<u8>,
    pub zone_key: String,
}

/// A character of the wanderer's account, as the select screen lists it.
#[derive(Clone, Debug)]
pub struct Char {
    pub id: String,
    pub name: String,
    pub realm: u16,
    pub level: u16,
    /// Unix seconds.
    pub created_s: i64,
}

/// Where and as what a character enters next.
#[derive(Clone, Copy, Debug)]
pub struct Setup<'a> {
    pub level: u16,
    pub zone: &'a str,
    pub at: (f32, f32),
    /// Of the hostile faction (mmo.md §11.9).
    pub scraper: bool,
}

/// A real player in the world now (`GET /internal/wanderers/demand`).
#[derive(Clone, Debug)]
pub struct Player {
    pub realm: u16,
    pub level: u16,
    pub zone_key: String,
    pub x: f32,
    pub z: f32,
}

#[derive(Clone)]
pub struct Api {
    http: reqwest::Client,
    root: String,
    key: String,
}

impl Api {
    pub fn new(root: &str, key: &str) -> std::result::Result<Self, String> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self {
            http,
            root: root.trim_end_matches('/').to_owned(),
            key: key.to_owned(),
        })
    }

    async fn call(
        &self,
        method: reqwest::Method,
        path: &str,
        token: Option<&str>,
        body: Option<Value>,
    ) -> Result<Value> {
        let url = format!("{}{path}", self.root);
        let mut rq = self
            .http
            .request(method, &url)
            .header(KEY_HEADER, &self.key);
        if let Some(t) = token {
            rq = rq.bearer_auth(t);
        }
        if let Some(b) = body {
            rq = rq.json(&b);
        }
        let what = |status: u16, e: String| ApiError {
            status,
            what: format!("{path}: {e}"),
        };
        let res = rq.send().await.map_err(|e| what(0, e.to_string()))?;
        let status = res.status().as_u16();
        let text = res.text().await.map_err(|e| what(status, e.to_string()))?;
        if !(200..300).contains(&status) {
            let short: String = text.chars().take(200).collect();
            return Err(what(status, short));
        }
        if text.is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&text).map_err(|e| what(status, e.to_string()))
    }

    /// The players in the world (seen in the last `window_s` seconds and online now).
    pub async fn demand(&self, window_s: u32) -> Result<Vec<Player>> {
        let r = self
            .call(
                reqwest::Method::GET,
                &format!("/v1/internal/wanderers/demand?windowS={window_s}"),
                None,
                None,
            )
            .await?;
        Ok(r["players"]
            .as_array()
            .map(|p| {
                p.iter()
                    .filter_map(|p| {
                        Some(Player {
                            realm: u16::try_from(p["realm"].as_u64()?).ok()?,
                            level: u16::try_from(p["level"].as_u64()?).ok()?,
                            zone_key: p["zoneKey"].as_str()?.to_owned(),
                            x: p["x"].as_f64()? as f32,
                            z: p["z"].as_f64()? as f32,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default())
    }

    /// A session of slot `slot`'s account (made the first time): its access token.
    pub async fn session(&self, slot: u16) -> Result<String> {
        let r = self
            .call(
                reqwest::Method::POST,
                "/v1/internal/wanderers/session",
                None,
                Some(json!({
                    "slot": slot,
                    "device": { "deviceId": device_id(slot), "platform": "WEB" },
                })),
            )
            .await?;
        r["session"]["accessToken"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| missing("/v1/internal/wanderers/session", "session.accessToken"))
    }

    pub async fn characters(&self, token: &str) -> Result<Vec<Char>> {
        let r = self
            .call(
                reqwest::Method::GET,
                "/v1/mmo/characters",
                Some(token),
                None,
            )
            .await?;
        Ok(r["characters"]
            .as_array()
            .map(|c| c.iter().filter_map(char_of).collect())
            .unwrap_or_default())
    }

    /// A new character; `seasonal` puts it in the season open now.
    pub async fn create(
        &self,
        token: &str,
        name: &str,
        class: &str,
        look: (&str, &str),
        seasonal: bool,
    ) -> Result<Char> {
        let r = self
            .call(
                reqwest::Method::POST,
                "/v1/mmo/characters",
                Some(token),
                Some(json!({
                    "name": name,
                    "class": class,
                    "look": { "tunic": look.0, "hair": look.1 },
                    "seasonal": seasonal,
                })),
            )
            .await?;
        let c = if r["character"].is_object() {
            &r["character"]
        } else {
            &r
        };
        char_of(c).ok_or_else(|| missing("/v1/mmo/characters", "character"))
    }

    pub async fn setup(&self, token: &str, character: &str, setup: &Setup<'_>) -> Result<()> {
        self.call(
            reqwest::Method::POST,
            &format!("/v1/internal/wanderers/characters/{character}/setup"),
            Some(token),
            Some(setup_body(setup)),
        )
        .await
        .map(|_| ())
    }

    /// Deletes every character of the account: how many went.
    pub async fn reset(&self, token: &str) -> Result<u64> {
        let r = self
            .call(
                reqwest::Method::POST,
                "/v1/internal/wanderers/reset",
                Some(token),
                Some(json!({})),
            )
            .await?;
        Ok(r["removed"].as_u64().unwrap_or(0))
    }

    pub async fn enter(&self, token: &str, character: &str) -> Result<Entry> {
        let r = self
            .call(
                reqwest::Method::POST,
                "/v1/mmo/enter",
                Some(token),
                Some(json!({ "characterId": character })),
            )
            .await?;
        entry(&r, "/v1/mmo/enter")
    }

    /// Trades a `ZoneTransfer` token; a 409 (a save in flight) is retried as the web client does.
    pub async fn transfer(&self, token: &str, transfer: &str) -> Result<Entry> {
        let mut tries = 0;
        loop {
            match self
                .call(
                    reqwest::Method::POST,
                    "/v1/mmo/transfer",
                    Some(token),
                    Some(json!({ "token": transfer })),
                )
                .await
            {
                Ok(r) => return entry(&r, "/v1/mmo/transfer"),
                Err(e) if e.status == 409 && tries < 6 => {
                    tries += 1;
                    tokio::time::sleep(Duration::from_millis(500)).await;
                }
                Err(e) => return Err(e),
            }
        }
    }
}

/// The setup body. `scraper` is sent only for a Scraper: a plain wanderer's body stays as it
/// was.
fn setup_body(s: &Setup<'_>) -> Value {
    let mut body = json!({ "level": s.level, "zone": s.zone, "x": s.at.0, "z": s.at.1 });
    if s.scraper {
        body["scraper"] = Value::Bool(true);
    }
    body
}

fn char_of(c: &Value) -> Option<Char> {
    let created = c["createdAt"].as_str()?;
    Some(Char {
        id: c["id"].as_str()?.to_owned(),
        name: c["name"].as_str()?.to_owned(),
        realm: u16::try_from(c["realm"].as_u64()?).ok()?,
        level: u16::try_from(c["level"].as_u64()?).ok()?,
        created_s: chrono::DateTime::parse_from_rfc3339(created)
            .ok()?
            .timestamp(),
    })
}

fn missing(path: &str, field: &str) -> ApiError {
    ApiError {
        status: 200,
        what: format!("{path}: no {field} in the answer"),
    }
}

fn entry(r: &Value, path: &str) -> Result<Entry> {
    let ticket = r["ticket"]
        .as_str()
        .and_then(|t| {
            base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(t.trim_end_matches('='))
                .ok()
        })
        .ok_or_else(|| missing(path, "ticket"))?;
    Ok(Entry {
        server_url: r["serverUrl"]
            .as_str()
            .ok_or_else(|| missing(path, "serverUrl"))?
            .to_owned(),
        ticket,
        zone_key: r["zone"]["key"].as_str().unwrap_or_default().to_owned(),
    })
}

/// A stable RFC 4122 (version 4 layout) device id per slot.
fn device_id(slot: u16) -> String {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    let mut b = [0u8; 16];
    for (i, out) in b.iter_mut().enumerate() {
        h = (h ^ u64::from(slot) ^ (i as u64) << 16).wrapping_mul(0x0100_0000_01b3);
        *out = (h >> 32) as u8;
    }
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_ids_are_stable_v4() {
        let d = device_id(3);
        assert_eq!(d.len(), 36);
        assert_eq!(&d[14..15], "4");
        assert_eq!(d, device_id(3));
        assert_ne!(d, device_id(4));
    }

    #[test]
    fn only_a_scraper_says_so_in_its_setup() {
        let plain = Setup {
            level: 12,
            zone: "ow:1:1",
            at: (1000.0, 990.0),
            scraper: false,
        };
        assert!(setup_body(&plain).get("scraper").is_none());
        let scraper = Setup {
            scraper: true,
            ..plain
        };
        assert_eq!(setup_body(&scraper)["scraper"], json!(true));
        assert_eq!(setup_body(&scraper)["level"], json!(12));
    }

    #[test]
    fn characters_parse() {
        let v = json!({
            "id": "a", "name": "Bao Ngoc", "realm": 0, "level": 7,
            "createdAt": "2026-11-28T10:00:00Z"
        });
        let c = char_of(&v);
        assert_eq!(c.as_ref().map(|c| c.level), Some(7));
        assert_eq!(c.map(|c| c.created_s), Some(1_795_860_000));
    }
}
