# Perf bench (base)

2026-11-30T20:51:32.014Z, `b80570dd` (with local changes) on dongnguyenvie/win-perf-170. win32, AMD Ryzen 9 8945HS w/ Radeon 780M Graphics, 31 GB, Windows_NT 10.0.26200; chromium 158.0.8127.88, ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| high | town | 60 | 60 | 16.67 | 17.21 | 17.43 | 46.22 | 0 | 0 | 0 (0) | 71.3 | - | 30.9 | 1 | 60 | 0 / 0 |
| high | field | 60 | 60 | 16.67 | 17.22 | 17.47 | 18.24 | 0 | 0 | 0 (0) | 71.1 | - | 34.3 | 1 | 60 | 0 / 0 |
| high | boss | 59.8 | 58 | 16.64 | 19.42 | 20.6 | 21.98 | 0 | 0 | 0 (0) | 92.4 | - | 61.6 | 1 | 60 | 0 / 0 |
| medium | town | 60 | 60 | 16.67 | 17.16 | 17.4 | 18.26 | 0 | 0 | 0 (0) | 70.8 | - | 29.2 | 0.75 | 60 | 0 / 0 |
| medium | field | 60 | 60 | 16.67 | 17.1 | 17.45 | 18.24 | 0 | 0 | 0 (0) | 71.1 | - | 35.4 | 0.75 | 60 | 0 / 0 |
| medium | boss | 60 | 60 | 16.66 | 17.22 | 17.62 | 21.73 | 0 | 0 | 0 (0) | 78.4 | - | 64.9 | 0.75 | 60 | 0 / 0 |
| low | town | 60 | 60 | 16.67 | 17.14 | 17.43 | 18.14 | 0 | 0 | 0 (0) | 71 | - | 30.4 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 60 | 16.67 | 17.33 | 17.6 | 18.03 | 0 | 0 | 0 (0) | 66.8 | - | 34.9 | 0.55 | 60 | 0 / 0 |
| low | boss | 59.2 | 57 | 16.65 | 18.65 | 29.94 | 39.19 | 0 | 0 | 0 (0) | 90.3 | - | 65.6 | 0.55 | 60 | 0 / 0 |
| auto | town | 60 | 60 | 16.67 | 17.19 | 17.42 | 19.62 | 0 | 0 | 0 (0) | 70.8 | - | 29.3 | 0.8 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.67 | 17.25 | 17.54 | 19.09 | 0 | 0 | 0 (0) | 70.6 | - | 37.3 | 0.5 | 60 | 0 / 0 |
| auto | boss | 57.7 | 52 | 16.72 | 21.03 | 31.06 | 37.1 | 0 | 0 | 0 (0) | 90.3 | - | 61.5 | 0.45 | 60 | 2 / 2 |
