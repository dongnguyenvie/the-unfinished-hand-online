# Perf bench (round1)

2026-12-01T02:47:22.165Z, `a41282c4` on dongnguyenvie/perf-lag-mac. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.66 | 17.42 | 17.66 | 21.35 | 0 | 0 | 0 (0) | 70.5 | 2.04 | 17.2 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 60 | 16.66 | 17.37 | 17.58 | 19.85 | 0 | 0 | 0 (0) | 77.3 | 2.2 | 16.9 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 18.07 | 18.6 | 20.77 | 0 | 0 | 0 (0) | 83.6 | 3.32 | 38.2 | 0.55 | 60 | 0 / 0 |
| auto | town | 60 | 59 | 16.67 | 18.35 | 18.63 | 19 | 0 | 0 | 0 (0) | 83.8 | 3.56 | 15.9 | 0.7 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.66 | 17.95 | 18.58 | 19.71 | 0 | 0 | 0 (0) | 84.8 | 5.38 | 17.7 | 0.7 | 60 | 0 / 0 |
| auto | boss | 60 | 60 | 16.66 | 18.37 | 18.62 | 19.04 | 0 | 0 | 0 (0) | 85.8 | 8.06 | 38 | 0.55 | 60 | 0 / 0 |
