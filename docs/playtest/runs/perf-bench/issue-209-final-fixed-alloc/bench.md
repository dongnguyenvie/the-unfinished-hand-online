# Perf bench (head)

2026-12-01T00:39:59.744Z, `461be6f8` (with local changes) on dongnguyenvie/fx-perf-209. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | boss | 60 | 60 | 16.66 | 17.53 | 17.78 | 19.43 | 0 | 0 | 0 (0) | 82.5 | 2.87 | 35.3 | 0.55 | 60 | 0 / 0 |
