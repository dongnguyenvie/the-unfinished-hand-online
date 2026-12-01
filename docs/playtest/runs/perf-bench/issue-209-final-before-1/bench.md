# Perf bench (before)

2026-11-30T22:57:23.744Z, `ff0946f1` (with local changes) on HEAD. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.66 | 18.31 | 18.66 | 19.42 | 0 | 0 | 0 (0) | 70.6 | 1.8 | 21 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 60 | 16.66 | 18.23 | 18.71 | 19.3 | 0 | 0 | 0 (0) | 76.8 | 2.08 | 22.3 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 18.32 | 18.69 | 47.9 | 0 | 0 | 0 (0) | 83.1 | 2.56 | 40.1 | 0.55 | 60 | 0 / 0 |
| auto | town | 58.9 | 54 | 16.68 | 18.85 | 20.22 | 95.88 | 3 | 0 | 3 (193) | 89.7 | 11.09 | 17 | 1.04 | 60 | 10 / 20 |
| auto | field | 58.1 | 52 | 16.71 | 20.15 | 21.56 | 82.84 | 9 | 0 | 7 (398) | 98.3 | 16.02 | 19.3 | 0.84 | 60 | 13 / 15 |
| auto | boss | 59.3 | 52 | 16.67 | 18.36 | 21.3 | 108.06 | 4 | 3 | 4 (323) | 98.3 | 15.69 | 38.8 | 0.77 | 60 | 8 / 24 |
