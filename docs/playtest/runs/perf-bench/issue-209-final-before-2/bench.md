# Perf bench (before)

2026-11-30T23:38:41.249Z, `ff0946f1` (with local changes) on HEAD. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.66 | 17.66 | 18.51 | 19 | 0 | 0 | 0 (0) | 75.2 | 1.81 | 14.8 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 59 | 16.66 | 18.41 | 18.6 | 19.57 | 0 | 0 | 0 (0) | 80.4 | 2.37 | 17 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 18.54 | 18.7 | 18.89 | 0 | 0 | 0 (0) | 83.7 | 2.64 | 32.2 | 0.55 | 60 | 0 / 0 |
| auto | town | 59.5 | 56 | 16.66 | 18.62 | 19.97 | 79.62 | 3 | 0 | 3 (175) | 92.5 | 13.29 | 13.6 | 0.93 | 60 | 7 / 19 |
| auto | field | 58.5 | 54 | 16.73 | 19.13 | 20.82 | 74.58 | 3 | 0 | 3 (160) | 97.9 | 15.51 | 21.1 | 0.98 | 60 | 13 / 15 |
| auto | boss | 59.3 | 54 | 16.67 | 18.26 | 20.93 | 107.77 | 5 | 4 | 4 (340) | 99.3 | 15.89 | 33.3 | 0.79 | 60 | 9 / 25 |
