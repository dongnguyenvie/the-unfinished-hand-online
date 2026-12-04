# Perf bench (B6)

2026-12-04T02:01:51.541Z, `83b4118b` on dongnguyenvie/branches-perf. Mac16,10, Apple M4, 16 GB, Darwin 24.5.0; chromium 157.0.8103.81, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build; Graphics auto pinned at scale 0.7, canvas ratio 1.5.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.66 | 17.91 | 18.4 | 20.25 | 0 | 0 | 0 (0) | 34.6 | 1.24 | 19.1 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 60 | 16.66 | 17.43 | 18.2 | 19.54 | 0 | 0 | 0 (0) | 37.9 | 1.49 | 18 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 17.8 | 18.42 | 19.17 | 0 | 0 | 0 (0) | 63.3 | 1.35 | 36.3 | 0.55 | 60 | 0 / 0 |
| auto | town | 60 | 60 | 16.67 | 18.04 | 18.4 | 19.03 | 0 | 0 | 0 (0) | 87 | 2.95 | 16.7 | 0.7 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.66 | 17.69 | 18.53 | 19.51 | 0 | 0 | 0 (0) | 88.2 | 3.68 | 18.5 | 0.7 | 60 | 0 / 0 |
| auto | boss | 60 | 60 | 16.66 | 17.71 | 18.41 | 19.82 | 0 | 0 | 0 (0) | 90.4 | 7.99 | 35.8 | 0.7 | 60 | 0 / 0 |
