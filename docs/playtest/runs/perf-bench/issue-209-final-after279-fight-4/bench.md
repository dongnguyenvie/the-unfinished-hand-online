# Perf bench (after279)

2026-12-01T00:08:36.555Z, `80b6bfae` (with local changes) on HEAD. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | field | 60 | 60 | 16.67 | 18.42 | 18.78 | 19.52 | 0 | 0 | 0 (0) | 75.6 | 2.14 | 24.4 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.67 | 18.34 | 18.69 | 19.96 | 0 | 0 | 0 (0) | 84.7 | 3.03 | 41.7 | 0.55 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.67 | 18.37 | 18.93 | 19.87 | 0 | 0 | 0 (0) | 82.3 | 5.49 | 24.6 | 0.65 | 60 | 0 / 0 |
| auto | boss | 60 | 60 | 16.66 | 18.26 | 18.6 | 21.24 | 0 | 0 | 0 (0) | 85.4 | 5.49 | 40.3 | 0.65 | 60 | 0 / 0 |
