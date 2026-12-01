# Perf bench (after279)

2026-11-30T23:52:34.968Z, `80b6bfae` (with local changes) on HEAD. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | field | 60 | 60 | 16.66 | 18.33 | 18.61 | 18.75 | 0 | 0 | 0 (0) | 78.5 | 2.22 | 16.1 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 18.36 | 18.64 | 19.28 | 0 | 0 | 0 (0) | 85 | 3.2 | 34.9 | 0.55 | 60 | 0 / 0 |
| auto | field | 59.9 | 59 | 16.66 | 18 | 18.67 | 168.38 | 1 | 1 | 0 (0) | 84.7 | 5.69 | 15.2 | 0.7 | 60 | 0 / 0 |
| auto | boss | 60 | 60 | 16.67 | 18.43 | 18.7 | 19.64 | 0 | 0 | 0 (0) | 87.6 | 8.66 | 34.7 | 0.7 | 60 | 0 / 0 |
