# Perf bench (base)

2026-11-30T19:46:40.032Z, `fb7cd4d5` (with local changes) on dongnguyenvie/win-perf-170. win32, AMD Ryzen 9 8945HS w/ Radeon 780M Graphics, 31 GB, Windows_NT 10.0.26200; chromium 158.0.8127.88, ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| high | town | 60 | 60 | 16.67 | 17.04 | 17.38 | 35.85 | 0 | 0 | 0 (0) | 77.7 | - | 30 | 1 | 60 |
| high | field | 60 | 60 | 16.68 | 18.04 | 27.44 | 29.01 | 0 | 0 | 0 (0) | 72.3 | - | 34.3 | 1 | 60 |
| high | boss | 57.2 | 52 | 17.01 | 20.78 | 22.15 | 63.72 | 3 | 0 | 0 (0) | 93.6 | - | 58 | 1 | 60 |
| medium | town | 60 | 60 | 16.67 | 17.13 | 17.38 | 17.99 | 0 | 0 | 0 (0) | 70.7 | - | 28.7 | 0.75 | 60 |
| medium | field | 60 | 60 | 16.67 | 17.2 | 17.46 | 17.92 | 0 | 0 | 0 (0) | 70.9 | - | 33.6 | 0.75 | 60 |
| medium | boss | 60 | 60 | 16.66 | 17.11 | 17.53 | 23.1 | 0 | 0 | 0 (0) | 81.3 | - | 60 | 0.75 | 60 |
| low | town | 60 | 60 | 16.67 | 17.2 | 17.42 | 17.8 | 0 | 0 | 0 (0) | 70.6 | - | 28.4 | 0.55 | 60 |
| low | field | 60 | 60 | 16.67 | 17.22 | 17.47 | 18.87 | 0 | 0 | 0 (0) | 68.7 | - | 34.1 | 0.55 | 60 |
| low | boss | 49.3 | 42 | 19.97 | 26.53 | 34.02 | 38.35 | 0 | 0 | 0 (0) | 95.4 | - | 51.4 | 0.55 | 60 |
| auto | town | 60 | 60 | 16.67 | 17.16 | 17.42 | 18.15 | 0 | 0 | 0 (0) | 70.7 | - | 28.3 | 0.7 | 60 |
| auto | field | 51.1 | 49 | 18.83 | 26.32 | 33.24 | 44.7 | 0 | 0 | 0 (0) | 96.3 | - | 35.3 | 0.45 | 60 |
| auto | boss | 43.2 | 37 | 22.38 | 31.56 | 37.66 | 47.25 | 0 | 0 | 0 (0) | 96.3 | - | 49.9 | 0.45 | 60 |
