# Perf bench (head)

2026-11-30T23:47:15.121Z, `a2e9d670` (with local changes) on dongnguyenvie/fx-perf-209. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | field | 60 | 60 | 16.66 | 18.21 | 18.66 | 22.66 | 0 | 0 | 0 (0) | 79.1 | 2.05 | 21.2 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 18.24 | 18.66 | 28.28 | 0 | 0 | 0 (0) | 81.1 | 2.41 | 40.5 | 0.55 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.65 | 18.2 | 18.63 | 21.11 | 0 | 0 | 0 (0) | 81.3 | 2.44 | 21.6 | 0.6 | 60 | 0 / 0 |
| auto | boss | 60 | 60 | 16.66 | 18.22 | 18.69 | 19.98 | 0 | 0 | 0 (0) | 85.1 | 4.53 | 40.2 | 0.6 | 60 | 0 / 0 |
