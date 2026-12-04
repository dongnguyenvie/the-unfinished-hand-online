# Perf bench (B2)

2026-12-04T01:29:10.753Z, `83b4118b` on dongnguyenvie/branches-perf. Mac16,10, Apple M4, 16 GB, Darwin 24.5.0; chromium 157.0.8103.81, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build; Graphics auto pinned at scale 0.7, canvas ratio 1.5.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.63 | 18.27 | 18.84 | 20 | 0 | 0 | 0 (0) | 34.8 | 1.29 | 24.8 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 60 | 16.61 | 18.05 | 18.65 | 19.85 | 0 | 0 | 0 (0) | 41 | 1.4 | 30.8 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.61 | 18.23 | 18.77 | 22.07 | 0 | 0 | 0 (0) | 63.2 | 1.22 | 47.3 | 0.55 | 60 | 0 / 0 |
| auto | town | 60 | 60 | 16.62 | 18.12 | 18.62 | 20.07 | 0 | 0 | 0 (0) | 92.3 | 3.22 | 19.6 | 0.7 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.63 | 17.87 | 18.59 | 19.41 | 0 | 0 | 0 (0) | 91.6 | 3.61 | 27.6 | 0.7 | 60 | 0 / 0 |
| auto | boss | 60 | 60 | 16.65 | 18.08 | 18.64 | 20.46 | 0 | 0 | 0 (0) | 91 | 6.47 | 45.7 | 0.7 | 60 | 0 / 0 |
