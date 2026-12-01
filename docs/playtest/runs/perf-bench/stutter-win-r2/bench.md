# Perf bench (win-main-r2)

2026-12-01T02:59:57.699Z, `a41282c4` on dongnguyenvie/perf-lag-win. win32, AMD Ryzen 9 8945HS w/ Radeon 780M Graphics, 31 GB, Windows_NT 10.0.26200; chromium 158.0.8127.88, ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.65 | 17.28 | 18.13 | 22.91 | 0 | 0 | 0 (0) | 71.8 | - | 38.1 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 60 | 16.66 | 17.42 | 17.95 | 18.73 | 0 | 0 | 0 (0) | 73.2 | - | 44 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 17.36 | 18.46 | 20.46 | 0 | 0 | 0 (0) | 73.7 | - | 77.2 | 0.55 | 60 | 0 / 0 |
| auto | town | 60 | 60 | 16.66 | 17.13 | 17.55 | 21.05 | 0 | 0 | 0 (0) | 75.6 | - | 40 | 0.7 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.66 | 17.54 | 17.95 | 18.63 | 0 | 0 | 0 (0) | 73.8 | - | 43.3 | 0.7 | 60 | 0 / 0 |
| auto | boss | 59.9 | 60 | 16.66 | 17.4 | 19.08 | 27.67 | 0 | 0 | 0 (0) | 80.1 | - | 76.3 | 0.75 | 60 | 0 / 0 |
