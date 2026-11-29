# Windows (geekom): does the live game lag? (2026-11-30)

The live game, `/play/` after the #111 redeploy, on a GEEKOM A8 MAX (Ryzen 9 8945HS, Radeon 780M, 32 GB, Windows 11
Pro 26200, 1920 × 1080 at 100 %), in the installed Chrome 158 and Edge 157 on the real GPU. Numbers, machine and
method: [docs/performance.md](../../../performance.md), "Windows (geekom), the live site".

Issue 119 fixed the first visit (the world in 7–9 s on a cold cache, no GPU hang): `docs/performance.md`, "Windows
(geekom): the shader compile", and `docs/playtest/runs/first-visit/`.

## Verdict

Once running, it does not lag: 60 fps in town, the market street, the field and fights, with a zone RTT of about
3.6 ms. **The first visit never gets there:** the D3D11 shader compile freezes the page for 65–100 s, then hangs the GPU
process, which Chrome (and Edge) kill. The WebGL context is lost, the canvas stays white and the client logs thousands
of `Shader "…" failed to compile` errors. That is a rendering problem specific to Windows and D3D11, not the network.

## Top causes

1. **The world shader takes 65–87 s to compile on ANGLE D3D11.** `getProgramParameter(LINK_STATUS)` for `world:high`
   (and `world:low`) blocks the main thread that long in Chrome and Edge. On `--use-angle=gl` the same shader takes
   4.7 s. `vendor/gfx/gl.js` checks `COMPILE_STATUS`/`LINK_STATUS` right after compiling, so the page waits on it.
2. **The next compile hangs the GPU process.** `chrome://gpu` shows "GPU process crashed! Exit code: RESULT_CODE_HUNG"
   once per load. The context is lost and not restored, so every entity and fx shader then fails with an empty log. The
   shader cache is never filled, so every reload does the same. With the watchdog off (a diagnostic), the compiles
   finish after about 143 s, and from then on plain Chrome loads in 2.3 s and plays at 60 fps.
3. **First-use hitches of 0.7–1.1 s** on the first walk and the first fight, with the main thread free and no new
   program linked. They did not come back on a second fight. Most likely ANGLE builds D3D shader variants on first draw
   (not verified).

## Bug found on every platform (not Windows): a new hero never enters the game

Steps: sign in, open the realm, create a hero. The character is created (`POST /v1/mmo/characters` 201), but the button
stays on "Đang tạo…" (Creating…) and the game never starts (`06-enter.jpg` in this folder, kept local). Cause:
`onCreateHero` in `apps/web/src/features/mmo/mmo-boot.tsx` sets `busy.value = true`, then calls
`enterCharacter(created)`, which starts with `if (!zoneApi || busy.value) return;` (the guard from #104). A reload shows
the hero in the list, and its Enter game button works.

## Shots

`04-realm-after-gpu-hang.jpg`: the realm card over the blank canvas after the GPU process was killed. The play shots
(town, market, field, fights) are kept in the worker's folder, not committed: they show the hero's name.
