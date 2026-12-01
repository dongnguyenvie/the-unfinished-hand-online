# Perf bench (win-main-r1)

2026-12-01T02:51:07.356Z, `a41282c4` on dongnguyenvie/perf-lag-win. win32, AMD Ryzen 9 8945HS w/ Radeon 780M Graphics, 31 GB, Windows_NT 10.0.26200; chromium 158.0.8127.88, ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 | 60 | 16.67 | 17.16 | 17.56 | 26.86 | 0 | 0 | 0 (0) | 71.6 | - | 39.8 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 60 | 16.66 | 17.49 | 18.11 | 19.28 | 0 | 0 | 0 (0) | 71.9 | - | 43 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 17.21 | 17.91 | 21.59 | 0 | 0 | 0 (0) | 79.5 | - | 74.3 | 0.55 | 60 | 0 / 0 |
| auto | town | 60 | 60 | 16.66 | 17.13 | 17.5 | 17.95 | 0 | 0 | 0 (0) | 76.2 | - | 39.1 | 0.6 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.66 | 17.45 | 17.99 | 19 | 0 | 0 | 0 (0) | 74 | - | 42.6 | 0.6 | 60 | 0 / 0 |
| auto | boss | 59.8 | 59 | 16.67 | 17.41 | 19.23 | 28.38 | 0 | 0 | 0 (0) | 77.9 | - | 71 | 0.75 | 60 | 0 / 0 |
