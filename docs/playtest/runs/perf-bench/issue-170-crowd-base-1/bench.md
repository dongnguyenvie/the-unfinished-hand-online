# Perf bench (base)

2026-11-30T22:00:46.676Z, `565cce1e` (with local changes) on dongnguyenvie/win-perf-170. win32, AMD Ryzen 9 8945HS w/ Radeon 780M Graphics, 31 GB, Windows_NT 10.0.26200; chromium 158.0.8127.88, ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| high | boss | 59.9 | 60 | 16.65 | 18.7 | 19.68 | 25.74 | 0 | 0 | 0 (0) | 89.9 | - | 66.4 | 1 | 60 | 0 / 0 |
| medium | boss | 60 | 60 | 16.66 | 17.29 | 18.12 | 22.08 | 0 | 0 | 0 (0) | 71.2 | - | 65.5 | 0.75 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.68 | 17.33 | 18.22 | 41.86 | 0 | 0 | 0 (0) | 70.9 | - | 72.2 | 0.55 | 60 | 0 / 0 |
| auto | boss | 59.8 | 59 | 16.66 | 17.4 | 19.96 | 33.56 | 0 | 0 | 0 (0) | 83.4 | - | 66 | 0.45 | 60 | 4 / 4 |
