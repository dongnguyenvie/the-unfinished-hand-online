# Perf bench (head)

2026-11-30T21:08:11.897Z, `b80570dd` on dongnguyenvie/win-perf-170. win32, AMD Ryzen 9 8945HS w/ Radeon 780M Graphics, 31 GB, Windows_NT 10.0.26200; chromium 158.0.8127.88, ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| high | town | 60 | 60 | 16.67 | 17.42 | 18.12 | 51.94 | 1 | 0 | 0 (0) | 71.3 | - | 30.4 | 1 | 60 | 0 / 0 |
| high | field | 60 | 60 | 16.67 | 17.22 | 17.45 | 17.74 | 0 | 0 | 0 (0) | 71.1 | - | 34.3 | 1 | 60 | 0 / 0 |
| high | boss | 60 | 60 | 16.65 | 17.41 | 18.1 | 39.8 | 0 | 0 | 0 (0) | 86 | - | 61.6 | 1 | 60 | 0 / 0 |
| medium | town | 60 | 60 | 16.67 | 17.19 | 17.42 | 17.81 | 0 | 0 | 0 (0) | 70.8 | - | 29.5 | 0.75 | 60 | 0 / 0 |
| medium | field | 60 | 60 | 16.67 | 17.13 | 17.43 | 17.87 | 0 | 0 | 0 (0) | 71.1 | - | 35.2 | 0.75 | 60 | 0 / 0 |
| medium | boss | 60 | 60 | 16.67 | 17.33 | 17.87 | 20.97 | 0 | 0 | 0 (0) | 71.8 | - | 65.6 | 0.75 | 60 | 0 / 0 |
| low | town | 60 | 60 | 16.67 | 17.09 | 17.39 | 18.22 | 0 | 0 | 0 (0) | 70.9 | - | 30.3 | 0.55 | 60 | 0 / 0 |
| low | field | 60 | 60 | 16.67 | 17.26 | 17.51 | 17.91 | 0 | 0 | 0 (0) | 67.1 | - | 34.9 | 0.55 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 17.22 | 17.61 | 22.07 | 0 | 0 | 0 (0) | 78.5 | - | 58.8 | 0.55 | 60 | 0 / 0 |
| auto | town | 60 | 60 | 16.67 | 17.2 | 17.44 | 19.33 | 0 | 0 | 0 (0) | 70.8 | - | 29.4 | 0.7 | 60 | 0 / 0 |
| auto | field | 60 | 60 | 16.67 | 17.25 | 17.53 | 17.97 | 0 | 0 | 0 (0) | 70.9 | - | 35.6 | 0.7 | 60 | 0 / 0 |
| auto | boss | 52.2 | 45 | 18.52 | 26.17 | 31.01 | 36.66 | 0 | 0 | 0 (0) | 95.1 | - | 54.1 | 0.6 | 60 | 0 / 0 |
