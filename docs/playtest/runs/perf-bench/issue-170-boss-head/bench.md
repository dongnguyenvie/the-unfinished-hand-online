# Perf bench (head)

2026-11-30T21:32:07.953Z, `87500342` (with local changes) on dongnguyenvie/win-perf-170. win32, AMD Ryzen 9 8945HS w/ Radeon 780M Graphics, 31 GB, Windows_NT 10.0.26200; chromium 158.0.8127.88, ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; 60 s a scene after 10 s to settle; web build.

fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).

| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| high | boss | 60 | 60 | 16.67 | 17.15 | 17.39 | 17.91 | 0 | 0 | 0 (0) | 85.3 | - | 60.3 | 1 | 60 | 0 / 0 |
| medium | boss | 60 | 60 | 16.67 | 17.2 | 17.45 | 21.4 | 0 | 0 | 0 (0) | 71.8 | - | 57.9 | 0.75 | 60 | 0 / 0 |
| low | boss | 60 | 60 | 16.66 | 17.2 | 17.5 | 26.44 | 0 | 0 | 0 (0) | 71.5 | - | 56.6 | 0.55 | 60 | 0 / 0 |
| auto | boss | 60 | 60 | 16.66 | 17.18 | 17.48 | 18.18 | 0 | 0 | 0 (0) | 71.6 | - | 57 | 0.7 | 60 | 0 / 0 |
