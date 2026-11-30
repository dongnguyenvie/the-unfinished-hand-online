# Perf bench (main)

2026-11-30T10:42:33.761Z, `d45c0294` (with local changes) on perf-bench-173. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.66 | 18.44 | 18.79 | 19.95 | 0 | 0 | 0 (0) | 75.5 | 2.25 | 16.9 | 0.55 | 60 |
| low | field | 60 | 60 | 16.66 | 18.4 | 18.64 | 26.77 | 0 | 0 | 0 (0) | 74.6 | 1.83 | 17.4 | 0.55 | 60 |
| low | boss | 60 | 60 | 16.66 | 18.31 | 18.73 | 45.55 | 0 | 0 | 0 (0) | 83.4 | 2.84 | 45.8 | 0.55 | 60 |
| auto | town | 59.4 | 54 | 16.67 | 18.43 | 19.54 | 163.41 | 4 | 1 | 3 (185) | 88.9 | 8.69 | 18.9 | 1.08 | 60 |
| auto | field | 58.6 | 53 | 16.95 | 18.91 | 22.05 | 103.02 | 7 | 1 | 6 (395) | 96.1 | 13.19 | 28.6 | 0.9 | 60 |
| auto | boss | 57.8 | 51 | 16.72 | 19.63 | 31.81 | 130.88 | 5 | 1 | 5 (392) | 93.4 | 14.44 | 35.6 | 0.53 | 60 |
