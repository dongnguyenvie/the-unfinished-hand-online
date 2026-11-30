# Perf bench (forced-high)

2026-11-30T10:59:12.477Z, `d45c0294` (with local changes) on perf-bench-173. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 58.1 | 51 | 16.99 | 19.87 | 21.01 | 23.24 | 0 | 0 | 0 (0) | 97.9 | 17.5 | 19.9 | 1 | 60 |
| low | field | 53 | 50 | 19.93 | 21.81 | 22.27 | 24.48 | 0 | 0 | 0 (0) | 98.3 | 16.46 | 18.2 | 1 | 60 |
| low | boss | 42.3 | 30 | 21.41 | 33.29 | 40.56 | 47.11 | 0 | 0 | 0 (0) | 100 | 16.13 | 34.1 | 1 | 60 |
| auto | town | 59.7 | 56.9 | 16.66 | 18.59 | 19.48 | 81.6 | 4 | 0 | 3 (188) | 88.6 | 8.24 | 19.8 | 1.03 | 60 |
| auto | field | 58.5 | 54 | 16.71 | 19.66 | 20.58 | 85.54 | 5 | 0 | 5 (281) | 96.4 | 15.31 | 20.8 | 0.91 | 60 |
| auto | boss | 58.4 | 50.9 | 16.68 | 19.15 | 25.75 | 127.93 | 6 | 5 | 6 (501) | 89.2 | 11.02 | 36.1 | 0.63 | 60 |
