//! The REST side of a zone bot: sign-in through the e-mail code (read from the debug kit's
//! `/debug/otp`, no inbox), a character, `/v1/mmo/enter` and `/v1/mmo/transfer`, the market
//! browse, and the debug kit's ops. The same calls the web client makes (`zone-travel.ts`,
//! `scripts/e2e/lib/api.mjs`).

use std::time::Duration;

use base64::Engine as _;
use serde_json::{Value, json};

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

type Result<T> = std::result::Result<T, ApiError>;

/// A ticket from `/mmo/enter` or `/mmo/transfer` (`ZoneTicketBody`).
#[derive(Clone, Debug)]
pub struct Entry {
    pub server_url: String,
    pub ticket: Vec<u8>,
    pub zone_key: String,
    pub instance_id: String,
}

/// One open listing of `/mmo/market`.
#[derive(Clone, Copy, Debug)]
pub struct Listing {
    pub id: [u8; 16],
    pub price: u32,
}

#[derive(Clone)]
pub struct Api {
    http: reqwest::Client,
    /// `http://host:port`, without `/v1`.
    root: String,
}

/// A signed-in account: its token and the client address it claims (`X-Forwarded-For`, so the
/// per-address limits of a real crowd apply per bot; needs `TRUST_PROXY_HOPS=1`).
#[derive(Clone)]
pub struct Account {
    pub token: String,
    pub xff: String,
}

