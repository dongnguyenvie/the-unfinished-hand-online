# Perf bench (head-no-gpu-timer)

2026-11-30T21:38:21.710Z, `87500342` (with local changes) on dongnguyenvie/win-perf-170. win32, AMD Ryzen 9 8945HS w/ Radeon 780M Graphics, 31 GB, Windows_NT 10.0.26200; chromium 158.0.8127.88, ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| auto | town | 60 | 60 | 16.67 | 17.2 | 17.4 | 17.88 | 0 | 0 | 0 (0) | 71.2 | - | 30.1 | 0.58 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.67 | 17.19 | 17.45 | 18.5 | 0 | 0 | 0 (0) | 71 | - | 37.6 | 0.58 | 60 | 0 / 0 |
| auto | boss | 60 | 60 | 16.66 | 17.19 | 17.52 | 26.47 | 0 | 0 | 0 (0) | 71.5 | - | 56.5 | 0.45 | 60 | 0 / 0 |
