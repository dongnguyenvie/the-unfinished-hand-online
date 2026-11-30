# Perf bench (head)

2026-11-30T12:33:23.705Z, `9deef569` (with local changes) on dongnguyenvie/perf-169. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.66 | 17.6 | 18.49 | 18.88 | 0 | 0 | 0 (0) | 75 | 1.77 | 17 | 0.55 | 60 |
| low | field | 60 | 60 | 16.66 | 17.6 | 18.49 | 18.85 | 0 | 0 | 0 (0) | 80 | 1.89 | 16 | 0.55 | 60 |
| low | boss | 60 | 60 | 16.67 | 18.37 | 18.73 | 19.04 | 0 | 0 | 0 (0) | 84.5 | 2.8 | 34.3 | 0.55 | 60 |
| auto | town | 59.6 | 56 | 16.66 | 18.44 | 19.76 | 81.18 | 4 | 0 | 3 (182) | 88.3 | 8.55 | 15 | 0.95 | 60 |
| auto | field | 59 | 57 | 16.69 | 18.71 | 20.88 | 89.83 | 5 | 0 | 4 (249) | 93.9 | 13.96 | 16.7 | 0.89 | 60 |
| auto | boss | 58.7 | 52 | 16.67 | 18.69 | 26.66 | 136.82 | 3 | 2 | 3 (281) | 90.9 | 10.94 | 35.9 | 0.51 | 60 |
