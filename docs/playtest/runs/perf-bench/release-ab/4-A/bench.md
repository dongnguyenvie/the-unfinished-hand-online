# Perf bench (A4)

2026-12-04T01:45:31.182Z, `2c7c22a1` (with local changes) on HEAD. Mac16,10, Apple M4, 16 GB, Darwin 24.5.0; chromium 157.0.8103.81, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build; Graphics auto pinned at scale 0.7, canvas ratio 1.5.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.71 | 18.91 | 19.91 | 21.64 | 0 | 0 | 0 (0) | 38.3 | 1.19 | 39 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 60 | 16.63 | 18.42 | 19.45 | 21.55 | 0 | 0 | 0 (0) | 39.1 | 1.32 | 29.8 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.63 | 18.17 | 19.04 | 20.99 | 0 | 0 | 0 (0) | 62.6 | 1.36 | 50.7 | 0.55 | 60 | 0 / 0 |
| auto | town | 60 | 60 | 16.65 | 18.83 | 19.73 | 21.23 | 0 | 0 | 0 (0) | 91.4 | 3.15 | 31.6 | 0.7 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.66 | 18.46 | 19.37 | 21.26 | 0 | 0 | 0 (0) | 92.7 | 3.83 | 29 | 0.7 | 60 | 0 / 0 |
| auto | boss | 60 | 60 | 16.65 | 18 | 18.81 | 19.95 | 0 | 0 | 0 (0) | 89.8 | 7.58 | 47.5 | 0.7 | 60 | 0 / 0 |
