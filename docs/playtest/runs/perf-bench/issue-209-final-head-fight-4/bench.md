# Perf bench (head)

2026-12-01T00:13:55.613Z, `a2e9d670` (with local changes) on dongnguyenvie/fx-perf-209. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | field | 59.7 | 60 | 16.66 | 18.28 | 18.68 | 348.18 | 1 | 1 | 0 (0) | 77.7 | 2.23 | 17.6 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 18.34 | 18.67 | 19.44 | 0 | 0 | 0 (0) | 83.3 | 3.39 | 36.4 | 0.55 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.66 | 17.98 | 18.62 | 19.24 | 0 | 0 | 0 (0) | 85.5 | 6.63 | 16.9 | 0.75 | 60 | 0 / 0 |
| auto | boss | 59.1 | 58 | 16.73 | 18.41 | 18.85 | 19.84 | 0 | 0 | 0 (0) | 99.9 | 16.54 | 37.4 | 0.75 | 60 | 0 / 0 |