impl Api {
    pub fn new(root: &str) -> std::result::Result<Self, String> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .pool_max_idle_per_host(64)
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self {
            http,
            root: root.trim_end_matches('/').to_owned(),
        })
    }

    async fn call(
        &self,
        method: reqwest::Method,
        path: &str,
        account: Option<&Account>,
        xff: Option<&str>,
        body: Option<Value>,
    ) -> Result<Value> {
        let url = format!("{}{path}", self.root);
        let mut rq = self.http.request(method, &url);
        if let Some(a) = account {
            rq = rq.bearer_auth(&a.token);
        }
        if let Some(x) = xff.or(account.map(|a| a.xff.as_str())) {
            rq = rq.header("x-forwarded-for", x);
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

    async fn get(&self, path: &str, account: Option<&Account>) -> Result<Value> {
        self.call(reqwest::Method::GET, path, account, None, None)
            .await
    }

    async fn post(&self, path: &str, account: Option<&Account>, body: Value) -> Result<Value> {
        self.call(reqwest::Method::POST, path, account, None, Some(body))
            .await
    }

    /// `GET /debug/ping`: the debug kit is on.
    pub async fn debug_ping(&self) -> Result<()> {
        self.get("/debug/ping", None).await.map(|_| ())
    }

    /// The e-mail code flow; consent to the current legal documents when they exist.
    pub async fn sign_in(&self, email: &str, xff: &str) -> Result<Account> {
        let r = self
            .call(
                reqwest::Method::POST,
                "/v1/auth/email-otp",
                None,
                Some(xff),
                Some(json!({ "email": email, "locale": "en" })),
            )
            .await?;
        let challenge = str_at(&r, &["challenge", "challengeId"])?;
        let otp = self
            .get(&format!("/debug/otp?email={}", encode(email)), None)
            .await?;
        let code = str_at(&otp, &["code"])?;
        let mut consent = Value::Null;
        if let (Ok(t), Ok(p)) = (
            self.get("/v1/legal-documents/TERMS", None).await,
            self.get("/v1/legal-documents/PRIVACY", None).await,
        ) && let (Some(tv), Some(pv)) =
            (t["document"].get("version"), p["document"].get("version"))
        {
            consent = json!({ "termsVersion": tv, "privacyVersion": pv });
        }
        let mut body = json!({
            "challengeId": challenge,
            "code": code,
            "device": { "deviceId": device_id(email), "platform": "WEB" },
        });
        if !consent.is_null() {
            body["consent"] = consent;
        }
        let s = self
            .call(
                reqwest::Method::POST,
                "/v1/auth/email-otp/verify",
                None,
                Some(xff),
                Some(body),
            )
            .await?;
        Ok(Account {
            token: str_at(&s, &["session", "accessToken"])?,
            xff: xff.to_owned(),
        })
    }

    /// The account's first character, or a new warden called `name`.
    pub async fn character(&self, a: &Account, name: &str) -> Result<String> {
        let list = self.get("/v1/mmo/characters", Some(a)).await?;
        if let Some(id) = list["characters"]
            .as_array()
            .and_then(|c| c.first())
            .and_then(|c| c["id"].as_str())
        {
            return Ok(id.to_owned());
        }
        let r = self
            .post(
                "/v1/mmo/characters",
                Some(a),
                json!({
                    "name": name,
                    "class": "warden",
                    "look": { "tunic": "tunic_brick", "hair": "hair_ink" },
                }),
            )
            .await?;
        let c = if r["character"].is_object() {
            &r["character"]
        } else {
            &r
        };
        c["id"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| missing("/v1/mmo/characters", "id"))
    }

    pub async fn enter(&self, a: &Account, character: &str) -> Result<Entry> {
        let r = self
            .post(
                "/v1/mmo/enter",
                Some(a),
                json!({ "characterId": character }),
            )
            .await?;
        entry(&r, "/v1/mmo/enter")
    }

    /// Trades a `ZoneTransfer` token; a 409 (a save still in flight) is retried as the web client
    /// does.
    pub async fn transfer(&self, a: &Account, token: &str) -> Result<Entry> {
        let mut tries = 0;
        loop {
            match self
                .post("/v1/mmo/transfer", Some(a), json!({ "token": token }))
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

    /// The newest open listings of realm 0.
    pub async fn market(&self, a: &Account) -> Result<Vec<Listing>> {
        let r = self
            .get("/v1/mmo/market?realm=0&limit=20&sort=new", Some(a))
            .await?;
        Ok(r["listings"]
            .as_array()
            .map(|l| {
                l.iter()
                    .filter_map(|l| {
                        Some(Listing {
                            id: uuid_bytes(l["id"].as_str()?)?,
                            price: u32::try_from(l["price"].as_u64()?).ok()?,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default())
    }

    /// `POST /debug/characters/{id}/preset/{name}`.
    pub async fn debug_preset(&self, character: &str, name: &str) -> Result<()> {
        self.post(
            &format!("/debug/characters/{character}/preset/{name}"),
            None,
            json!({}),
        )
        .await
        .map(|_| ())
    }

    /// `POST /debug/characters/{id}/op/{name}` with `fields`.
    pub async fn debug_op(&self, character: &str, name: &str, fields: Value) -> Result<()> {
        self.post(
            &format!("/debug/characters/{character}/op/{name}"),
            None,
            fields,
        )
        .await
        .map(|_| ())
    }
}

fn missing(path: &str, field: &str) -> ApiError {
    ApiError {
        status: 200,
        what: format!("{path}: no {field} in the answer"),
    }
}

fn str_at(v: &Value, path: &[&str]) -> Result<String> {
    let mut at = v;
    for p in path {
        at = &at[*p];
    }
    at.as_str()
        .map(str::to_owned)
        .ok_or_else(|| missing("answer", &path.join(".")))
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
        instance_id: r["instanceId"].as_str().unwrap_or_default().to_owned(),
    })
}

/// A hyphenated uuid's 16 bytes.
fn uuid_bytes(s: &str) -> Option<[u8; 16]> {
    let hex: Vec<u8> = s.bytes().filter(|b| *b != b'-').collect();
    if hex.len() != 32 {
        return None;
    }
    let mut out = [0u8; 16];
    let (pairs, _) = hex.as_chunks::<2>();
    for (i, pair) in pairs.iter().enumerate() {
        let s = std::str::from_utf8(pair).ok()?;
        out[i] = u8::from_str_radix(s, 16).ok()?;
    }
    Some(out)
}

/// A stable RFC 4122 (version 4 layout) device id for an address, so a rerun signs the same
/// device in.
fn device_id(email: &str) -> String {
    let mut b = [0u8; 16];
    for (half, seed) in [(0, 0xcbf2_9ce4_8422_2325_u64), (8, 0x8422_2325_cbf2_9ce4)] {
        let mut h = seed;
        for c in email.bytes() {
            h = (h ^ u64::from(c)).wrapping_mul(0x0100_0000_01b3);
        }
        b[half..half + 8].copy_from_slice(&h.to_be_bytes());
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

/// Percent-encodes a query value (e-mail addresses: `@`, `+`).
fn encode(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 8);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            o.push(char::from(b));
        } else {
            o.push_str(&format!("%{b:02X}"));
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuid_and_query_encoding() {
        let id = uuid_bytes("72626d61-726b-6574-0000-00000000002a").unwrap_or_default();
        assert_eq!(&id[..8], b"rbmarket");
        assert_eq!(id[15], 42);
        assert!(uuid_bytes("nope").is_none());
        assert_eq!(encode("a+b@x.io"), "a%2Bb%40x.io");
        let d = device_id("lbt-0@load.test");
        assert_eq!(d.len(), 36);
        assert_eq!(&d[14..15], "4");
        assert_eq!(d, device_id("lbt-0@load.test"));
        assert_ne!(d, device_id("lbt-1@load.test"));
    }
}
