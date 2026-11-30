# Windows (geekom): sign-in before the world (2026-11-30)

Players on Windows: "lag thế", "lag không đăng ký tài khoản được luôn". Measured with `node apps/web/tools/load-bench.mjs`
on the GEEKOM A8 MAX (Radeon 780M, ANGLE D3D11), Chrome 158 and Edge 157, a new profile per run. Numbers, machine
and method: [docs/performance.md](../../../performance.md), "Windows (geekom): sign-in before the world"; every run in
`runs.json` (milestones in ms from navigation, long tasks, long animation frames, frames each second).

## Verdict

The game does not lag once in a zone (Graphics Auto holds 60 fps). The sign-in and sign-up card did: on `main` it is
usable only after the world's first frames (6–12 s here) and then, for 35–40 s, a key shows 1–5 s late because the
title warms the figure programs one draw at a time, each holding Chrome's GPU process (which also paints the page) for
0.5–3 s on D3D11. On the branch the card is usable in about 1 s and keys show in 24–32 ms; the world is drawn behind the
card when the player stops typing.

## Shots

| File | What |
| --- | --- |
| `01-live-main-chrome-4s-loader.jpg` | live `main`, 4 s: the first-load screen while the world's first frame is built |
| `02-live-main-chrome-10.7s-card.jpg` | live `main`, 10.7 s: the card, usable from here |
| `03-branch-chrome-1.1s-card-on-paper.jpg` | branch, 1.1 s: the card usable on the paper |
| `04-branch-chrome-16s-typing.jpg` | branch, 16 s: typing, the world not drawn yet |
| `05-branch-chrome-world-behind-card.jpg` | branch: the world drawn behind the card after the typing stopped |
| `06-branch-msedge-card.jpg` | branch, Edge, 0.9 s |
| `07-branch-phone-4g-card.jpg` | branch, phone profile on slow 4G, 4.4 s |
| `08-live-main-phone-4g-4s-loader.jpg` | live `main`, phone profile on slow 4G, 4 s |
