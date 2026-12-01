# Perf bench (after279)

2026-11-30T23:30:27.359Z, `80b6bfae` (with local changes) on HEAD. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.66 | 18.28 | 18.61 | 18.99 | 0 | 0 | 0 (0) | 72.4 | 1.88 | 18.1 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 60 | 16.66 | 18.03 | 18.55 | 19.04 | 0 | 0 | 0 (0) | 79.1 | 2.18 | 20.6 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 18.23 | 18.61 | 19.9 | 0 | 0 | 0 (0) | 84.2 | 2.52 | 34.7 | 0.55 | 60 | 0 / 0 |
| auto | town | 60 | 60 | 16.66 | 18.05 | 18.67 | 19.7 | 0 | 0 | 0 (0) | 84.7 | 4.35 | 15 | 0.7 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.66 | 18.23 | 18.69 | 19.01 | 0 | 0 | 0 (0) | 84.7 | 6.67 | 20.2 | 0.7 | 60 | 0 / 0 |
| auto | boss | 60 | 59 | 16.65 | 18.34 | 18.68 | 20.5 | 0 | 0 | 0 (0) | 92.6 | 12.86 | 35.1 | 0.7 | 60 | 0 / 0 |
