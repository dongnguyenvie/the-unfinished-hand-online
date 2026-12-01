//! T7 (`docs/specs/server.md` §10): the use cases on Postgres (`TEST_DATABASE_URL`, skipped when
//! unset) and the memory cache as the game directory. Each test has its own region, so the
//! queues of parallel tests never meet.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::Utc;
use rb_game_ticket::TicketVerifier;
use rb_game_ticket::directory::{MatchSpecDto, ServerStatusDto, match_key, server_key};
use rb_infra_cache::Cache;
use rb_infra_cache::memory::MemoryCache;
use rb_kernel_core::FixedClock;
use rb_kernel_db::Db;
use rb_kernel_http::Guards;
use rb_mod_matchmaking::app::{MatchTicket, UseCases};
use rb_mod_matchmaking::domain::{QUEUE_EXPIRY_S, RequestStatus};
use rb_mod_matchmaking::infra::{
    CacheMatchSpecWriter, CacheServerPicker, Ed25519TicketMinter, PgStore,
};
use uuid::Uuid;

const PROTO: u16 = 1;
const SEED: [u8; 32] = [42u8; 32];

struct Rig {
    cases: UseCases,
    cache: Arc<dyn Cache>,
    clock: Arc<FixedClock>,
    region: String,
    servers: Vec<String>,
}

impl Rig {
    async fn new(db: Db, servers: &[&str]) -> Self {
        let cache: Arc<dyn Cache> = Arc::new(MemoryCache::new(10_000));
        let clock = Arc::new(FixedClock::new(Utc::now()));
        let servers: Vec<String> = servers.iter().map(|s| (*s).to_owned()).collect();
        let cases = UseCases::new(
            Arc::new(PgStore),
            Arc::new(CacheServerPicker::new(
                cache.clone(),
                servers.clone(),
                PROTO,
            )),
            Arc::new(CacheMatchSpecWriter(cache.clone())),
            Arc::new(Ed25519TicketMinter::from_seed(3, &SEED)),
            db,
            clock.clone(),
            Arc::new(Guards::new()),
        );
        let region = format!("t-{}", &Uuid::now_v7().simple().to_string()[20..]);
        Self {
            cases,
            cache,
            clock,
            region,
            servers,
        }
    }

    async fn server(&self, i: usize, rooms: u32, capacity: u32, draining: bool) {
        let id = &self.servers[i];
        let s = ServerStatusDto {
            server_id: id.clone(),
            region: self.region.clone(),
            public_url: format!("ws://{id}.test/play"),
            proto: PROTO,
            rooms,
            capacity,
            players: 0,
            draining,
            updated_unix_ms: 0,
            content_hash: 0,
            zone_fingerprint: 0,
        };
        self.cache
            .set(
                &server_key(id),
                &serde_json::to_vec(&s).unwrap(),
                Duration::from_secs(60),
            )
            .await
            .unwrap();
    }

    async fn enqueue(&self, user: Uuid, mode: &str) -> String {
        self.cases
            .enqueue(&user.to_string(), mode, Some(&self.region))
            .await
            .unwrap()
            .id
            .to_string()
    }

    async fn poll(&self, user: Uuid, id: &str) -> (RequestStatus, Option<MatchTicket>) {
        self.hold(user, id, Duration::ZERO).await
    }

    /// A long poll of up to `wait`.
    async fn hold(
        &self,
        user: Uuid,
        id: &str,
        wait: Duration,
    ) -> (RequestStatus, Option<MatchTicket>) {
        self.cases.poll(&user.to_string(), id, wait).await.unwrap()
    }
}

/// The expiry pass of `run_form_matches` covers every region, and one test moves its clock past
/// `QUEUE_EXPIRY_S`: the tests share one database, so they run one at a time.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn db() -> Option<(Db, tokio::sync::MutexGuard<'static, ()>)> {
    let guard = SERIAL.lock().await;
    Some((rb_kernel_testkit::migrated_db().await?, guard))
}

/// A ticket the game node of `server_id` accepts, and its claims.
fn verify(t: &MatchTicket, server_id: &str) -> rb_game_ticket::JoinClaims {
    let pubkey = rb_game_ticket::TicketSigner::from_seed(3, &SEED).public_key();
    let v = TicketVerifier::new(server_id, &[(3, pubkey)]).unwrap();
    let raw = URL_SAFE_NO_PAD.decode(&t.ticket).unwrap();
    v.verify(&raw, Utc::now().timestamp_millis() as u64)
        .expect("the game verifier accepts the ticket")
}

