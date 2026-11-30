# Perf bench (main)

2026-11-30T10:50:24.925Z, `d45c0294` (with local changes) on perf-bench-173. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.65 | 18.04 | 18.6 | 19.16 | 0 | 0 | 0 (0) | 70.2 | 1.66 | 19.4 | 0.55 | 60 |
| low | field | 60 | 60 | 16.66 | 18.24 | 18.55 | 19.17 | 0 | 0 | 0 (0) | 77.6 | 1.73 | 17.5 | 0.55 | 60 |
| low | boss | 60 | 60 | 16.65 | 18.24 | 18.69 | 38.29 | 0 | 0 | 0 (0) | 81.2 | 2.31 | 38.3 | 0.55 | 60 |
| auto | town | 59.2 | 54 | 16.68 | 18.61 | 19.95 | 82.98 | 4 | 0 | 3 (185) | 88.3 | 7.87 | 24.4 | 0.83 | 60 |
| auto | field | 59.4 | 55 | 16.67 | 18.39 | 20.81 | 87.1 | 5 | 0 | 4 (257) | 97.9 | 16.84 | 19.5 | 0.91 | 60 |
| auto | boss | 58.3 | 49 | 16.68 | 19.69 | 26.92 | 133.77 | 4 | 4 | 4 (380) | 89.8 | 11.92 | 36.2 | 0.56 | 60 |
