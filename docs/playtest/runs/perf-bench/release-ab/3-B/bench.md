# Perf bench (B3)

2026-12-04T01:37:20.728Z, `83b4118b` on dongnguyenvie/branches-perf. Mac16,10, Apple M4, 16 GB, Darwin 24.5.0; chromium 157.0.8103.81, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build; Graphics auto pinned at scale 0.7, canvas ratio 1.5.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 59 | 16.66 | 17.18 | 18.36 | 22.43 | 0 | 0 | 0 (0) | 34.6 | 1.36 | 19.8 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 60 | 16.66 | 17.36 | 18.55 | 22.54 | 0 | 0 | 0 (0) | 39.8 | 1.52 | 27.6 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 17.91 | 18.58 | 19.55 | 0 | 0 | 0 (0) | 55.8 | 1.52 | 42 | 0.55 | 60 | 0 / 0 |
| auto | town | 60 | 60 | 16.66 | 17.37 | 18.25 | 19.03 | 0 | 0 | 0 (0) | 88.6 | 3.16 | 19.9 | 0.7 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.66 | 17.29 | 18.5 | 19.31 | 0 | 0 | 0 (0) | 87 | 4.25 | 25.3 | 0.7 | 60 | 0 / 0 |
| auto | boss | 60 | 60 | 16.67 | 17.93 | 18.63 | 19.3 | 0 | 0 | 0 (0) | 92.2 | 6.42 | 40.4 | 0.7 | 60 | 0 / 0 |
