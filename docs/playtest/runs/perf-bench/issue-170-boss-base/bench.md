# Perf bench (base)

2026-11-30T21:25:54.012Z, `87500342` (with local changes) on dongnguyenvie/win-perf-170. win32, AMD Ryzen 9 8945HS w/ Radeon 780M Graphics, 31 GB, Windows_NT 10.0.26200; chromium 158.0.8127.88, ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| high | boss | 60 | 59 | 16.66 | 17.59 | 18.93 | 43.51 | 0 | 0 | 0 (0) | 84.6 | - | 61.5 | 1 | 60 | 0 / 0 |
| medium | boss | 60 | 60 | 16.66 | 17.21 | 17.52 | 22.63 | 0 | 0 | 0 (0) | 72.4 | - | 59 | 0.75 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 17.21 | 17.49 | 23.24 | 0 | 0 | 0 (0) | 71.6 | - | 58.6 | 0.55 | 60 | 0 / 0 |
| auto | boss | 60 | 60 | 16.67 | 17.18 | 17.48 | 28.68 | 0 | 0 | 0 (0) | 72.7 | - | 58.7 | 0.7 | 60 | 1 / 1 |
