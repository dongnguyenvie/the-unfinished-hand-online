# Perf bench (round2)

2026-12-01T02:55:16.857Z, `a41282c4` on dongnguyenvie/perf-lag-mac. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.66 | 17.16 | 17.56 | 20.5 | 0 | 0 | 0 (0) | 69.8 | 2.14 | 17.3 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 60 | 16.66 | 17.24 | 17.47 | 25.13 | 0 | 0 | 0 (0) | 77.7 | 2.25 | 16.2 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.67 | 17.51 | 17.69 | 20.57 | 0 | 0 | 0 (0) | 85.6 | 3.64 | 34.8 | 0.55 | 60 | 0 / 0 |
| auto | town | 60 | 60 | 16.66 | 17.54 | 18.31 | 21.66 | 0 | 0 | 0 (0) | 86.3 | 3.69 | 16.3 | 0.7 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.66 | 18.34 | 18.64 | 21.83 | 0 | 0 | 0 (0) | 84.1 | 5.69 | 18.3 | 0.7 | 60 | 0 / 0 |
| auto | boss | 60 | 59 | 16.67 | 18.2 | 18.58 | 20.25 | 0 | 0 | 0 (0) | 96.6 | 15.01 | 36.3 | 0.7 | 60 | 0 / 0 |
