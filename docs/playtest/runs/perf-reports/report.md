# Perf reports: local run (issue 172)

API `rb_bin_api` from this branch on :7172, Postgres 16 and Redis 7 from `scripts/test-stack.sh` (own containers), migrations applied. 2026-11-30T11:01Z.

## POST /v1/perf/reports (as a beacon: text/plain)

```
POST {"playSeconds": 184, "frames": 10890, "fpsAvg": 59.2, "fpsP5... -> 204
POST {"playSeconds": 412, "frames": 21300, "fpsAvg": 51.7, "fpsP5... -> 204
POST {"playSeconds": 236, "frames": 7020, "fpsAvg": 29.7, "fpsP5"... -> 204
same session again (cumulative, 605 s) -> 204
malformed (graphics "ultra", bad id) -> {"title":"Unprocessable Entity","status":422,"code":"VALIDATION_FAILED","detail":"validation failed","requestId":"01a22c1e-3895-719b-9cbf-33f857afefa6","errors":[{"message":"a UUID","location":"body.sessionId"},{"message":"auto, high, medium or low","location":"body.graphics"}]}
not JSON -> 400
```

## A report made by the client's own code

`apps/web/src/features/mmo/perf-report.ts` (`PerfReporter`, unchanged) run under Node with stub `window`, `document` and
`navigator` (a Chrome 142 macOS user agent): 11 000 frames of 16.7 ms with a 28 ms frame every 97 and a 72 ms frame every
600. At 3 minutes of play it fired its first beacon by itself; that body, posted as `text/plain`:

```
{"sessionId":"10b522c6-c38b-4085-9248-f504535c644d","playSeconds":186,"frames":10999,"fpsAvg":59.1,"fpsP5":58.8,"frameP50Ms":17,"frameP95Ms":17,"frameP99Ms":29,"hitch50PerMin":5.81,"hitch100PerMin":0,"graphics":"auto","frameCap":60,"autoScale":0.85,"gpu":"ANGLE (Apple, ANGLE Metal Renderer: Apple M2 Pro, Unspecified Version)","browser":"chrome","browserMajor":142,"os":"macos","touch":false,"screenW":1512,"screenH":861,"dpr":2,"firstLoadMs":2140,"signInMs":2411,"zone":"ow:0:0"}
POST -> 204
```

The first frame is left out (10 999 frames); 18 frames over 50 ms in 3.1 minutes is 5.81 a minute; p95 is the upper edge
of the 1 ms bin (17 ms). Stored as session `10b522c6`.

## Stored rows (`perf_reports`)

```
 session  | reports | play_seconds | frames | fps_avg | fps_p5 | p50 | p95 | p99 | h50  | h100 | graphics | cap | auto_scale | gpu_vendor | browser |  v  |   os    | touch |  screen  | dpr | first_load_ms | sign_in_ms |   zone   
----------+---------+--------------+--------+---------+--------+-----+-----+-----+------+------+----------+-----+------------+------------+---------+-----+---------+-------+----------+-----+---------------+------------+----------
 399f02ef |       2 |          605 |  35700 |    59.2 |   41.7 |  17 |  24 |  38 |  0.4 |    0 | auto     |  60 |          1 | apple      | chrome  | 142 | macos   | f     | 1512x861 |   2 |          2140 |       2410 | ow:0:0
 7dd7acb9 |       1 |          412 |  21300 |    51.7 |   24.4 |  18 |  41 |  96 |  2.9 | 0.44 | medium   |  60 |          1 | amd        | edge    | 142 | windows | f     | 1920x953 |   1 |          9800 |       1210 | ow:1:0
 6a6f928c |       1 |          236 |   7020 |    29.7 |   22.2 |  34 |  45 |  71 | 1.27 | 0.25 | low      |  30 |       0.75 | apple      | safari  |  18 | ios     | t     | 852x393  |   3 |          3900 |       4150 | dg:crypt
(3 rows)

gpu: ANGLE (Apple, ANGLE Metal Renderer: Apple M2 Pro, Unspecified Version)
gpu: ANGLE (AMD, AMD Radeon 780M Graphics (0x000015BF) Direct3D11 vs_5_0 ps_5_0, D3D11)
gpu: Apple GPU
columns: session_id, first_at, received_at, reports, play_seconds, frames, fps_avg, fps_p5, frame_p50_ms, frame_p95_ms, frame_p99_ms, hitch50_per_min, hitch100_per_min, hitch_causes, graphics, frame_cap, auto_scale, gpu, gpu_vendor, browser, browser_major, os, touch, screen_w, screen_h, dpr, first_load_ms, sign_in_ms, zone
```

## Admin summary: `cargo run -p rb_bin_cli -- perf summary 7`

```
perf reports of the last 7 days (since 2026-11-23 11:02 UTC)
os        browser  gpu         sessions play_min   p50_ms   p95_ms p95_worst    fps  h50/min h100/min
ios       safari   apple              1      3.9     34.0     45.0      45.0   29.7     1.27     0.25
macos     chrome   apple              1     10.1     17.0     24.0      24.0   59.2     0.40     0.00
windows   edge     amd                1      6.9     18.0     41.0      41.0   51.7     2.90     0.44
all       all      all                3     20.9     18.0     41.0      44.6   51.7     1.39     0.19
```

## Admin API and the rate limit

```
GET /v1/admin/perf/summary without a token -> 401
POST x30 more from 127.0.0.1 (limit: 30 a 10 minutes per IP, the 6 above count):
400 400 400 400 400 400 400 400 400 400 400 400 400 400 400 400 400 400 400 400 400 400 400 400 429 429 429 429 429 429 
then -> HTTP/1.1 429 Too Many Requests retry-after: 472 access-control-expose-headers: x-request-id,retry-after 
```

Endpoint and store tests: `TEST_DATABASE_URL=… cargo test -p rb_mod_perf`: 12 passed (valid report stored and replaced per session, malformed refused 400/422/413, IP and session limits hold with 429, admin summary 401/200, Postgres upsert + summary + prune).

Not run: a browser e2e (no flow covers it, and the owner asked to keep e2e runs to what a change touches). The beacon in
a real tab and the Settings switch were checked by types, the web build and the run above, not in a browser.
