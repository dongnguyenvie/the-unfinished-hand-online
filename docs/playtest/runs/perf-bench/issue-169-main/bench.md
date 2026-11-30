# Perf bench (main)

2026-11-30T12:41:42.702Z, `9deef569` on HEAD. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.66 | 18.49 | 18.69 | 19.24 | 0 | 0 | 0 (0) | 68.2 | 1.72 | 16.4 | 0.55 | 60 |
| low | field | 60 | 60 | 16.66 | 17.33 | 18.48 | 18.82 | 0 | 0 | 0 (0) | 78.3 | 1.88 | 15.4 | 0.55 | 60 |
| low | boss | 60 | 60 | 16.66 | 17.72 | 18.54 | 19.31 | 0 | 0 | 0 (0) | 85.3 | 2.58 | 34.4 | 0.55 | 60 |
| auto | town | 58.7 | 54 | 16.7 | 18.77 | 20.18 | 82.94 | 6 | 0 | 5 (285) | 91.1 | 12.41 | 14.8 | 0.98 | 60 |
| auto | field | 58.8 | 54.9 | 16.77 | 18.82 | 21.68 | 91.87 | 6 | 0 | 6 (371) | 98.8 | 16.53 | 17.2 | 0.89 | 60 |
| auto | boss | 58.5 | 53 | 16.68 | 18.96 | 26.78 | 132.63 | 4 | 2 | 4 (371) | 91.9 | 11.63 | 39.3 | 0.56 | 60 |
