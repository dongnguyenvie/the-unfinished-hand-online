# Perf bench (A5)

2026-12-04T01:53:41.499Z, `2c7c22a1` (with local changes) on HEAD. Mac16,10, Apple M4, 16 GB, Darwin 24.5.0; chromium 157.0.8103.81, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build; Graphics auto pinned at scale 0.7, canvas ratio 1.5.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.61 | 18.29 | 18.85 | 20.92 | 0 | 0 | 0 (0) | 35.9 | 1.31 | 25.1 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 60 | 16.64 | 17.88 | 18.57 | 19.42 | 0 | 0 | 0 (0) | 38.3 | 1.4 | 23.1 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.65 | 17.99 | 18.7 | 19.99 | 0 | 0 | 0 (0) | 55.5 | 1.46 | 41.8 | 0.55 | 60 | 0 / 0 |
| auto | town | 60 | 60 | 16.65 | 17.82 | 18.54 | 20.08 | 0 | 0 | 0 (0) | 89.4 | 3.09 | 20 | 0.7 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.66 | 17.86 | 18.51 | 19.46 | 0 | 0 | 0 (0) | 93 | 3.66 | 20.1 | 0.7 | 60 | 0 / 0 |
| auto | boss | 60 | 60 | 16.68 | 17.94 | 18.61 | 21.1 | 0 | 0 | 0 (0) | 92.5 | 9.8 | 40.5 | 0.7 | 60 | 0 / 0 |
