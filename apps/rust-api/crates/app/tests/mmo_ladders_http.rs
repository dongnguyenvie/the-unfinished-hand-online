//! `GET /v1/mmo/ladders/{board}` (`docs/specs/mmo.md` §14.6, P25) over HTTP: the real modules on
//! the memory drivers and a Postgres migrated by `rb_bin_cli migrate` (`TEST_DATABASE_URL`,
//! skipped when unset), driven in process through tower `oneshot`. Characters are made through
//! the API; their runs arrive as the payload of job `rift.result`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use rb_app::{Runtime, modules};
use rb_kernel_config::{Config, Vars};
use rb_kernel_core::ids;
use rb_kernel_http::{HttpSettings, Readiness};
use serde_json::{Value, json};
use tower::ServiceExt;

const OTP_SECRET: &str = "otp-secret-otp-secret-otp-secret";

struct App {
    router: Router,
    rt: Runtime,
}

async fn app() -> Option<App> {
    let url = std::env::var("TEST_DATABASE_URL").ok()?;
    let pairs = [
        ("DATABASE_URL", url.as_str()),
        ("AUTH_OTP_SECRET", OTP_SECRET),
        ("SMTP_HOST", ""),
    ];
    let cfg = Config::from_vars(&Vars::from_pairs(pairs)).unwrap();
    let rt = Runtime::build(cfg).await.unwrap();
    let mods = modules::build(&rt.deps).unwrap();
    let settings = HttpSettings::from_config(&rt.deps.config);
    let routers = mods.iter().map(|m| m.router()).collect();
    let (router, _) = rb_kernel_http::build(&settings, routers, &Readiness::new(vec![]));
    std::mem::forget(mods);
    // The memory cache hands out item uid blocks from 1 in every process, and the database
    // outlives the run: start from a block of this run's own, below 2^23 so the uid fits a bigint.
    let block = (ids::new().as_u128() % 8_000_000) + 1_000;
    rt.deps
        .cache
        .set("mmo:uidblock", block.to_string().as_bytes(), Duration::ZERO)
        .await
        .unwrap();
    Some(App { router, rt })
}