#[tokio::test]
async fn a_full_arena1_forms_and_both_tickets_verify_on_the_game_node() {
    let Some((db, _serial)) = db().await else {
        return;
    };
    let r = Rig::new(db, &["g1"]).await;
    r.server(0, 0, 40, false).await;
    let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
    let ra = r.enqueue(a, "arena1").await;
    assert_eq!(r.poll(a, &ra).await.0, RequestStatus::Queued);
    // The second request fills the arena and forms it inline.
    let rb = r.enqueue(b, "arena1").await;
    let (sa, ta) = r.poll(a, &ra).await;
    let (sb, tb) = r.poll(b, &rb).await;
    assert_eq!((sa, sb), (RequestStatus::Matched, RequestStatus::Matched));
    let (ta, tb) = (ta.unwrap(), tb.unwrap());
    assert_eq!(ta.match_id, tb.match_id);
    assert_eq!(ta.server_url, "ws://g1.test/play");
    let mut slots = [ta.slot, tb.slot];
    slots.sort_unstable();
    assert_eq!(slots, [0, 1]);
    for (t, user) in [(&ta, a), (&tb, b)] {
        let c = verify(t, "g1");
        assert_eq!(c.match_id, *t.match_id.as_bytes());
        assert_eq!(c.user_id, *user.as_bytes());
        assert_eq!(c.slot, t.slot);
    }
    // The spec the node reads has the same roster.
    let raw = r
        .cache
        .get(&match_key(&ta.match_id.hyphenated().to_string()))
        .await
        .unwrap()
        .expect("match spec in the directory");
    let spec: MatchSpecDto = serde_json::from_slice(&raw).unwrap();
    assert_eq!(spec.server_id, "g1");
    assert_eq!(spec.mode, 8);
    assert_eq!(spec.roster.len(), 2);
    assert_eq!(spec.bots, 0, "an arena is human-only");
    assert!(spec.zone.is_some(), "an arena match is a zone room");
    for s in &spec.roster {
        let user = if s.slot == ta.slot { a } else { b };
        assert_eq!(s.user_id, user.hyphenated().to_string());
    }
    // Each poll mints a fresh ticket for the same seat.
    let again = r.poll(a, &ra).await.1.unwrap();
    assert_eq!((again.match_id, again.slot), (ta.match_id, ta.slot));
    // Rejoin: roster members only.
    let mid = ta.match_id.to_string();
    let rj = r.cases.rejoin(&a.to_string(), &mid).await.unwrap();
    assert_eq!(rj.slot, ta.slot);
    let e = r
        .cases
        .rejoin(&Uuid::now_v7().to_string(), &mid)
        .await
        .unwrap_err();
    assert_eq!(e.status(), 409);
    let e = r.cases.rejoin(&a.to_string(), "nope").await.unwrap_err();
    assert_eq!(e.status(), 409);
}

#[tokio::test]
async fn one_queued_request_per_user_and_cancel_rules() {
    let Some((db, _serial)) = db().await else {
        return;
    };
    let r = Rig::new(db, &["g1"]).await;
    let a = Uuid::now_v7();
    let id = r.enqueue(a, "arena2").await;
    let e = r
        .cases
        .enqueue(&a.to_string(), "arena2", Some(&r.region))
        .await
        .unwrap_err();
    assert_eq!(e.status(), 409, "{e:?}");
    // Someone else cannot see or cancel it.
    let other = Uuid::now_v7().to_string();
    assert_eq!(r.cases.cancel(&other, &id).await.unwrap_err().status(), 404);
    let theirs = r.cases.poll(&other, &id, Duration::ZERO).await;
    assert_eq!(theirs.unwrap_err().status(), 404);
    r.cases.cancel(&a.to_string(), &id).await.unwrap();
    let (s, t) = r.poll(a, &id).await;
    assert_eq!(s, RequestStatus::Cancelled);
    assert!(t.is_none());
    assert_eq!(
        r.cases
            .cancel(&a.to_string(), &id)
            .await
            .unwrap_err()
            .status(),
        409
    );
    // Cancelled frees the user to queue again.
    r.enqueue(a, "arena2").await;
    // Unknown mode, bad region.
    assert_eq!(
        r.cases
            .enqueue(&Uuid::now_v7().to_string(), "nope", None)
            .await
            .unwrap_err()
            .status(),
        422
    );
    assert_eq!(
        r.cases
            .enqueue(&Uuid::now_v7().to_string(), "arena2", Some("Bad Region"))
            .await
            .unwrap_err()
            .status(),
        422
    );
}

