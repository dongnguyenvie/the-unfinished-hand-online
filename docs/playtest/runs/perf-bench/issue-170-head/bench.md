# Perf bench (head)

2026-11-30T20:24:14.384Z, `339605df` on dongnguyenvie/win-perf-170. win32, AMD Ryzen 9 8945HS w/ Radeon 780M Graphics, 31 GB, Windows_NT 10.0.26200; chromium 158.0.8127.88, ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| high | town | 60 | 60 | 16.67 | 18.37 | 18.99 | 33.3 | 0 | 0 | 0 (0) | 88.9 | - | 29.4 | 1 | 60 |
| high | field | 60 | 60 | 16.67 | 17.05 | 17.39 | 18.47 | 0 | 0 | 0 (0) | 78.8 | - | 33 | 1 | 60 |
| high | boss | 53.5 | 50 | 18.26 | 22.52 | 23.76 | 66.96 | 2 | 0 | 1 (52) | 94.9 | - | 53 | 1 | 60 |
| medium | town | 60 | 60 | 16.67 | 17.18 | 17.43 | 18.03 | 0 | 0 | 0 (0) | 70.8 | - | 27.6 | 0.75 | 60 |
| medium | field | 60 | 60 | 16.67 | 17.18 | 17.48 | 17.97 | 0 | 0 | 0 (0) | 70.9 | - | 34 | 0.75 | 60 |
| medium | boss | 60 | 60 | 16.67 | 17.22 | 17.73 | 21.33 | 0 | 0 | 0 (0) | 74.8 | - | 61.7 | 0.75 | 60 |
| low | town | 60 | 60 | 16.67 | 17.06 | 17.33 | 17.88 | 0 | 0 | 0 (0) | 70.7 | - | 27.8 | 0.55 | 60 |
| low | field | 60 | 60 | 16.67 | 17.15 | 17.45 | 18.8 | 0 | 0 | 0 (0) | 70.7 | - | 32.8 | 0.55 | 60 |
| low | boss | 59.7 | 58 | 16.67 | 17.48 | 19.69 | 31.83 | 0 | 0 | 0 (0) | 81.8 | - | 58 | 0.55 | 60 |
| auto | town | 60 | 60 | 16.67 | 17.15 | 17.39 | 17.86 | 0 | 0 | 0 (0) | 70.8 | - | 28.2 | 0.7 | 60 |
| auto | field | 60 | 60 | 16.67 | 17.26 | 17.57 | 20.27 | 0 | 0 | 0 (0) | 70.9 | - | 33.8 | 0.45 | 60 |
| auto | boss | 53.2 | 45.9 | 17.68 | 25.3 | 30.51 | 35.02 | 0 | 0 | 0 (0) | 94.7 | - | 54.8 | 0.45 | 60 |
