# Perf bench (head-tight)

2026-11-30T22:14:13.697Z, `565cce1e` (with local changes) on dongnguyenvie/win-perf-170. win32, AMD Ryzen 9 8945HS w/ Radeon 780M Graphics, 31 GB, Windows_NT 10.0.26200; chromium 158.0.8127.88, ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| high | boss | 60 | 60 | 16.67 | 17.47 | 18.18 | 23.49 | 0 | 0 | 0 (0) | 82.2 | - | 59.8 | 1 | 60 | 0 / 0 |
| medium | boss | 60 | 60 | 16.67 | 17.3 | 17.72 | 19.34 | 0 | 0 | 0 (0) | 70.8 | - | 59 | 0.75 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 17.22 | 17.78 | 20.25 | 0 | 0 | 0 (0) | 70.8 | - | 61.8 | 0.55 | 60 | 0 / 0 |
| auto | boss | 56.3 | 49 | 16.9 | 21.8 | 29.35 | 42.68 | 0 | 0 | 0 (0) | 92.1 | - | 57.5 | 0.6 | 60 | 0 / 0 |