#[tokio::test]
async fn an_arena_forms_only_full_and_old_requests_expire() {
    let Some((db, _serial)) = db().await else {
        return;
    };
    let r = Rig::new(db, &["g1"]).await;
    r.server(0, 0, 40, false).await;
    let users: Vec<Uuid> = (0..4).map(|_| Uuid::now_v7()).collect();
    let mut ids = Vec::new();
    for u in &users[..3] {
        ids.push(r.enqueue(*u, "arena2").await);
    }
    // Three of four, however long they wait: still queued.
    r.clock.advance(Duration::from_secs(30));
    r.cases.run_form_matches().await.unwrap();
    assert_eq!(r.poll(users[0], &ids[0]).await.0, RequestStatus::Queued);
    // The fourth fills it.
    ids.push(r.enqueue(users[3], "arena2").await);
    let mut matched = Vec::new();
    for (u, id) in users.iter().zip(&ids) {
        let (s, t) = r.poll(*u, id).await;
        assert_eq!(s, RequestStatus::Matched);
        matched.push(t.unwrap());
    }
    assert!(matched.iter().all(|t| t.match_id == matched[0].match_id));
    let raw = r
        .cache
        .get(&match_key(&matched[0].match_id.hyphenated().to_string()))
        .await
        .unwrap()
        .expect("match spec in the directory");
    let spec: MatchSpecDto = serde_json::from_slice(&raw).unwrap();
    assert_eq!((spec.mode, spec.bots, spec.roster.len()), (9, 0, 4));

    // A lone request never forms and expires after QUEUE_EXPIRY_S.
    let d = Uuid::now_v7();
    let rd = r.enqueue(d, "arena1").await;
    r.clock
        .advance(Duration::from_secs(QUEUE_EXPIRY_S as u64 + 1));
    r.cases.run_form_matches().await.unwrap();
    assert_eq!(r.poll(d, &rd).await.0, RequestStatus::Expired);
}

#[tokio::test]
async fn no_usable_server_keeps_the_queue_and_draining_or_full_servers_are_skipped() {
    let Some((db, _serial)) = db().await else {
        return;
    };
    let r = Rig::new(db, &["g1", "g2", "g3"]).await;
    let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
    let ra = r.enqueue(a, "arena1").await;
    let rb = r.enqueue(b, "arena1").await;
    // No status at all.
    assert_eq!(r.poll(a, &ra).await.0, RequestStatus::Queued);
    // Draining and full ones only.
    r.server(0, 0, 40, true).await;
    r.server(1, 40, 40, false).await;
    // The picker reuses its list for 1 s.
    tokio::time::sleep(Duration::from_millis(1_100)).await;
    r.cases.run_form_matches().await.unwrap();
    assert_eq!(r.poll(a, &ra).await.0, RequestStatus::Queued);
    // A usable one: the lowest load wins over a busier usable one.
    r.server(2, 1, 40, false).await;
    tokio::time::sleep(Duration::from_millis(1_100)).await;
    r.cases.run_form_matches().await.unwrap();
    let (sa, ta) = r.poll(a, &ra).await;
    assert_eq!(sa, RequestStatus::Matched);
    let ta = ta.unwrap();
    assert_eq!(ta.server_url, "ws://g3.test/play");
    verify(&ta, "g3");
    assert_eq!(r.poll(b, &rb).await.0, RequestStatus::Matched);
}

/// A held status request answers as soon as its request leaves the queue in this process.
#[tokio::test]
async fn a_held_status_request_wakes_when_its_match_forms_or_on_cancel() {
    let Some((db, _serial)) = db().await else {
        return;
    };
    let r = Rig::new(db, &["g1"]).await;
    r.server(0, 0, 40, false).await;

    // Alone: held for the whole wait, still queued.
    let a = Uuid::now_v7();
    let ra = r.enqueue(a, "arena1").await;
    let started = std::time::Instant::now();
    let (s, _) = r.hold(a, &ra, Duration::from_millis(600)).await;
    assert_eq!(s, RequestStatus::Queued);
    assert!(started.elapsed() >= Duration::from_millis(600));

    // A second player fills the arena: the held request answers at once.
    let b = Uuid::now_v7();
    let started = std::time::Instant::now();
    let ((s, t), _) = tokio::join!(r.hold(a, &ra, Duration::from_secs(5)), async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        r.enqueue(b, "arena1").await
    });
    assert_eq!(s, RequestStatus::Matched);
    verify(&t.unwrap(), "g1");
    assert!(
        started.elapsed() < Duration::from_millis(450),
        "woken by the match"
    );

    // A cancel answers the held request at once.
    let c = Uuid::now_v7();
    let rc = r.enqueue(c, "arena1").await;
    let started = std::time::Instant::now();
    let user = c.to_string();
    let (held, cancelled) = tokio::join!(r.hold(c, &rc, Duration::from_secs(5)), async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        r.cases.cancel(&user, &rc).await
    });
    cancelled.unwrap();
    assert_eq!(held.0, RequestStatus::Cancelled);
    assert!(
        started.elapsed() < Duration::from_millis(450),
        "woken by the cancel"
    );
}
