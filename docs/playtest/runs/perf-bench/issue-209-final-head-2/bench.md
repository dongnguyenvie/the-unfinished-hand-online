# Perf bench (head)

2026-11-30T23:22:13.320Z, `a2e9d670` (with local changes) on dongnguyenvie/fx-perf-209. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.65 | 18.5 | 18.89 | 21.19 | 0 | 0 | 0 (0) | 70.9 | 1.83 | 22.6 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 60 | 16.63 | 18.55 | 19.48 | 21.56 | 0 | 0 | 0 (0) | 75.7 | 2.07 | 27.4 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.62 | 18.37 | 18.88 | 20.69 | 0 | 0 | 0 (0) | 82 | 2.57 | 47.7 | 0.55 | 60 | 0 / 0 |
| auto | town | 60 | 60 | 16.64 | 18.63 | 19.32 | 21.26 | 0 | 0 | 0 (0) | 81.8 | 3.89 | 23.6 | 0.7 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.63 | 18.42 | 19.11 | 22.02 | 0 | 0 | 0 (0) | 82.1 | 3.17 | 24.8 | 0.7 | 60 | 0 / 0 |
| auto | boss | 60 | 60 | 16.62 | 18.44 | 18.87 | 23.33 | 0 | 0 | 0 (0) | 86.1 | 8.13 | 43.4 | 0.7 | 60 | 0 / 0 |
