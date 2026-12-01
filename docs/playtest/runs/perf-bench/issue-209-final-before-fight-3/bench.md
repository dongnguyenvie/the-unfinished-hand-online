# Perf bench (before)

2026-11-30T23:57:54.386Z, `ff0946f1` (with local changes) on HEAD. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | field | 60 | 60 | 16.65 | 18.15 | 18.6 | 19.45 | 0 | 0 | 0 (0) | 78 | 2.03 | 20.6 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 18.03 | 18.5 | 20.16 | 0 | 0 | 0 (0) | 85.5 | 2.94 | 38.6 | 0.55 | 60 | 0 / 0 |
| auto | field | 59.6 | 54 | 16.66 | 18.2 | 20.78 | 95.46 | 4 | 0 | 4 (263) | 96.4 | 16.68 | 21.1 | 0.9 | 60 | 10 / 28 |
| auto | boss | 59 | 55 | 16.71 | 18.53 | 21.32 | 107.73 | 4 | 2 | 4 (320) | 99.6 | 16.36 | 39.3 | 0.78 | 60 | 6 / 18 |