impl App {
    async fn call(
        &self,
        method: &str,
        path: &str,
        token: Option<&str>,
        body: Option<Value>,
    ) -> (u16, Value) {
        // Each request from its own address, clear of the per-address rate limits.
        let n = ids::new().as_u128();
        let mut req = Request::builder().method(method).uri(path).header(
            "x-forwarded-for",
            format!("203.0.{}.{}", n % 250 + 1, (n >> 8) % 250 + 1),
        );
        if let Some(t) = token {
            req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        let req = match body {
            Some(b) => req
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(b.to_string())),
            None => req.body(Body::empty()),
        }
        .unwrap();
        let resp = self.router.clone().oneshot(req).await.unwrap();
        let status = resp.status().as_u16();
        let bytes = axum::body::to_bytes(resp.into_body(), 1 << 20)
            .await
            .unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    /// Signs a new member in through the email OTP operations and returns the access token.
    /// The cache holds only HMAC(secret, challengeId + code), so the six digits are searched.
    async fn sign_in(&self, tag: &str) -> String {
        let email = rb_kernel_testkit::email(tag);
        let (status, body) = self
            .call(
                "POST",
                "/v1/auth/email-otp",
                None,
                Some(json!({"email": email})),
            )
            .await;
        assert_eq!(status, 200, "{body:?}");
        let challenge = body["challenge"]["challengeId"].as_str().unwrap();
        let raw = self
            .rt
            .deps
            .cache
            .get(&format!("otp:ch:{challenge}"))
            .await
            .unwrap()
            .expect("challenge cached");
        let stored: Value = serde_json::from_slice(&raw).unwrap();
        let hash = stored["hash"].as_str().unwrap();
        let code = (0..1_000_000)
            .map(|n| format!("{n:06}"))
            .find(|c| {
                rb_infra_security::hmac_sha256_hex(
                    OTP_SECRET.as_bytes(),
                    format!("{challenge}{c}").as_bytes(),
                ) == hash
            })
            .expect("code found");
        let verify = json!({
            "challengeId": challenge,
            "code": code,
            "device": {
                "deviceId": ids::new_string(),
                "platform": "IOS",
                "deviceName": "Test phone",
                "appVersion": "1.0.0",
            },
            "consent": {"termsVersion": "1", "privacyVersion": "1"},
        });
        let (status, body) = self
            .call("POST", "/v1/auth/email-otp/verify", None, Some(verify))
            .await;
        assert_eq!(status, 200, "{body:?}");
        body["session"]["accessToken"].as_str().unwrap().to_owned()
    }

    /// A new character of `class` in a realm, with its id and name.
    async fn character(&self, token: &str, class: &str, realm: u16) -> (String, String) {
        // Letters only, and unique across the runs that share the database.
        let mut n = ids::new().as_u128() as u64;
        let mut name = String::from("L");
        for _ in 0..12 {
            name.push(char::from(b'a' + (n % 26) as u8));
            n /= 26;
        }
        let (status, body) = self
            .call(
                "POST",
                "/v1/mmo/characters",
                Some(token),
                Some(json!({
                    "name": name,
                    "class": class,
                    "look": {"tunic": "tunic_brick", "hair": "hair_ink"},
                })),
            )
            .await;
        assert_eq!(status, 201, "{body:?}");
        let id = body["id"].as_str().unwrap().to_owned();
        rb_kernel_testkit::exec(
            &self.rt.deps.db,
            &format!("UPDATE characters SET realm = {realm} WHERE id = $1::uuid"),
            &[(&id).into()],
        )
        .await;
        (id, name)
    }
}

#[tokio::test]
async fn a_ladder_lists_the_best_runs_first() {
    let Some(app) = app().await else { return };
    let token = app.sign_in("ladder").await;
    // A realm of the test's own: boards are per realm and the database is shared.
    let realm = (ids::new().as_u128() % 1_700) as u16 + 31_000;
    let first = app.character(&token, "warden", realm).await;
    let second = app.character(&token, "emberwright", realm).await;
    let third = app.character(&token, "strider", realm).await;

    let cases = rb_mod_characters::use_cases(&app.rt.deps);
    // (who, class, keystone level, time): the API must order them by level, then by time.
    for (who, class, level, time_ms) in [
        (&first, "warden", 4, 700_000),
        (&second, "emberwright", 6, 850_000),
        (&third, "strider", 6, 500_000),
    ] {
        let job = json!({
            "instance": ids::new_string(),
            "realm": realm,
            "level": level,
            "timeMs": time_ms,
            "success": true,
            "members": [{"characterId": who.0, "class": class}],
            "present": [who.0],
        });
        let applied = cases
            .apply_rift_result(&serde_json::from_value(job).unwrap())
            .await
            .unwrap();
        assert!(applied);
    }

    let path = format!("/v1/mmo/ladders/rift-solo?realm={realm}");
    let (status, body) = app.call("GET", &path, Some(&token), None).await;
    assert_eq!(status, 200, "{body:?}");
    assert_eq!(body["board"], "rift-solo");
    let rows: Vec<_> = body["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            (
                e["rank"].as_u64().unwrap(),
                e["name"].as_str().unwrap(),
                e["score"].as_i64().unwrap(),
                e["timeMs"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            (1, third.1.as_str(), 6, 500_000),
            (2, second.1.as_str(), 6, 850_000),
            (3, first.1.as_str(), 4, 700_000),
        ]
    );
    assert_eq!(body["entries"][0]["characterId"], third.0.as_str());
    assert_eq!(body["entries"][0]["class"], "strider");
    assert_eq!(body["entries"][0]["party"], json!(["strider"]));

    // One class, ranked from 1.
    let (status, body) = app
        .call("GET", &format!("{path}&class=warden"), Some(&token), None)
        .await;
    assert_eq!(status, 200, "{body:?}");
    assert_eq!(body["entries"].as_array().unwrap().len(), 1, "{body:?}");
    assert_eq!(body["entries"][0]["rank"], 1);
    assert_eq!(body["entries"][0]["name"], first.1.as_str());

    // Solo runs are on no party board.
    let party = format!("/v1/mmo/ladders/rift-party?realm={realm}");
    let (status, body) = app.call("GET", &party, Some(&token), None).await;
    assert_eq!((status, &body["entries"]), (200, &json!([])), "{body:?}");

    for bad in [
        "/v1/mmo/ladders/arena".to_owned(),
        format!("{path}&class=bard"),
    ] {
        let (status, body) = app.call("GET", &bad, Some(&token), None).await;
        assert_eq!(status, 422, "{bad}: {body:?}");
    }
    let (status, _) = app.call("GET", &path, None, None).await;
    assert_eq!(status, 401);
}
