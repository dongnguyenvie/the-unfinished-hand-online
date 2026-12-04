# Perf bench (A1)

2026-12-04T01:21:00.878Z, `2c7c22a1` (with local changes) on HEAD. Mac16,10, Apple M4, 16 GB, Darwin 24.5.0; chromium 157.0.8103.81, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build; Graphics auto pinned at scale 0.7, canvas ratio 1.5.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.66 | 17.43 | 18.36 | 19.2 | 0 | 0 | 0 (0) | 33.9 | 1.26 | 19.9 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 60 | 16.66 | 17.18 | 18.35 | 19.08 | 0 | 0 | 0 (0) | 36.3 | 1.47 | 18.4 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 17.7 | 18.51 | 20.01 | 0 | 0 | 0 (0) | 51.8 | 1.55 | 36 | 0.55 | 60 | 0 / 0 |
| auto | town | 60 | 60 | 16.66 | 17.22 | 18.2 | 19.92 | 0 | 0 | 0 (0) | 88.2 | 3.03 | 17 | 0.7 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.66 | 17.05 | 18.15 | 19.01 | 0 | 0 | 0 (0) | 92.9 | 3.85 | 17.8 | 0.7 | 60 | 0 / 0 |
| auto | boss | 60 | 60 | 16.66 | 17.81 | 18.56 | 20.18 | 0 | 0 | 0 (0) | 91.6 | 5.31 | 36.1 | 0.7 | 60 | 0 / 0 |
