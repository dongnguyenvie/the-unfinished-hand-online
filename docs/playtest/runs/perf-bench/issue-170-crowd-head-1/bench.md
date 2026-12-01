# Perf bench (head)

2026-11-30T22:07:03.160Z, `565cce1e` (with local changes) on dongnguyenvie/win-perf-170. win32, AMD Ryzen 9 8945HS w/ Radeon 780M Graphics, 31 GB, Windows_NT 10.0.26200; chromium 158.0.8127.88, ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| high | boss | 60 | 60 | 16.66 | 17.32 | 17.99 | 31.26 | 0 | 0 | 0 (0) | 77.4 | - | 63.8 | 1 | 60 | 0 / 0 |
| medium | boss | 60 | 60 | 16.67 | 17.31 | 17.97 | 54.37 | 1 | 0 | 0 (0) | 70.9 | - | 62.1 | 0.75 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 17.27 | 17.78 | 22.2 | 0 | 0 | 0 (0) | 70.8 | - | 67.3 | 0.55 | 60 | 0 / 0 |
| auto | boss | 55.1 | 48 | 17.08 | 22.53 | 30.03 | 36.59 | 0 | 0 | 0 (0) | 92.8 | - | 63.3 | 0.7 | 60 | 0 / 0 |
