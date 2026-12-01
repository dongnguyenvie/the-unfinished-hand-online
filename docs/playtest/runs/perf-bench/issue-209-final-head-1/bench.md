# Perf bench (head)

2026-11-30T23:14:01.930Z, `a2e9d670` (with local changes) on dongnguyenvie/fx-perf-209. Mac16,10, Apple M4, 16 GB, Darwin 25.1.0; chromium 158.0.8127.38, ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.67 | 18.27 | 18.67 | 20.42 | 0 | 0 | 0 (0) | 70.5 | 1.8 | 21.8 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 60 | 16.66 | 18.22 | 18.63 | 23.3 | 0 | 0 | 0 (0) | 77.4 | 2.17 | 17 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 18.38 | 18.66 | 21.51 | 0 | 0 | 0 (0) | 80.5 | 2.63 | 38.1 | 0.55 | 60 | 0 / 0 |
| auto | town | 60 | 60 | 16.67 | 18.38 | 18.59 | 19.64 | 0 | 0 | 0 (0) | 84.1 | 3.65 | 15.3 | 0.7 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.66 | 18.51 | 18.67 | 22.72 | 0 | 0 | 0 (0) | 80.1 | 2.7 | 16 | 0.6 | 60 | 0 / 0 |
| auto | boss | 60 | 60 | 16.66 | 18.43 | 18.68 | 20.14 | 0 | 0 | 0 (0) | 83.3 | 4.61 | 35.2 | 0.65 | 60 | 0 / 0 |
