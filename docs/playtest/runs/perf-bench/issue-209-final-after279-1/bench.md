# Perf bench (after279)

2026-11-30T23:05:45.667Z, `80b6bfae` (with local changes) on HEAD. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.65 | 18.45 | 18.8 | 20.8 | 0 | 0 | 0 (0) | 70.1 | 1.8 | 20.9 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 60 | 16.66 | 17.96 | 18.63 | 19.76 | 0 | 0 | 0 (0) | 76 | 1.76 | 18.3 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.64 | 18.29 | 18.74 | 19.62 | 0 | 0 | 0 (0) | 82.4 | 2.53 | 37.6 | 0.55 | 60 | 0 / 0 |
| auto | town | 60 | 60 | 16.65 | 18.19 | 18.7 | 19.62 | 0 | 0 | 0 (0) | 85 | 3.4 | 17.1 | 0.7 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.63 | 18.18 | 18.7 | 21.24 | 0 | 0 | 0 (0) | 80 | 2.45 | 18.9 | 0.55 | 60 | 0 / 0 |
| auto | boss | 60 | 60 | 16.64 | 18.3 | 18.78 | 19.64 | 0 | 0 | 0 (0) | 84 | 2.77 | 36.4 | 0.6 | 60 | 0 / 0 |
