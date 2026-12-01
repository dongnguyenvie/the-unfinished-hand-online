# Perf bench (before)

2026-12-01T00:03:16.711Z, `ff0946f1` (with local changes) on HEAD. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | field | 60 | 60 | 16.66 | 18.25 | 18.59 | 18.96 | 0 | 0 | 0 (0) | 77 | 2.04 | 19.6 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 18.21 | 18.6 | 19.53 | 0 | 0 | 0 (0) | 85.8 | 3.04 | 34.2 | 0.55 | 60 | 0 / 0 |
| auto | field | 59.5 | 55.9 | 16.67 | 18.47 | 20.8 | 89.75 | 5 | 0 | 4 (258) | 96.1 | 16.47 | 19.8 | 0.9 | 60 | 10 / 28 |
| auto | boss | 59.1 | 55 | 16.69 | 18.52 | 19.4 | 94.15 | 4 | 0 | 4 (304) | 93.3 | 12 | 36.9 | 0.74 | 60 | 8 / 20 |
