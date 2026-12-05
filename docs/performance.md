# Performance

Budgets: `docs/specs/client.md` §0.2, §3.2, §6.6, §6.7, §7.4 and `docs/specs/server.md` §2, §9.
This file records the sim (`rb_sim_*`, `rb_bin_wasm`) numbers, then the browser numbers of the client (engine and
renderers), then the server numbers (`docs/specs/server.md` §8, §10) in the last section.

> **The arena shooter is gone** (`docs/decisions.md`, "Arena shooter removed", 2026-11-29). The sections measured on
> it (the 50k world, `arena8` and `arena8-sync`, L1 to L3, B2, T9, T10, the Playwright suites, solo start latency)
> are kept as records of that code; their commands (`scripts/bench-wasm.mjs`, `scripts/check-wasm-hash.mjs`,
> `test:e2e`, `test:perf`, `test:online`, the arena load scenarios) no longer exist. The client is measured with
> `pnpm e2e render-perf` and the server with `pnpm load:zone` and `pnpm load:ramp`.

> **The raymarched world is gone** (`docs/decisions.md`, 2026-12-03). The sections that set the mesh world against it are kept as
> records; what they were run with (`?meshworld`, `MW_MESH`, `E2E_MESHWORLD`, `meshTerrain`, `--mesh`, `--meshprops`, `--split`, `--path=terrain`
> and the old side of `world-bench`) no longer exists. The figures are still raymarched.

## The paper doll's picture (2026-12-05)

`PencilView.portrait` (the bag's paper doll, client.md §10.3) on an Apple M2, Chrome headless with ANGLE Metal, the
hero-sheet page at 1280×720 on the field, a 240×340 picture: 1.8 ms for a Warden in plate +7 at noon, 0.9 ms for an
Emberwright in a robe +5 at night, `gl.finish()` included. That time is spent once per ask (the doll opens or resizes,
the worn gear changes, a turn), not each frame. The frame drawn after it looked the same as the one before it (compared
by eye) (the camera is put back). A drag that turns the hero asks for at most one picture a frame: the Warden turned to
0°, 45°, −45° and 180° took 0.7 to 1.2 ms a picture.

## The new strokes against the old (2026-12-05)

A rough comparison on purpose: one shader pass, about a minute a run, no interleaved frames of the game. The same figures,
models, camera and size in one page, only the stroke functions swapped, each variant in turn and back, 10 goes; ms of the
figures' pass alone, every figure drawn (no sprite cache), to the end of a `readPixels`. 1600 × 900, Graphics Low, headed
Chrome. **Mac:** Mac mini M4, Metal. **Windows:** geekom, Radeon 780M, ANGLE D3D11. Median, and against the old in the same go.

| variant | Mac: 32 townsfolk | Mac: 32 monsters | Mac: boss close | Win: 32 townsfolk | Win: 32 monsters | Win: boss close |
| --- | --: | --: | --: | --: | --: | --: |
| old (`pencilLay`) | 2.52 | 1.75 | 1.74 | 1.98 | 0.92 | 0.68 |
| old, the neighbouring strokes asked too | 3.02 (+17 %) | 2.06 (+19 %) | 1.83 (+9 %) | 2.03 (+3 %) | 1.10 (+22 %) | 0.74 (+10 %) |
| old, the soft lay only | 1.68 (−33 %) | 0.95 (−36 %) | 1.19 (−24 %) | 1.82 (0 %) | 0.88 (−3 %) | 0.66 (−2 %) |
| the hero's of #464 (9 noises) | 1.60 (−38 %) | 0.89 (−49 %) | 0.93 (−45 %) | 1.75 (−16 %) | 0.63 (−29 %) | 0.48 (−30 %) |
| the same, noise from a texture | 1.22 (−50 %) | 0.68 (−60 %) | 0.71 (−56 %) | 1.33 (−33 %) | 0.54 (−40 %) | 0.40 (−41 %) |
| the hero's, 6 noises | 1.42 (−42 %) | 0.77 (−51 %) | 0.82 (−51 %) | 1.62 (−29 %) | 0.60 (−35 %) | 0.45 (−34 %) |
| lay and hatch share 3 noises | 1.35 (−45 %) | 0.67 (−61 %) | 0.80 (−54 %) | 1.53 (−34 %) | 0.55 (−41 %) | 0.41 (−40 %) |
| **the same, from a texture (chosen)** | **1.20 (−51 %)** | **0.61 (−60 %)** | **0.64 (−60 %)** | **1.53 (−30 %)** | **0.52 (−44 %)** | **0.37 (−45 %)** |

The townsfolk on Windows are noisy (one variant's goes lie between 1.1 and 3.6 ms), so their order there says little. The
variants are in commit `520cd65a` (`pnpm strokes:bench --variants=1`).

What was built, old against new (`pnpm strokes:bench --graphics=low --rounds=4 --ms=80`; the world 6 rounds on the Mac and 8 on Windows):

| what | Mac | Windows |
| --- | --: | --: |
| townsfolk / in worn gear / monsters / boss, meshes, figures' pass | −57 / −41 / −60 / −59 % | −38 / −27 / −39 / −46 % |
| the same, a whole frame with the sprite cache, as in play | −5 / −5 / −1 / −19 % | +5 / −2 / +2 / −12 % |
| raymarched townsfolk / monsters, figures' pass (hashed noise) | −34 to −40 / −24 to −26 % | −4 / −2 % |
| the world's final pass: town / forest / field | −5 / −2 / −3 % | 0 / −2 / +1 % |

- **In play the gain is small**, because the sprite cache redraws few figures a frame: a boss close up gains, a crowd is level
  within the noise (about ±5 % on Windows in this short run).
- **Raymarched figures read the noise from hashes:** with the texture the Mac's gain fell from about a quarter to 2 to 4 %.
- **Not measured:** an iPhone or any phone, the cold load, `perf:bench`. The number of programs is the same by design: the
  strokes are a define, and a page has one set.

## The modelled heroes (2026-12-04)

`pnpm hero:sheet cost` and `pnpm bake:hero`; Mac mini M4, 16 GB, headless Chrome on Metal, 1280 × 720, Graphics High, the default
camera over a field, a frame timed to the end of a `readPixels`, three rounds in turn. Other agents were working on the machine.

| | classic | new |
| --- | --: | --: |
| triangles in the files, level 0 / 1 | 59,663 / 12,898 | 70,320 / 18,538 |
| file as served (nothing compresses `.glb` or `.bin` there) | 755 kB | **573 kB** |
| a frame with 1 hero, ms (three rounds) | 2.34, 2.09, 2.13 | 2.23, 2.59, 2.30 |
| a frame with 40 heroes, ms | 3.01, 3.26, 3.01 | 2.51, 2.78, 2.82 |

- **No slower with 40 heroes; with 1 the difference is inside the noise.** Not measured: a phone, Windows, the GPU alone.
- **First load:** 182 kB less at the title. A town also fetches the humanoid's 755 kB for its townsfolk, so a visit that
  reaches one downloads 573 kB more than before in all, after the title.
- A dressed hero is about 18,000 triangles near and 4,800 at play distance (the classic one about 3,000 there).

## The class branches against the live game (issue 403, 2026-12-04)

**Is the release slower than what is live? Not by anything this can measure.** (#435, #437 and #438 reached
`class-branches` after these runs and are not in them.) `main` (`2c7c22a1`, A) against
`class-branches` (`2008ae6c` with the bench's pin, B), **three runs each, interleaved A B B A A B**, the same harness,
both production web builds, Graphics Auto **held at scale 0.7, canvas ratio 1.5** in both (`PERF_PIN=0.7:1.5`; Low is
fixed by itself at 0.55 and 1). **Machine:** Mac mini M4, 16 GB, Darwin 24.5.0, Chromium 157, 1440 × 900 at ratio 2, 60 s
a window, on AC power, no other agent working; 1-minute load 1.6 to 4.3 (median 2.7, much of it the bench's own game
server), with the user's own Chrome, a container VM and the window server in the background
([load](playtest/runs/perf-bench/release-ab/load.log)). Runs: `playtest/runs/perf-bench/release-ab/`. Each cell is the
mean of three (lowest–highest).

| Graphics, scene | build | fps | ft p95 ms | ft p99 ms | >50 ms | GPU busy % | GPU busy × GHz | GPU W | Chrome CPU % |
| --- | --- | --: | --: | --: | --: | --: | --: | --: | --: |
| Low town | main | 60 (60–60) | 18.2 (17.4–18.9) | 19.0 (18.4–19.9) | 0 (0–0) | 36 (34–38) | 36 (34–38) | 1.3 (1.2–1.3) | 28 (20–39) |
| Low town | release | 60 (60–60) | 17.8 (17.2–18.3) | 18.5 (18.4–18.8) | 0 (0–0) | 35 (35–35) | 35 (35–35) | 1.3 (1.2–1.4) | 21 (19–25) |
| Low field | main | 60 (60–60) | 17.8 (17.2–18.4) | 18.8 (18.4–19.4) | 0 (0–0) | 38 (36–39) | 38 (36–39) | 1.4 (1.3–1.5) | 24 (18–30) |
| Low field | release | 60 (60–60) | 17.6 (17.4–18.1) | 18.5 (18.2–18.6) | 0 (0–0) | 40 (38–41) | 39 (38–40) | 1.5 (1.4–1.5) | 25 (18–31) |
| Low boss | main | 60 (60–60) | 18.0 (17.7–18.2) | 18.8 (18.5–19.0) | 0 (0–0) | 57 (52–63) | 55 (52–57) | 1.5 (1.4–1.6) | 43 (36–51) |
| Low boss | release | 60 (60–60) | 18.0 (17.8–18.2) | 18.6 (18.4–18.8) | 0 (0–0) | 61 (56–63) | 54 (53–56) | 1.4 (1.2–1.5) | 42 (36–47) |
| Auto pinned town | main | 60 (60–60) | 18.0 (17.2–18.8) | 18.8 (18.2–19.7) | 0 (0–0) | 90 (88–91) | 72 (70–74) | 3.1 (3.0–3.1) | 23 (17–32) |
| Auto pinned town | release | 60 (60–60) | 17.8 (17.4–18.1) | 18.4 (18.2–18.6) | 0 (0–0) | 89 (87–92) | 74 (73–76) | 3.1 (3.0–3.2) | 19 (17–20) |
| Auto pinned field | main | 60 (60–60) | 17.8 (17.1–18.5) | 18.7 (18.1–19.4) | 0 (0–0) | 93 (93–93) | 80 (79–81) | 3.8 (3.7–3.9) | 22 (18–29) |
| Auto pinned field | release | 60 (60–60) | 17.6 (17.3–17.9) | 18.5 (18.5–18.6) | 0 (0–0) | 89 (87–92) | 84 (79–90) | 3.8 (3.6–4.2) | 24 (18–28) |
| Auto pinned boss | main | 60 (60–60) | 17.9 (17.8–18.0) | 18.7 (18.6–18.8) | 0 (0–0) | 91 (90–92) | 114 (97–128) | 7.6 (5.3–9.8) | 41 (36–48) |
| Auto pinned boss | release | 60 (60–60) | 17.9 (17.7–18.1) | 18.6 (18.4–18.6) | 0 (0–0) | 91 (90–92) | 110 (107–116) | 7.0 (6.4–8.0) | 41 (36–46) |

- **Frames:** 60 fps in all 36 windows, **no frame over 50 ms and no long task** in any. The largest rise of a mean frame
  time (p95 or p99) is 0.1 %.
- **GPU:** busy share and watts overlap between the builds in every window but Auto field, where the release is lower
  (92.9 → 88.9 %) at a higher clock. Busy × clock, a fairer measure of the work, overlaps everywhere (means within 5 %).
- **Chrome CPU:** overlaps everywhere, and moves by up to 2× **between runs of one build** (`main`, Low town: 19.9, 39
  and 25.1 %). That, with Auto settling at another ratio in each run, is why the one-pair comparisons of the class
  branches kept flagging GPU watts or CPU. The cause of the CPU swing was not measured.
- No layer of the classes needed an early out. The release lacks `main`'s last three commits (#406, #409, #416), which
  change the HUD and the sign-in card; they are in the live side only.

### Ten heroes on one elite group

A fight the bench does not have (`pnpm e2e perf-crowd --headed`), `class-branches` only, **one run, desktop size**: ten
level 60 heroes (the Tamer, Warden, Emberwright, Strider and Glossator, two builds each) casting their bars on one group
of elite craglings; one page measured, 60 s a window ([data](playtest/runs/perf-bench/release-ab/crowd/crowd.json),
[picture](playtest/runs/perf-bench/release-ab/crowd/fighting.jpg)). The other nine are real clients in the same Chrome,
drawing four frames a second, so **they load the GPU and CPU of the measured page**, as no other player's machine would;
`quiet` is the same fight with them drawing one frame in two seconds. 1-minute load 5 to 13.

| Window | Graphics | fps avg (p5) | ft p95 / p99 / max ms | >50 ms | GPU % / W | Chrome CPU % (all ten) | the page's main thread % | the page's GPU ms a frame (fenced), effects pass | particles |
| --- | --- | --- | --- | --: | --- | --: | --: | --- | --: |
| one hero alone | Low | 60 (60) | 17.9 / 18.6 / 19.6 | 0 | 41 / 1.4 | 50 | 11 | 5.0, 1.2 | 65 |
| ten standing | Low | 60 (60) | 18.1 / 18.9 / 24.2 | 0 | 36 / 1.0 | 180 | 7 | 5.9, 1.2 | 24 |
| ten fighting | Low | 58.2 (55) | 21.7 / 29.2 / 56.9 | 1 | 80 / 6.0 | 478 | 18 | (queued behind the others) | 156 |
| ten fighting, quiet | Low | 60 (60) | 18.8 / 20.2 / 29.5 | 0 | 61 / 2.1 | 333 | 16 | 11.2, 2.8 | 172 |
| ten fighting | Auto pinned 0.7:1.5 | 52.7 (45) | 27.2 / 35.3 / 75.2 | 4 | 91 / 10.8 | 500 | 18 | (queued behind the others) | 315 |

- At Low the fight itself holds **60 fps** (quiet): its frames cost the page 11 ms of GPU against 5 alone, the effects pass
  2.8 against 1.2, and 16 % of a core of main thread against 11. No long task in any window.
- The slower rows are with nine more renderers on the one GPU. At pinned Auto there is no quiet window, and the pin
  keeps Auto from lowering its scale as it would in play, so 52.7 fps is not what a player would see; what they would see
  was not measured.
- **Not measured:** this fight at phone size, on a phone, or on a weaker GPU than the M4's.

## Shorter cold loading on Windows (issue 429, 2026-12-04)

**Machine and method** as the section below (production bundle under `vite preview`, headed Chrome on the Radeon 780M,
1600 × 900, shaders made new for cold visits). Base `816a36c4` (the fenced loading screen) against step 1, which makes
no raymarched program for a figure whose meshes replace it (client.md §12.3). Five pairs each, in turn, on a machine
quiet at the start; another agent's run started near the end of each set. Seconds, median (range).

| Cold first visit | Loading screen gone, and playable | Longest frame after it | Longest frame under it |
| --- | --- | --- | --- |
| base | 55.8 (50.2–60.1) | none over 0.5, 5 of 5 | 4.6 (4.2–5.8) |
| step 1 | **36.2** (30.8–42.4) | none over 0.5 in 4, one of 0.6 | 3.5 (2.9–4.8) |

| Return visit (profile closed and opened again) | Loading screen gone | Longest frame after it |
| --- | --- | --- |
| base | 42.3 (41.8–43.7) | none |
| step 1 | **26.3** (19.8–27.5) | none |

A traced cold visit of step 1 made raymarched programs for the story's objects and marks, `cragling`, `blot_thief` and
`draftsword` (their meshes are left out, `RAYMARCHED_ONLY`) and `shellsnap` (its meshes did not hold a raised guard);
every other figure of the start zone was drawn by its meshes only. With `?meshfigs=0` every figure's program was made,
as before.

### Step 2: guard looks in the meshes, and shared mesh programs

- **The guard.** Of the creatures drawn as meshes, `shellsnap`, `mantlet`, `hush_poser` and `gall` raise one.
  `shellsnap`'s figure draws it no differently, so its mesh stands for it. The other three have a second model baked with
  the guard up (`pnpm bake:creatures`): 40, 32 and 80 KB of `.glb`, 152 KB in all, with the posed error of the resting
  models (`hush_poser` 84 mm on a cast, as today). [Pictures](playtest/runs/guard-burrow/): `guard-mesh.jpg` against
  `guard-raymarched.jpg` (`?meshfigs=0`), and `rest-mesh.jpg`.
- **Burrows, and the rest.** `rubworm` and `undermarker` (burrow), `amber_matron` and `last_frame` (guard) are not drawn
  as meshes at all (`RAYMARCHED_ONLY`), so their raymarched programs are made as before, behind their zone's entry
  (`burrow.jpg`).
- **One mesh program for models of one source** (D3D11): the nine kinds of drop compiled nine identical programs, each
  again at its first draw; they, and the guard models, now use one.
- The section below says 16 s of the compiles were figures the meshes also draw, and kept them for guards and burrows.
  Of those, only `shellsnap` was in the start zone for that reason; step 1 had removed the rest.

### Return visits, against before #437

Three builds in turn, the order turned each round, five rounds, on a quiet machine with no other stack running:
before #437 (`0d730cda`), #437 (`816a36c4`) and step 2 (on `main`). A round is a new profile's cold visit, then the
same profile closed, opened again and visited, with the same shaders. "Longest frame" is the longest after the loading
screen (30 s watched after a cold visit, 20 s after a return); "playable" is the screen gone and no frame over 1 s after
it. Seconds, median (range). Compare within this table only: the sets above ran at other times.

| | Before #437 | #437 | Step 2 |
| --- | --- | --- | --- |
| Cold: loading screen gone | 24.6 (22.4–39.2) | 41.8 (40.6–43.9) | 22.3 (21.9–23.6) |
| Cold: longest frame after it | 15.5 (0–15.9) | none over 0.5 | none over 0.5 |
| Cold: playable | 39.9 (37.7–40.5) | 41.8 (40.6–43.9) | **22.3** (21.9–23.6) |
| Return: loading screen gone | 20.3 (15.4–32.5) | 30.7 (29.9–33.3) | **15.5** (14.4–16.2) |
| Return: longest frame after it | 13.1 (0–18.4) | none over 0.5 | none over 0.5 |
| Return: playable | 32.5 (28.9–35.3) | 30.7 (29.9–33.3) | **15.5** (14.4–16.2) |

- **#437 did make the loading screen of a return visit longer,** by about 10 s at the median, with the page playable no
  later: before it, three return visits in five froze for 13 to 18 s after the screen had gone.
- **Now a return visit's screen is shorter than before #437,** and the page playable in half the time.

### Still in the loading screen

- **The story's objects and marks** (about 9 s in the traced run below): two programs, `story_object` (21 shapes) and
  `story_mark` (12). Loading only what the first zone shows needs them split and the shapes mapped to zones, or the
  objects baked as meshes (the marks lie flat on the ground and stay raymarched). Not done: more than a day's slice.
- **`cragling`, `blot_thief` and `draftsword`,** in the start zone's list with their meshes left out (`RAYMARCHED_ONLY`:
  facets by seed, a swinging satchel, a swinging sword arm).

## The frozen frame after the loading screen (issue 429, 2026-12-04)

**Machine:** GEEKOM A8 MAX, Ryzen 9 8945HS, Radeon 780M, Windows 11 Pro 26200, Chrome on ANGLE D3D11, headed. The
production bundle of `class-branches` at `f0060e5d` under `vite preview` (no API: the sign-in card), 1600 × 900, a new
profile a run, every fragment shader given a branch that never runs with a random number in it, so that no cache
answers.

### What it was

Chrome traces (CDP `Tracing`, `gpu`, `gpu.angle`) with each program's first draw named from `gl.programList`.

- **The frame is Direct3D compiles on the GPU process's main thread**, which also puts the page on the screen. ANGLE
  D3D11 compiles a program's pixel shader again at its first draw into a target of more than one output: 38 such
  compiles a cold visit, 53 to 63 s in all (a figure's 0.6 to 5 s, the raymarched humanoid's once 18 s).
- **The loading screen sent its warm-ups ahead of the GPU** and counted a program warmed once the page had sent its
  draw. The warm-ups of a title frame doubled up to 8 while frames were quick, also over the frames before the first
  drawn one, when there was nothing to warm: so eight mesh programs' first draws went out at once. The GPU ran about
  fifteen behind. The screen left and it compiled them: 15 compiles, 24 and 28 s in two traces, with no buffer swap on
  its main thread for 28.5 s in the second. **The page was frozen for the player**, not only in a trace: keys typed
  into the sign-in card did not return until it ended.

### The fix, five pairs

Under the loading screen the title now sends warm-ups behind a fence (client.md §12.3): none while the GPU has not run
the last, one at a time while it takes over 60 ms over them, and the screen goes only once it has run the last. Base and
fix in turn, the order turned round with each pair, on a machine quiet at the start. From the moment the screen left, a
key was typed into the sign-in card every 500 ms for 45 s. "Playable" is the screen gone and no frame over 1 s after
it. Seconds from the page's start, median (range).

| Build | Loading screen gone | Longest frame after it | Playable | Longest frame under it | Keys that got through in 45 s |
| --- | --- | --- | --- | --- | --- |
| base | 32.8 (25.3–52.1) | **20.4** (0–24.1) | 52.1 (45.6–58.8) | 6.1 (3.2–20.1) | 41, 49, 88, 50, 45 |
| fix | 52.8 (49.7–56.2) | **none over 0.5**, 5 of 5 | 52.8 (49.7–56.2) | 4.4 (4.0–8.9) | 88 each run |

- The loading screen is about 20 s longer and the page is playable no later: the same compiles, now all under the
  screen. In one base run of the five the long frame fell just before the screen left instead (its 52.1 s).
- A traced cold visit of the fix: each warm-up compiled as it was sent, and no compile on the GPU main thread, no frame
  over 1 s and no gap in its buffer swaps after the screen.

### Return visits: they compile again too

The draw-time compiles are not cached. A traced reload in the same browser compiled no program at its link (all came
from the cache) and the same 26 to 38 again on the GPU main thread, 31 to 52 s, in both builds. In this harness (a
Playwright profile closed and opened again) the loading screen also took 20 to 46 s. Issue 168 read 2.9 s for a warm
visit; that was not reproduced here and the difference was not looked into.

| Return visit | Loading screen, base | Loading screen, fix |
| --- | --- | --- |
| profile reopened, three pairs, median (range) | 24.3 (19.7–43.6) | 42.7 (40.0–46.3) |
| reload in the same browser, traced, each run | 22.0 (26 compiles), 41.9, 52.7 | 38.2, 45.7, 87.3 |

- **The fix may make the loading screen of a return visit longer** (the reopened profiles). The reloads with all 38
  compiles do not show it, but their spread is wide; the 87.3 s run also missed the link cache (102 compiles on the
  workers), so something else was on the machine. Settled later: it did ("Shorter cold loading", above).
- After the screen, in the reopened profiles (15 s watched): longest frame 0.4, 0.7 and 2.0 s on the base, none over
  0.9 s with the fix.

### What is left, and what would shorten it

Almost all of the 50 s of a cold visit's loading screen is these compiles, one at a time. By program, in a traced run of
the fix (53 s on the GPU main thread): the raymarched figure programs 34 s, of which the story's objects and marks 9 s,
the humanoid 9 s and about 16 s figures that the mesh passes also draw; the mesh figures' programs 17 s. Not done:

- **No raymarched humanoid where its meshes come** (9 s in that run, 18 s once). The humanoid's meshes cover the kits 0 to 6; the
  title's first frame would leave the hero out until they are on, and the program would be made only if they fail.
- **Raymarched creature programs** are still needed for the states their meshes do not hold (guard up, burrowed), so
  dropping their warm-ups would move a 1 to 5 s freeze into play. Baking those states would remove about 16 s.
- **The story's objects and marks** have no meshes (9 s).

**Not measured:** another Windows GPU, a CPU with fewer cores, a visit through the real server, Edge.

## The Tamer's branch effects (issue 403, 2026-12-04)

16 shapes more on the effect page `tamer`, beside the two tether lines ([skill-effects.md §6.5](content/skill-effects.md);
22.4 kB of GLSL without comments and indents), and one layer drawn each frame. **Machine:** Mac mini Mac16,10, Apple M4,
16 GB, Darwin 24.5.0, Chromium 157, 1440 × 900 at ratio 2, `pnpm perf:bench`, 60 s a scene, on AC power, other agents'
sessions open. `class-branches` (`f0060e5d`) against this branch (`ee19e958`), **one pair**, one run after the other. The
bench's hero is a Glossator, so no Tamer shape is drawn in it.

| Graphics | Scene | fps avg | ft p95 | ft p99 | >50 ms | long tasks | GPU % | GPU W | CPU % |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 → 60 | 18.13 → 17.8 | 18.53 → 18.65 | 0 → 0 | 0 → 0 | 34.1 → 34.6 | 1.25 → 1.3 | 22.5 → 24.1 |
| low | field | 60 → 60 | 17.62 → 17.54 | 18.46 → 18.48 | 0 → 0 | 0 → 0 | 37.4 → 39.1 | 1.47 → 1.43 | 19.7 → 26.6 |
| low | boss | 60 → 60 | 18.04 → 18.13 | 18.74 → 19.03 | 0 → 0 | 0 → 0 | 59.1 → 64.3 | 1.36 → 1.18 | 40.4 → 50.5 |
| auto | town | 60 → 60 | 17.7 → 18.63 | 18.63 → 19.83 | 0 → 0 | 0 → 0 | 89 → 89.3 | 3.04 → 2.94 | **18.5 → 33.5** |
| auto | field | 60 → 60 | 17.78 → 18.91 | 18.65 → 19.74 | 0 → 0 | 0 → 0 | 87.1 → 82.3 | 3.43 → 2.69 | **19.1 → 37.8** |
| auto | boss | 60 → 60 | 18.48 → 18.48 | 19.06 → 18.98 | 0 → 0 | 0 → 0 | 88.7 → 91.9 | **5.19 → 8.48** | 40.1 → 51.5 |

`pnpm perf:compare` flags the three in bold. No frame, long frame or long task is worse by it. **The flags are not
explained.** What is known:

- The layer's own work with no Tamer in view, timed alone (`TamerFx`'s frame, draw and six bar slots, bundled for Node,
  stubbed view, 200 000 frames): **0.6 µs a frame**, 0.004 % of a core at 60 fps; with 24 companions in view 0.9 µs. It
  cannot be the 15 to 19 points of CPU.
- None of the new shapes is drawn in these scenes, so they add no fragments. They do lengthen the one program's source
  (and the `tamer` page's), which is paid at the link, before the measured windows.
- The same code has moved this much between two runs on this kind of machine (the baseline of 2026-11-30: auto field CPU
  28.6 and 19.5, low boss 45.8 and 38.3, auto boss GPU 14.4 and 11.9 W), and the CPU is up in every scene of the later
  run, which points at the machine. That is an inference: no second pair was run.

## The Emberwright's branch effects (issue 403, 2026-12-04)

24 shapes more, on two effect pages ([skill-effects.md §6.5](content/skill-effects.md)): `emberwright` (the Kiln and the
Storm-Nib, 14 shapes, 21.9 kB of GLSL without comments and indents) and `emberwright-2` (Frost-Ink, 10 shapes, 13.1 kB).
Two programs more on a desktop; a phone's one program is 34.9 kB longer, about three and a half times what the Warden's
shapes added. **Machine:** Mac mini M4, Chrome 158, 1440 × 900 at ratio 2, `pnpm perf:bench`, 60 s a scene, other agents'
sessions open (load average about 3 to 4). `class-branches` (`7628f12e`) against this branch (`916caa00`), **one pair**.

| Graphics | Scene | fps avg | ft p95 | ft p99 | >50 ms | GPU % | GPU W | CPU % |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 → 60 | 18.24 → 18.36 | 18.9 → 18.73 | 0 → 0 | 45.6 → 45.5 | 0.62 → 0.37 | 24 → 22.8 |
| low | field | 60 → 60 | 18.12 → 18.2 | 18.92 → 18.73 | 0 → 0 | 47.1 → 47.6 | 0.93 → 1.01 | 22 → 24.3 |
| low | boss | 60 → 60 | 18.37 → 18.38 | 18.99 → 18.78 | 0 → 0 | 79.9 → 78.9 | 1.73 → 1.85 | 41.1 → 43 |
| auto | town | 60 → 60 | 18.17 → 18.12 | 18.77 → 18.66 | 0 → 0 | 80.4 → 80.1 | 1.9 → 1.97 | 19.9 → 16.8 |
| auto | field | 60 → 60 | 18.42 → 18.13 | 18.73 → 18.56 | 0 → 0 | 83.9 → 84.8 | 3.39 → 3.56 | 21.2 → 20.2 |
| auto | boss | 60 → 60 | 18.32 → 18.22 | 18.82 → 18.72 | 0 → 0 | 79.3 → 85.3 | **1.87 → 6.81 ✗** | 42.8 → 41.1 |

- **`perf:compare` flags GPU watts at the Auto boss.** The two runs did not draw the same picture: the base's window had
  settled at pixel ratio 1 and scale 0.6, this branch's at 1.5 and 0.7 (neither changing in the window), about three times
  the pixels, with 27 and 29 figures. The GPU's clock follows (831 → 1496 MHz). Frame times and CPU are level. Earlier runs
  of one build range from 2.5 to 15 W in this scene (the sections below). The pair was not run again, so a GPU cost of the
  new pages cannot be ruled out.
- **Not measured:** a phone, Windows, the compile and link time of the two new pages and of the phone's longer program,
  and the frame cost of a field of marks. The bench's hero is a Glossator and draws none of the new shapes;
  `pnpm e2e emberwright-fx` shows them and times nothing.

## The effect pass in pages (2026-12-04)

The effect pass was one program with every shape; it is now five, asked for together
([skill-effects.md §6.5](content/skill-effects.md)). **Machine:** GEEKOM A8 MAX, Ryzen 9 8945HS (16 threads), Radeon
780M, Windows 11 Pro 26200, Chrome on ANGLE D3D11. Other agents' builds and test runs came and went on it: absolute times
moved by up to a factor of two between sessions, so the builds were run in turn and are compared within a session.

### The effect programs alone, cold

**Method:** the programs' assembled sources compiled and linked in headless Chrome, a new browser (new profile) a run
and a random constant in each fragment shader, so that no cache answers; ms from the first `compileShader` to the last
`COMPLETION_STATUS_KHR`. The variants in turn, seven runs, median (range).

| Build | Programs, shapes in each | All linked, ms | First draws, ms |
| --- | --- | --- | --- |
| `main` and `class-branches` before #420 | 1: 64 | 5278 (3417–6137) | 392–639 |
| `class-branches` at `e49b976b` | 1: 76 | **9133** (5934–14377) | 522–722 |
| five pages | 35, 31, 26, 21, 39 | **2118** (1861–2535) | 7–11, and 84–189 for the 39 |

A quieter session (five runs) read 4.2 s (3.9–5.3) for the 64 shapes and 7.0 s (6.7–8.2) for the 76. The `first draws`
column is a program's first draw read back (one output): ANGLE D3D11 compiles for the GPU again then.

**Where the time goes.** The calls themselves take 1–2 ms of the main thread and no 4 ms timer was late by more than
8 ms: the compile is all in the background. It grows much faster than the shapes in the switch (the quieter session,
programs of the first shapes of the list): none 20 ms, 19 shapes 0.34–0.4 s, 39 shapes 1.9–2.2 s, 56 shapes 3.5 s, all
76 7.0 s. The form
of the dispatch does not matter (four runs each): `switch` 5.7 s, a tree of `if`s 5.5 s, 76 separate `if`s 5.4 s; an
`else if` chain was no better. Nor does dropping the unused functions from a page's source: three pages with only their
own functions and three with all 76 and their own cases linked within each other's spread (medians 2.9 and 3.5 s, one
run of 8.5 s among the former). Five pages take about as much compile time in all as the one program did (each page's own
time sums to about 8 s), spread over five threads: a machine with two cores would gain little.

### A cold first visit

**Method:** the production bundle under `vite preview` (no API: the sign-in card), headed Chrome, 1600 × 900, a new
profile a run, every fragment shader given a branch that never runs with a random number in it. Five pairs, base and
branch in turn. Seconds from the page's start, median (range).

| Build | Effects asked for | Every effect program linked | Loading screen gone |
| --- | --- | --- | --- |
| `e49b976b` | 8.2 | **50.4** (31.4–71.0) | 44.5 (29.3–57.1) |
| five pages | 7.2 | **25.1** (25.1–28.6) | 30.2 (29.2–58.0) |

- **What the player saw before.** The loading screen did not wait for the effect program (it is not in the list it
  warms). The program compiled beside the page, behind the figures' compiles, and until it linked nothing of the effect
  pass was drawn: in three of five runs for 21 to 27 s after the loading screen had gone. Its first draw then took
  0.5–0.7 s more (above).
- **Now** every page was linked before the loading screen went, in five runs of five, and each was drawn once off screen
  in the frame it linked.
- **The loading screen's own time did not change** beyond its spread. A first version put the five warm-up draws in the
  loading screen's list: it takes a frame of about 0.6 s for each entry there, so it grew by about 3 s. Not kept.
- **A miss, in both builds:** one frame of 15 to 25 s with no script running comes at about the loading screen's end,
  also with nothing in the page wrapped (three pairs: 17 to 20 s base, 14 s and once 39 s on the branch) and with only
  the effect shaders made new (three pairs). In a traced run of the branch all its 48 programs had linked before it, so
  it is not a link of an effect program. Its cause was not looked for further.

### Draws and picture

- **Draws.** The effect quads of `pnpm e2e warden-fx`, logged from the base in their order (2,974 frames, median 12
  quads, at most 149), grouped as the pages are: a frame takes 1 draw at the median, 1.9 on average, 5 at the 95th
  percentile, 20 at the most. A draw more costs the page about 3 µs (800 quads in 800 runs against one run: 2.2 ms
  against 0.03 ms of JS a frame).
- **Picture.** 836 quads of all 76 shapes, shuffled, as billboards, ground decals and axis quads, drawn by one program
  and by the five pages: no pixel of 768 × 768 differs by more than 2 of 255 (largest 0.0001 of 1). Drawn in the reverse
  order 417,000 pixels differ, so the comparison sees the order. With one page held back its quads are left out and the
  rest is the same. The phones' one program is the base's source, byte for byte.
- **Not measured:** a Mac, a phone, another Windows GPU or a CPU with fewer cores; the GPU memory of five programs
  against one.

### With the Glossator's eleven shapes (#427)

87 shapes, on a sixth page `glossator` (pages of 35, 31, 26, 30, 21 and 39). Same method as above, seven runs each in
turn; another agent's headless Chrome ran during part of them.

| Form | All linked, ms: median (range) | First draws, ms |
| --- | --- | --- |
| one program, 87 shapes | **22588** (14831–28615) | 814–923 |
| six pages | **2753** (2316–4574) | 7–17, and one page a run 123–342 |

The one program of 87 shapes took about 23 s in this session; the one of 76 took about 9 s in the earlier one. The picture check, repeated with 957 shuffled
quads of the 87 shapes: no pixel differs between the one program and the pages. The cold first visit was not repeated.

### Frame cost: two pairs of `perf:compare`

`pnpm perf:bench` (production bundle, headed Chrome, 1440 × 900 at ratio 1, 60 s a scene). Pair 1 ran the base first:
`a57361b3` against the pages before #427 (`d08b08a4`). Pair 2 ran the pages first, on a machine quiet at the start:
`9b43147e` against `7628f12e` (#428, with #427's shapes); another end-to-end stack had started by the end of its base
run. Base → pages:

| Graphics, scene | Pair | fps avg | ft p95 ms | >50 ms | GPU % | Chrome CPU % | scale |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Low, town | 1 | 60 → 59.9 | 17.91 → 18.07 | 0 → 3 | 33.9 → 30.2 | 60.8 → 52.9 | 0.55 |
| Low, town | 2 | 60 → 60 | **17.85 → 22.06 ✗** | 0 → 0 | 31.1 → 32.0 | 55.8 → 51.5 | 0.55 |
| Low, field | 1 | 60 → 60 | 18.02 → 17.32 | 0 → 0 | 34.1 → 32.0 | 59.0 → 58.0 | 0.55 |
| Low, field | 2 | 60 → 60 | 17.51 → 17.91 | 0 → 0 | 31.4 → 32.2 | 49.3 → 55.9 | 0.55 |
| Low, boss | 1 | 58.6 → 60 | 17.96 → 19.59 | 5 → 0 | 59.5 → 66.0 | 81.0 → 99.5 | 0.55 |
| Low, boss | 2 | **59.9 → 57.7 ✗** | 17.60 → 17.72 | **0 → 9 ✗** | 64.9 → 58.5 | 63.2 → 77.5 | 0.55 |
| Auto, town | 1 | 60 → 60 | 17.61 → 17.39 | 0 → 0 | 53.0 → 53.6 | 49.1 → 55.4 | 0.7 → 0.8 |
| Auto, town | 2 | 60 → 60 | 17.05 → 17.57 | 1 → 0 | 54.2 → 55.4 | 44.5 → 46.5 | 0.75 |
| Auto, field | 1 | 60 → 59.7 | 17.58 → 17.48 | 0 → 3 | **50.7 → 69.0 ✗** | 53.5 → 54.4 | 0.7 → 0.8 |
| Auto, field | 2 | 60 → 60 | 17.09 → 17.16 | 0 → 0 | 59.7 → 51.6 | 48.8 → 47.7 | 0.75 |
| Auto, boss | 1 | 60 → 60 | 17.39 → 17.13 | 0 → 0 | 67.7 → 65.0 | 78.3 → 79.3 | 0.7 → 0.8 |
| Auto, boss | 2 | 60 → 60 | 17.29 → 17.49 | 0 → 0 | **53.4 → 70.2 ✗** | 84.3 → 64.9 | 0.95 → 0.75 |

- **No flag came back in the other pair.** The Auto field, flagged in pair 1 where the pages' run had settled at a
  larger scale (more pixels), reads lower for the pages in pair 2 at the same scale.
- **Pair 2, Low boss:** fps p5 (59 → 52.4) and six frames over 100 ms are flagged with it. One frame took 1.1 s. The base's run of the same scene in pair 1 had one of
  0.8 s and five over 50 ms. Neither was traced.
- **Pair 2, Auto boss:** the base had settled at scale 0.95 and read less GPU load than the pages at 0.75, which the
  pixel counts do not explain. The two base runs read 67.7 and 53.4 %.
- **Pair 2, Low town:** frame time p95 4 ms longer at the same frame rate, with no frame over 50 ms; pair 1 shows
  nothing like it. Two pairs cannot tell a small cost of the pages from this spread.

## The Glossator's branch effects (issue 403, 2026-12-04)

Eleven shapes more in the one effect program (15.2 kB of GLSL before `#define`s), no program, buffer or draw call more.
**Machine:** Mac mini M4, Chrome 157, 1440 × 900 at ratio 2, `pnpm perf:bench`, 60 s a scene, other agents' sessions open
(load average about 3). `class-branches` (`a57361b3`) against this branch (`d69bea71`), **one pair**.

| Graphics | Scene | fps avg | ft p95 | ft p99 | >50 ms | GPU % | GPU W | CPU % |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 → 60 | 18.21 → 17.97 | 18.95 → 18.65 | 0 → 0 | 34.9 → 34.3 | 1.24 → 1.27 | 26 → 23 |
| low | field | 60 → 60 | 17.54 → 17.88 | 18.24 → 18.46 | 0 → 0 | 36.8 → 38.7 | 1.42 → 1.42 | 20.3 → 23.7 |
| low | boss | 60 → 60 | 17.82 → 17.95 | 18.51 → 18.63 | 0 → 0 | 53.1 → 54.4 | 1.53 → 1.52 | 38.9 → 41.3 |
| auto | town | 60 → 60 | 17.67 → 17.6 | 18.39 → 18.37 | 0 → 0 | 89.1 → 90.6 | 3.04 → 3.09 | 18.9 → 20.1 |
| auto | field | 60 → 60 | 17.67 → 17.81 | 18.42 → 18.53 | 0 → 0 | 88.9 → 91.7 | 3.15 → 3.42 | 19.8 → 24.7 |
| auto | boss | 60 → 60 | 17.85 → 17.99 | 18.57 → 18.64 | 0 → 0 | **83.8 → 91.9 ✗** | **2.53 → 4.72 ✗** | 39.1 → 39.1 |

- **`perf:compare` flags GPU load and watts at the Auto boss.** The two runs did not draw the same picture: the base's
  window had settled at pixel ratio 1.25, this branch's at 1.5 (both at scale 0.7, neither changing in the window), so
  about 44 % more pixels; 21 and 25 figures. Frame times and CPU are level. Earlier runs of one build range over 71 to
  93 % and 2.5 to 15 W in this scene (the sections below). The pair was not run again, so a small GPU cost of the larger
  program cannot be ruled out.
- **Not measured:** a phone, Windows, the compile and link time of the larger program, and the frame cost of many marks at
  once. The bench's Glossator has no branch and draws few of the new shapes; `pnpm e2e glossator-fx` shows them and
  times nothing.

## The Warden's branch effects (issue 403, 2026-12-04)

Seven shapes more in the one effect program (10.3 kB of GLSL before `#define`s), no program, buffer or draw call more. Covers the netcode of
PR 407 as well. **Machine:** Mac mini M4, Chrome, 1440 × 900 at ratio 2, `pnpm perf:bench`, 60 s a scene, other agents' sessions open.

- **This branch against `class-branches`** (`da37343d` and `31711e51`), three runs each, load average 3 to 5 (the first base run began at 19). Every window is 60 fps;
  the one frame over 50 ms is in a base run. `pnpm perf:compare` flags nothing in pairs 1 and 3. In pair 2 it flags GPU at the boss (Low 55 → 71 %, Auto 71 → 93 %)
  and GPU power in the field and at the boss. That is the base's own spread: its three runs have 77, 55 and 54 % at the Low boss and 84, 71 and 93 % at
  the Auto one, this branch's 73, 71 and 55 %, and 76, 93 and 93 %.
- **Against `main` before the branch mechanics** (`59a859c8`), two pairs. The first flags nothing. The second flags nine numbers, the worst at the Auto boss:
  60 → 53 fps and GPU 92 → 100 %. That run began at a load average of 11, and none of the other four runs of that scene on this branch is under 60 fps.
- **Not measured:** a phone, Windows, the compile of the larger program, and the frame cost of sixty lines in view. The bench plays none of the new
  effects for long; `pnpm e2e warden-fx` shows them but times nothing.

## Casting while running: what both sides see (2026-12-04)

An archer runs in a circle and shoots to its left, with the basic attack held or tapped every 1.13 s; a second client watches. A real
`ZoneRoom`, two `ZoneClient`s, 60 s a row, simulated time (Apple M4; the result does not depend on the machine). "2 % lost" holds one
segment in 50 and all after it for 200 ms, each way. "Backwards" is in units over the minute.
`cargo test --release -p rb_game_room --test run_cast -- --nocapture`.

| round trip + jitter | play | shots | server's pace | corrections / min | largest error | backwards | drawn step, of a run step | faces its aim | seen: backwards | seen: largest error |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 150 ms + 0-30 | no shot | 0 | 1.00 | 0 | 0.01 | 0.00 | 1.00 to 1.00 | 0 % | 0.00 | 0.01 |
| 150 ms + 0-30 | held, as every skill today (20 %) | 150 | 0.20 | 1 | 1.08 | 0.54 | 0.09 to 1.13 | 23 % | 0.00 | 0.01 |
| 150 ms + 0-30 | held, `cast_run` 0.85 | 150 | 0.85 | 0 | 0.21 | 0.00 | 0.77 to 1.00 | 100 % | 0.00 | 0.01 |
| 150 ms + 0-30 | held, `cast_run` 1 | 150 | 1.00 | 0 | 0.01 | 0.00 | 1.00 to 1.00 | 100 % | 0.00 | 0.01 |
| 150 ms + 0-30 | tapped, as every skill today (20 %) | 54 | 0.65 | 106 | 1.08 | 20.08 | 0.08 to 2.29 | 64 % | 0.00 | 0.01 |
| 150 ms + 0-30 | tapped, `cast_run` 0.85 | 54 | 0.93 | 0 | 0.21 | 0.00 | 0.77 to 1.00 | 62 % | 0.00 | 0.01 |
| 150 ms + 0-30 | tapped, `cast_run` 1 | 54 | 1.00 | 0 | 0.01 | 0.00 | 1.00 to 1.00 | 63 % | 0.00 | 0.01 |
| 150 ms + 0-30, 2 % lost | no shot | 0 | 1.00 | 4 | 0.17 | 0.00 | 0.90 to 1.00 | 0 % | 0.00 | 0.17 |
| 150 ms + 0-30, 2 % lost | held, as every skill today (20 %) | 150 | 0.20 | 2 | 0.87 | 0.43 | 0.06 to 0.99 | 23 % | 0.00 | 0.04 |
| 150 ms + 0-30, 2 % lost | held, `cast_run` 0.85 | 150 | 0.85 | 1 | 0.42 | 0.00 | 0.72 to 1.00 | 89 % | 0.00 | 0.14 |
| 150 ms + 0-30, 2 % lost | held, `cast_run` 1 | 150 | 1.00 | 4 | 0.17 | 0.00 | 0.90 to 1.00 | 92 % | 0.00 | 0.17 |
| 150 ms + 0-30, 2 % lost | tapped, as every skill today (20 %) | 53 | 0.65 | 107 | 2.33 | 34.05 | 0.06 to 2.80 | 53 % | 0.13 | 0.57 |
| 150 ms + 0-30, 2 % lost | tapped, `cast_run` 0.85 | 53 | 0.93 | 1 | 0.40 | 0.00 | 0.72 to 1.01 | 52 % | 0.00 | 0.17 |
| 150 ms + 0-30, 2 % lost | tapped, `cast_run` 1 | 53 | 1.00 | 4 | 0.17 | 0.00 | 0.90 to 1.00 | 52 % | 0.00 | 0.17 |

- With `cast_run` the hero never goes backwards, and has no more corrections than one that does not shoot on the same link (the lost
  inputs cause those), within one.
- The rows at 20 % are the game as it is: every skill cast while running has these corrections today. Not changed here.
- "Faces its aim" is below 100 % when tapped because the facing is learned, and let go, a round trip late.

## Placed marks: the tick (2026-12-04)

Mac mini with an Apple M4, native release, load average about 4. 100 avatars and 500 monsters in a square of 40 m, every monster walking
4 m/s. The mean is of 10 000 ticks of 50 ms: `marks_load` in `rb_sim_world` (`MARKS=0|1|2 TICKS=n`, ignored by default) at 12 000 ticks less
the same at 2 000, the best of three, timed from outside because the sim has no clock. The p99 is of 2 000 ticks of the same load with a
clock around `tick()`, not committed.

| | Mean of a tick, µs | p99, µs |
| --- | --- | --- |
| No marks | 143 | 172 |
| 400 marks of 7 m, crossings that deal nothing | 226 | 258 |
| 400 marks, about 3 700 bursts a second | 238 | 278 |

The marks cost 83 µs a tick, 95 µs with their bursts: 0.2 % of the 50 ms. Before the foes were spread over the ticks one tick in four
took all of it. Packed this close is the worst case; marks with nobody near cost their cells only. The tally and the brace are not in it: both walk
at most 128 small arrays.

## Flat varyings on Metal (2026-12-03)

For [decisions.md](decisions.md) "Flat varyings take the first vertex". **No iPhone was measured.** Mac mini M4, Playwright's WebKit 17.4 (the
nearest to iOS 17.7 that runs here), 390x844 at 3, Graphics Low, one scene of the first zone.

What ANGLE has to rewrite in a frame when the last vertex counts, counted at the GL calls (a draw that is not points, by a program with a `flat`
varying). With the first vertex it is nothing.

| A frame                                | figures as meshes | raymarched |
| -------------------------------------- | ----------------- | ---------- |
| draws rewritten                        | about 28          | about 26   |
| of them from inside their index buffer | about 3           | 0          |
| index bytes asked                      | about 320 KB      | 50 KB      |
| largest request                        | 401 KB            | 5 KB       |

Each draw takes a scratch buffer as large as the largest request so far, 64 KB at least (`ProvokingVertexHelper.mm`, `mtl_buffer_pool.mm`
in WebKitGTK 2.42 and 2.44). By calculation that is about 11 MB a frame with meshes and 1.7 MB raymarched, for each frame in flight.

Frame times, the range of three 6 s rounds a run; every run held 60 fps. CPU is the frame's mean, passes the sum of `gfx fence`, in ms. A debug game
server left from an earlier run took about half a core during all of them, the same for every row.

| Run                            | first vertex: CPU, passes | last vertex: CPU, passes |
| ------------------------------ | ------------------------- | ------------------------ |
| WebKit 17.4, meshes, 2 runs    | 3.4-3.9, 2.0-2.4          | 3.7-4.5, 2.1-3.0         |
| WebKit 17.4, raymarched, 2     | 3.4-3.7, 2.1-2.5          | 3.6-3.9, 2.4-2.7         |
| current WebKit, meshes, 1 run  | 3.7-4.0, 2.5-2.6          | 3.2-3.4, 2.0-2.2         |
| Chrome, meshes, 1 run          | 4.1-4.3, 2.4              | 4.0-4.7, 2.4-2.8         |

**No clear gain on a Mac**: a little less on 17.4, more in the one run of the current WebKit. Raymarched figures and meshes cost the same there, so
the phone's lag does not show on it.

The picture, Chrome on the same Mac (`creature-bench` meshonly and look, `world-bench` at Low and High): the ten monsters and the world with its
props, 34 pictures, are the same to the pixel. The 24 of the look phase differ by at most 450 pixels of 1.44 million, most of
them rounding on a raymarched boss cut by the picture's edge; two runs of the same code differ by up to about 80.

## Phone memory (2026-12-03)

What the game weighs in WebKit on a phone's screen, for [decisions.md](decisions.md) "Phones make only the figures they show".
`E2E_BROWSER=webkit pnpm e2e phone-memory` (dev bundle, 390x844 at 3, touch, Graphics Low): the load, 45 s of title, sign-up, the hero card, 60 s
in Hearthmere. Mac mini M4, one run each, MB of `footprint`. **WebKit 17.4** is Playwright 1.45.3's, the nearest to iOS 17.7 that runs
here. A Mac is not a phone: compare the columns, do not read them as an iPhone's numbers.

| GPU process, WebKit 17.4 | `f0d89556` before the mesh world | `c35f0e0f` figure meshes on | `522e2a9b` ten monsters | this change |
| ------------------------ | -------------------------------- | --------------------------- | ----------------------- | ----------- |
| programs                 | 55                               | 76                          | 85                      | **35**      |
| GL textures + depth      | 82                               | 105                         | 105                     | **63**      |
| title, 45 s              | 521                              | 630                         | 649                     | **338**     |
| hero card                | 581                              | 700                         | 722                     | **414**     |
| first zone, 60 s         | 507                              | 630                         | 650                     | **339**     |
| **peak**                 | 648                              | 760                         | 784                     | **471**     |
| page process, peak       | 153                              | 204                         | 189                     | 192         |

| GPU process, current WebKit | `f0d89556` | `c35f0e0f` | `522e2a9b` | this change |
| --------------------------- | ---------- | ---------- | ---------- | ----------- |
| first zone, 60 s            | 318        | 358        | 361        | **273**     |
| **peak**                    | 410        | 442        | 443        | **357**     |

- The seven commits from the mesh world to the figures as meshes added the most (peak +112 MB on 17.4), the ten monsters +24 MB.
- The same page weighs almost twice as much on 17.4 as on the current WebKit, with the same textures. The gap shrinks with the programs (289 MB
  with 85 of them, 66 MB with 35, first zone), so a program costs several MB more on the older one.
- `?meshfigs=0` with this change: 27 programs, 321 MB in the zone, peak 445 MB (17.4).
- Nothing grows over the minute in the zone. No context was lost in any run, old builds too: **the failure itself was not reproduced**.
- Not measured: a real iPhone, a long session over many zones, a crowd in the smaller atlas.

## The raymarched world removed (2026-12-03)

The mesh world with the raymarched one and the switch still there (`f5843624`, "base") against the branch without them
([decisions](decisions.md#the-raymarched-world-is-gone-issue-338-2026-12-03)). **Machine:** Mac mini (Apple M4, macOS 15.5), mains power, Chrome
157.0.8103.81 (ANGLE Metal), Playwright's WebKit 27.2. **Not measured:** a phone, Safari itself, Windows (ANGLE D3D11), Firefox.

- **Download of `/play/`:** the JS before the title 283.1 → 260.9 kB gzip (two chunks of passes, 21.4 kB, went into the boot's, which is still 1.1 kB
  smaller than it was). All JS of the build 626.7 → 610.5 kB gzip. No prop's distance field is in it. `props.bin` is as it was (393 kB).
- **Pictures:** 14 places, day and night, High and Low (`world-bench --shots=1`, 56 pictures): 55 are the same to the last bit, and one
  pixel or so differs in the other. A second run of the branch against the first: nine pixels or so of one picture. The title at 1280x720 High and Low and at
  390x797, and every figure (46 archetypes in one frame, High and Low): the same to the last bit. Held frames leave no seam (`--seams=1`).
- **The bake:** `pnpm bake:props` writes the same `props.bin`, byte for byte, as the base on this machine. (The shipped one was baked on another.)

**Cold start** (`world-bench --cold=1`, 8 runs each in turn, a new profile a run, every shader salted; ms from the view's making, median and range). No
change that the spread would show:

| Graphics | Programs linked: base | branch | First frame on the screen: base | branch |
| --- | --: | --: | --: | --: |
| High | 160 (132-498) | 158 (148-292) | 439 (158-1163) | 451 (442-890) |
| Low | 161 (153-417) | 160 (154-303) | 435 (432-991) | 438 (430-792) |

**A frame** (`world-bench --time`, 1440 x 900, GPU busy, 24 rounds of 120 frames each, the trees in turn; ms a whole frame, and the CPU's inside `render()`):

| Graphics | Place | Frame: base | branch | CPU: base | branch |
| --- | --- | --: | --: | --: | --: |
| High | town, standing | 2.18 | 2.19 | 0.125 | 0.120 |
| High | forest, running | 6.24 | 6.22 | 0.120 | 0.120 |
| High | dungeon, standing | 2.30 | 2.31 | 0.080 | 0.080 |
| Low | town, standing | 1.64 | 1.66 | 0.115 | 0.115 |
| Low | forest, running | 2.81 | 2.82 | 0.110 | 0.110 |
| Low | dungeon, standing | 1.68 | 1.70 | 0.080 | 0.075 |

**`pnpm perf:bench`**, 60 s a scene, five pairs. Every window of all ten runs is 60 fps with no frame over 50 ms. **Three of the five pairs flag something**:

| Pair | First | Flagged | Chrome's CPU, branch less base, points of a core (six windows) |
| --- | --- | --- | --- |
| 1 | base | nothing | -2.4 to +0.6 |
| 2 | base | auto/field GPU 3.72 → 5.09 W and CPU 15.6 → 25.6 % | +5.2 to +10.0 |
| 3 | branch | auto/boss GPU 4.08 → 7.33 W | +1.0 to +5.1 |
| 4 | branch | nothing | +2.6 to +8.6 |
| 5 | branch | auto/boss GPU 5.09 → 8.86 W | -1.9 to -0.5 |

- The boss' watts go from 4.1 to 7.0 over the base's five runs and from 3.3 to 8.9 over the branch's, at about the same scale (0.65 to 0.75) and GPU share.
- The CPU is higher in three runs of the branch and not in the other two, of the same code, and in none of the base's. The time inside
  `render()` is equal (above), so it is not the renderer's work on the page's thread; an earlier PR saw one commit give 27.3 and 15.0 %. **The cause was not found**,
  and these runs do not prove that there is none in the branch.

**In the game** (production build, `E2E_WEB=build`): `pnpm e2e mesh-world` in Chrome 1280x720 and WebKit 390x797 at 3: 12 zone changes, the GL objects and their bytes
level from lap 1 to 4 (104.1 and 148.3 MB), 60 fps, no step of Auto in play after its settle. `pnpm e2e zone-change --headed`: the next zone on the screen after 48 to
94 ms, no frame over 50 ms in six changes nor over 34 ms in 30 s in each zone. `pnpm e2e loader` passes. `pnpm e2e draw-failures` passes in both browsers, 17 cases; the
messages are in [Chrome](playtest/runs/draw-failures/chrome.jpg) and [WebKit](playtest/runs/draw-failures/webkit.jpg).

## A long run on a phone (2026-12-03)

The owner, on a phone, after the fix below was live: a long run still hitches, a little less than before. Causes and fix:
[decisions.md](decisions.md) "Long runs on a phone". Every cell is **before → after**: the client of `3797f6f5` → the
branch. The server, the flow and the test link are the same in both.

**In the browser.** `E2E_RELEASE=1 pnpm e2e straight-run --headed` with `RUN_SCENES=far-` (`RUN_STRICT=0` for the numbers):
Mac mini M4, 60 Hz, the real GPU, the production bundle, a 390x844 screen at DPR 3, Graphics Low (Auto in `far-gate`), a
level 30 hero on a mount, a finger on the touch stick that never lets go, **180 s a scene**, there and back in Kitefield.

- **link**: a TCP proxy on the game's socket (`scripts/e2e/lib/link.mjs`), both ways apart: 60 to 120 ms round trip, up to
  20 ms of jitter, 1.5 % of the packets lost; a loss stops its way for 200 to 600 ms and then everything comes in one burst.
  `far-bad-link`: 1 % and 400 to 1500 ms.
- **worker**: the client's worker does everything 4 or 6 times slower, beside the page's CPU throttle. `late`: one of its
  timers in 20 is also 20 to 150 ms late.
- **busy**: after every drawn frame the page is busy for 6 to 24 ms more (4 to 30 at a cap of 60), so that it misses
  refreshes as a weak GPU's does. **30**: the Frame rate setting.
- **webkit**: Playwright's WebKit. **ios**: Safari 26.3 in the iOS Simulator (`scripts/e2e/lib/simulator.mjs`), with the
  touches made in the page and the scene's targets in half floats (the Simulator's GPU takes 32 bytes of colour a pixel,
  the game uses 48).

A **stand** is the time in which the drawn hero came no farther while the direction was held. A long frame is a stand too.
The **leap** is how far one drawn step went past what its time gives. Units differ with the mount's rolled speed and the water.

| scene | units run | longest frame ms | frames over 50 ms | longest stand ms | stands over 60 ms | biggest leap (units) | steps back | corrections |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `far-link` | 1371 → 1131 | 19 → 100 | 0 → 3 | 0 → 100 | 0 → 3 | 0.03 → 0.02 | 0 → 0 | 9 → 4 |
| `far-link`, again | 1132 → 1259 | 100 → 100 | 2 → 2 | 100 → 100 | 2 → 1 | 1.12 → 0.03 | 0 → 0 | 3 → 5 |
| `far-bad-link` | 1442 → 1451 | 19 → 117 | 0 → 1 | 67 → 117 | 1 → 1 | 0.07 → 0.06 | 0 → 0 | 22 → 35 |
| `far-bad-link`, again | 1129 → 1379 | 19 → 199 | 0 → 2 | 200 → 199 | 1 → 2 | 0.04 → 0.03 | 2 → 0 | 33 → 21 |
| `far-late-worker-4x` | 1418 → 1423 | 19 → 19 | 0 → 0 | 185 → 84 | 195 → 27 | 1.65 → 0.29 | 29 → 0 | 0 → 0 |
| `far-slow-worker-6x` | 1241 → 1298 | 51 → 19 | 1 → 0 | 0 → 0 | 0 → 0 | 0.02 → 0.01 | 0 → 0 | 0 → 0 |
| `far-30-busy` | 1205 → 1250 | 132 → 35 | 3 → 0 | 132 → 0 | 2 → 0 | 0.04 → 0.06 | 0 → 0 | 0 → 0 |
| `far-60-busy` | 1128 → 1485 | 35 → 50 | 0 → 0 | 0 → 0 | 0 → 0 | 0.01 → 0.11 | 0 → 0 | 0 → 0 |
| `far-30-busy-link-4x` | 1212 → 1218 | 50 → 52 | 1 → 1 | 200 → 133 | 225 → 42 | 1.3 → 0.29 | 12 → 1 | 9 → 8 |
| `far-gate` | 94 → 1251 | 19 → 19 | 0 → 0 | 0 → 0 | 0 → 0 | 0.02 → 0.02 | 1 → 0 | 0 → 3 |
| `far-webkit` | 1130 → 1129 | 38 → 37 | 0 → 0 | 66 → 65 | 1 → 1 | 0.03 → 0.03 | 0 → 0 | 0 → 0 |
| `far-webkit-30-busy-link` | 1301 → 1132 | 105 → 51 | 7 → 4 | 105 → 0 | 2 → 0 | 0.11 → 0.04 | 0 → 0 | 8 → 1 |
| `far-ios` | 1247 → 1130 | 139 → 358 | 15 → 12 | 139 → 358 | 10 → 8 | 0.02 → 0.02 | 0 → 0 | 15 → 10 |
| `far-ios-30-busy` | 1549 → 1212 | 92 → 379 | 27 → 10 | 92 → 379 | 17 → 6 | 0.13 → 0.07 | 0 → 0 | 5 → 1 |

- **The worker's late timer is the worst** (`far-late-worker-4x`, `far-30-busy-link-4x`): about 200 stands in 3 minutes, one
  a second, with every frame on time. That is what a run that hitches looks like. Left: 27 and 42 stands, nearly all of 65
  to 69 ms, where the timer was later than the picture can go on by itself.
- **`far-gate` before**: the hero came through one gate and stood for the rest of the run, for the finger that had not moved
  gave no direction in the new zone. After: seven gates, the hero runs on 17 to 232 ms after it arrives.
- **The link by itself hardly shows.** With 50 to 64 silences over 250 ms in a run, the prediction carries the hero. A
  correction (more than half a tick's walk) is blended, and the biggest leap stays at 0.06 units. No resync in any branch run.
- **A burst of inputs fits the server's limits** (read from the code, not counted in the runs): the client sends 20 packets a
  second, the socket takes 30 at once and 120 a second, and the room takes inputs up to 60 ticks early. The late ones of a
  burst are not replayed, and the room goes on with the newest direction: on a straight run that is the same one.
- **A zone's first seconds**: the input clock is set forward by some ticks once the room has told how early the inputs come.
  The picture leapt there (1.12 units in `far-link`, again, before); it is caught up over several frames now.
- **iOS at 30**: p95 41 → 34 ms, p99 50 → 44 ms. The iPhone reports say p95 45 and p99 51.

**Misses, and what is the machine**

- **Frames of 100 to 200 ms in `far-link` and `far-bad-link`**, up to 3 in a run, with at most 22 ms of the page's own work
  in them. Other browsers and a simulator ran on this Mac then: an earlier run of the branch had none (33 and 19 ms). The
  client before had them too in `far-link` when it was run again beside them, but not in `far-bad-link` (19 ms). The machine
  is the likely cause, not a proven one.
- **The Simulator's long frames** (12 to 15 over 50 ms in 3 minutes, up to 379 ms) are on both builds with nothing on the main
  thread, at no fixed time or place. They are not a phone's. Only the comparison at 30 fps says something.
- `far-60-busy`: the longest frame is 50 ms, was 35. A frame that takes 34 ms or more misses two refreshes.
- `far-30-busy-link-4x`: one frame of 52 ms, as before.
- **Not tested**: a real phone, its GPU and its heat, and a browser's own gestures on a real finger. Four cores instead of ten
  cannot be forced here; the late timers stand for them.

**Work by distance, at a sixth of this Mac's speed.** The page's own time in a drawn frame (everything that runs there:
ground, props, minimap, sprite cache, HUD), p50 / p99 / max ms: `far-slow-worker-6x` 0.1 / 8.9 / 13.1 → 0.1 / 5.3 / 15.3,
`far-late-worker-4x` 0.2 / 6 / 18.6 → 0.1 / 3.3 / 9.3, `far-30-busy-link-4x` 0.3 / 7.3 / 14.5 → 0.3 / 3.9 / 7.8. The GPU's
time is not in it.

- **Ground chunks** are the one burst found. In Node, one chunk takes 1.12 ms at p50, 1.65 at p99, 2.55 at most. Two came in
  one frame 68 to 95 times in 60 s of running, about 13 ms at 6x. Now never two, and the next row is made ahead: the p99
  of the textures' update went from 2.3 to 2.6 ms to about 1.25 ms, and the longest wait for a row is as it was (3 frames, 7
  on a diagonal).
- **The rest of a phone's frame is likely its GPU.** At 6x the median frame has 0.1 ms of page work, and the phones in the
  reports are at the floor of the Auto scale. This Mac cannot show more than that.

### Frame pacing on phones

**The 30 cap, simulated** (`FramePacer` with callbacks at the first refresh after the page is free, rAF times rounded to
1 ms, ±1 ms of jitter, 3 minutes), frames of 50 ms or more a minute, before → after:

| a frame's cost | 60 Hz display | 120 Hz display |
| --- | --- | --- |
| 12 ± 6 ms | 29.7 → 0 | 66.7 → 0 |
| 14 ± 8 ms | 17.0 → 0 | 104.0 → 0 |

The iPhones at a cap of 30 report 30 a minute. With a cost of 24 ± 10 ms about 40 a minute are left at 60 Hz: such a frame
does not fit into 33 ms.

**WebKit's callbacks** carry their own time, not the refresh's: 25 ms, then 8, and after a while the browser calls at 30 Hz
instead of 60. The recorded times of one WebKit run (3 minutes), played to the pacers: 4 frames over 50 ms with the old one, 1
with the new one, and 772 with the first version of the new one, which took two close callbacks for a 500 Hz display.

**Late wakeups, simulated** (the real `TickLoop`, `SimClock` and `selectPair`, a hero at 9 units/s, drawn at 60 fps,
3 minutes), before → after:

| the worker's timer is late | uneven frames a minute | steps back a minute | longest stand ms | biggest leap (units) |
| --- | --- | --- | --- | --- |
| 10 % by 10 to 40 ms | 148 → 0 | 0 → 0 | 17 → 0 | 0.26 → 0 |
| 5 % by 50 to 100 ms | 312 → 0 | 36 → 0 | 117 → 0 | 0.75 → 0.03 |
| 5 % by 20 to 150 ms | 319 → 38 | 28 → 0 | 150 → 50 | 1.20 → 0.04 |
| 2 % by 150 to 250 ms | 309 → 159 | 18 → 0 | 250 → 150 | 2.10 → 0.76 |
| 1 % by 300 to 400 ms | 256 → 262 | 10 → 0 | 367 → 300 | 3.45 → 0.72 |

A stall of 300 ms still stands: no frame exists to draw. What follows it is spread over more frames, so it counts more uneven
ones.

### Perf bench against main

`pnpm perf:bench`, `10de656a` → this branch on top of it, one run each, one after the other (Mac mini M4, Chrome 158, 1440 × 900
at ratio 2, 60 s a scene):

| Graphics | Scene | fps avg | fps p5 | ft p95 | ft p99 | >50 ms | >100 ms | long tasks | GPU % | GPU W | CPU % |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| low | town | 60 → 60 (+0) | 60 → 60 (+0) | 18.44 → 18.07 (-0.37) | 18.65 → 18.64 (-0.01) | 0 → 0 (+0) | 0 → 0 (+0) | 0 → 0 (+0) | 68.3 → 69.5 (+1.2) | 1.81 → 1.72 (-0.09) | 17.7 → 20.9 (+3.2) |
| low | field | 60 → 60 (+0) | 60 → 60 (+0) | 18.5 → 18.04 (-0.46) | 18.64 → 18.58 (-0.06) | 0 → 0 (+0) | 0 → 0 (+0) | 0 → 0 (+0) | 76.3 → 76.9 (+0.6) | 1.85 → 1.85 (+0) | 16.3 → 16.8 (+0.5) |
| low | boss | 60 → 60 (+0) | 60 → 60 (+0) | 18.52 → 18.31 (-0.21) | 18.74 → 18.64 (-0.1) | 0 → 0 (+0) | 0 → 0 (+0) | 0 → 0 (+0) | 83.5 → 84 (+0.5) | 2.72 → 2.87 (+0.15) | 36.3 → 33.2 (-3.1) |
| auto | town | 60 → 60 (+0) | 60 → 60 (+0) | 18.31 → 17.49 (-0.82) | 18.66 → 18.51 (-0.15) | 0 → 0 (+0) | 0 → 0 (+0) | 0 → 0 (+0) | 84.5 → 86 (+1.5) | 3.03 → 2.95 (-0.08) | 15.5 → 16.3 (+0.8) |
| auto | field | 60 → 60 (+0) | 60 → 60 (+0) | 17.86 → 18.56 (+0.7) | 18.62 → 18.75 (+0.13) | 0 → 0 (+0) | 0 → 0 (+0) | 0 → 0 (+0) | 85.1 → 83.8 (-1.3) | 4.54 → 5.02 (+0.48) | 16.8 → 16.2 (-0.6) |
| auto | boss | 60 → 60 (+0) | 60 → 60 (+0) | 18.43 → 18.01 (-0.42) | 18.73 → 18.53 (-0.2) | 0 → 0 (+0) | 0 → 0 (+0) | 0 → 0 (+0) | 83.8 → 91.7 (+7.9) | **4.49 → 12.14 (+7.65) ✗** | 36.8 → 34.2 (-2.6) |

**`perf:compare` flags one cell**, the GPU's watts in `auto` / `boss`. That scene alone, four more runs of each build in
alternating order, base → branch:

| pair | GPU W | Chrome CPU % | frame p95 ms | frames over 50 ms |
| --- | --- | --- | --- | --- |
| 1 | 7.31 → 8.18 | 34.8 → 41.2 | 18.51 → 17.99 | 0 → 0 |
| 2 | 15.39 → 14.64 | 37.8 → 45.6 | 18.29 → 18.06 | 0 → 0 |
| 3 | 7.64 → 8.24 | 34.5 → 36.0 | 18.11 → 18.05 | 0 → 0 |
| 4 | 8.18 → 9.36 | 41.2 → 47.3 | 18.2 → 18.37 | 1 → 0 |

- **Watts:** the base alone goes from 4.5 to 15.4 W in this scene, so 12.1 W says nothing. The 4.49 W of the flagged pair is a run
  in which Auto had settled lower (scale 0.65 at ratio 1.25; the others 0.7 at 1.5). The branch is 0.6 to 1.2 W higher in three
  of the four pairs, which is inside the limit of 1.57 W; a difference that small cannot be ruled out here.
- **CPU:** higher in all four pairs, by 1.5 to 7.8 points, and lower in this scene in the flagged run (36.8 → 34.2). A main-thread
  profile of it, two runs of each build: all scripts 22.1 and 23.4 → 24.4 and 24.8 ms a second, the new code about 0.3 ms of
  it, Chrome's CPU 34.5 and 38.2 → 36.8 and 37.2 %. The page's scripts do not explain the points; the worker and
  the GPU process were not profiled.

**On `10de656a`**, with the flow's limits on (`RUN_STRICT` not 0), three of the scenes above ran again and passed: `far-late-worker-4x`
(longest stand 85 ms, 27 over 60 ms, leap 0.17), `far-30-busy` (longest frame 35 ms, no stand) and `far-gate` (eight
gates, the hero runs on after 48 to 216 ms, leap 0.14). The table above is from before the rebase, on `3797f6f5`; the other scenes did not run again.

## Figures as meshes: lines as hulls (issue 338, 2026-12-03)

The figures' lines drawn as hulls in the figure's own render pass (`baked/direct.ts`,
[decisions](decisions.md#the-figures-lines-are-hulls-in-their-own-draw-issue-338-2026-12-03)) instead of the outline's
six screen-space passes (section below). The owner's goal: at Graphics Low the meshes no heavier than raymarched
anywhere, at High no more than about 5 % heavier.

**Machine:** Apple M4 (Mac mini), Chrome 158 headed, ANGLE Metal, no other bench running. **Method:** `node
apps/web/tools/creature-bench.mjs --phase=cost --graphics=low|high --n=1,10,40 --motion=run,stand --rounds=3 [--phone]`,
the same crowd, sizes and switch as below, the median of 3 rounds. Two numbers a case:

- **entity:** the entity pass's GPU ms from fence timers, 60 paced frames (what the section below gives).
- **frame:** ms a whole frame, 120 frames back to back, synced: the GPU's throughput for everything in the frame.

At phone size the entity pass's fence time is larger than the whole frame's, so there it also counts what a paced,
idle GPU pays to start (a lower clock, each draw's setup). Both are given; neither is a phone.

**The crowd now has its heroes.** In the section below every fourth figure of the crowd was meant to be a hero, but they
were made with `grow` 0 and the entity pass skips a figure under 0.01: no hero was drawn on either path. They are drawn
now (`grow` 1), so the numbers here are not comparable with those below cell for cell.

### Entity pass, GPU ms (raymarched → meshes)

| Graphics | Size    | 1 run       | 1 stand     | 10 run              | 10 stand            | 40 run              | 40 stand            |
| -------- | ------- | ----------- | ----------- | ------------------- | ------------------- | ------------------- | ------------------- |
| Low      | desktop | 0.94 → 0.82 | 0.84 → 0.81 | 1.64 → 1.47 (−11 %) | 1.57 → 1.46 (−7 %)  | 1.80 → 1.82 (+1 %)  | 1.78 → 1.83 (+3 %)  |
| Low      | phone   | 0.78 → 0.82 | 0.71 → 0.72 | 1.20 → 1.54 (+28 %) | 1.27 → 1.40 (+10 %) | 1.37 → 1.69 (+23 %) | 1.35 → 1.70 (+26 %) |
| High     | desktop | 0.84 → 0.78 | 0.73 → 0.68 | 1.43 → 1.23 (−14 %) | 1.34 → 1.26 (−5 %)  | 1.59 → 1.60 (+1 %)  | 1.61 → 1.57 (−2 %)  |
| High     | phone   | 1.00 → 1.01 | 0.82 → 0.85 | 1.69 → 1.65 (−2 %)  | 1.71 → 1.59 (−7 %)  | 1.86 → 1.98 (+6 %)  | 1.76 → 1.86 (+6 %)  |

### Whole frame, ms (raymarched → meshes)

| Graphics | Size    | 1 run       | 1 stand     | 10 run             | 10 stand           | 40 run              | 40 stand            |
| -------- | ------- | ----------- | ----------- | ------------------ | ------------------ | ------------------- | ------------------- |
| Low      | desktop | 3.29 → 3.29 | 3.29 → 3.27 | 3.78 → 3.56 (−6 %) | 3.81 → 3.53 (−7 %) | 4.09 → 3.69 (−10 %) | 4.07 → 3.71 (−9 %)  |
| Low      | phone   | 1.02 → 0.99 | 0.99 → 0.98 | 1.20 → 1.10 (−8 %) | 1.21 → 1.12 (−7 %) | 1.29 → 1.26 (−3 %)  | 1.30 → 1.25 (−4 %)  |
| High     | desktop | 7.11 → 6.99 | 6.99 → 7.03 | 7.75 → 7.42 (−4 %) | 7.76 → 7.48 (−4 %) | 8.17 → 7.91 (−3 %)  | 8.23 → 7.94 (−3 %)  |
| High     | phone   | 2.02 → 1.91 | 1.92 → 1.91 | 2.36 → 2.07 (−12 %) | 2.40 → 2.14 (−11 %) | 2.61 → 2.29 (−12 %) | 2.53 → 2.22 (−12 %) |

**Against the goal.** By the whole frame, the meshes are no heavier than raymarched in any case, at Low and at High. By
the entity pass's fence time: Low desktop is within 3 % (the 40 cases are 0.02 and 0.05 ms, inside a round's spread),
High desktop within 1 %, High phone within 6 %, and **Low phone misses: +10 to +28 % with 10 and 40 figures** (0.13 to
0.34 ms). A run before the clean-up gave the same picture (Low phone +10 to +30 % by the fence, −3 to −7 % by the frame;
one High desktop case at +16 % that this run, repeated, puts at +1 %).

The old outline in the run before the clean-up (same crowd, with heroes), for scale (entity, raymarched → outline): Low desktop +17 % at 10, +62 % at 40; Low
phone +45 to +56 %; High desktop +18 to +88 %; High phone +28 to +69 %. Whole frame: up to +16 % at 40.

**Where Low phone's extra goes** (fence ms, 10 and 40 figures, by turning parts off with bench knobs since removed):

- **No hulls at all** (the bodies only): still +5 to +20 % over raymarched. The rest of the gap is the mesh draws
  themselves in a paced frame (three programs a pass, a draw a level of detail and a part set), not the lines.
- **No depth prepass:** no gain.
- **One unscissored depth clear of the whole atlas** in place of a scissored clear a cell: slower (phone frame 1.38
  against 1.21 ms). Dropped.

### Not measured

- **A real phone.** The phone size here is this Mac's GPU on a phone's pixels. The fence number and the
  frame number disagree at that size; only a real tiled phone GPU can say which is nearer.
- **The JS of a frame and the cold start** were not run again: the change only moves GL calls within the same passes
  (no new uploads, no allocation a frame), and the outline's programs are gone from the warm-up.

### Radeon 780M (2026-12-03)

**Machine:** Windows 11, Ryzen 9 8945HS with its Radeon 780M (driver 32.0.21030.2001), Chrome 158 headed, ANGLE
Direct3D11 (the WebGL renderer string checked on every run), balanced power plan, no other bench running (CPU 2 to 5 %
between runs). **Method:** the same commands and cases as above on `050e385c`; the tables are the first run, the median
of 3 rounds. Every 10 and 40 figure case was run a second time. Not comparable cell for cell with the M4.

Entity pass, GPU ms from fence timers (raymarched → meshes):

| Graphics | Size    | 1 run       | 1 stand     | 10 run      | 10 stand    | 40 run      | 40 stand    |
| -------- | ------- | ----------- | ----------- | ----------- | ----------- | ----------- | ----------- |
| Low      | desktop | 0.24 → 0.03 | 0.08 → 0.01 | 0.75 → 0.18 | 0.66 → 0.15 | 0.91 → 2.72 | 0.86 → 2.65 |
| Low      | phone   | 0.09 → 0.08 | 0.03 → 0.02 | 0.39 → 0.31 | 0.37 → 0.26 | 0.38 → 3.39 | 0.37 → 3.40 |
| High     | desktop | 0.05 → 0.01 | 0.02 → 0.00 | 0.21 → 0.04 | 0.17 → 0.03 | 0.24 → 1.35 | 0.25 → 1.39 |
| High     | phone   | 0.24 → 0.05 | 0.07 → 0.01 | 1.15 → 0.41 | 1.07 → 0.31 | 1.29 → 3.72 | 1.27 → 3.64 |

Whole frame, ms (raymarched → meshes):

| Graphics | Size    | 1 run               | 1 stand            | 10 run              | 10 stand            | 40 run              | 40 stand              |
| -------- | ------- | ------------------- | ------------------ | ------------------- | ------------------- | ------------------- | --------------------- |
| Low      | desktop | 4.22 → 4.00 (−5 %)  | 4.00 → 4.02 (0 %)  | 4.33 → 4.64 (+7 %)  | 4.25 → 4.57 (+7 %)  | 4.45 → 6.03 (+36 %) | 4.43 → 5.88 (+33 %)   |
| Low      | phone   | 1.68 → 1.43 (−15 %) | 1.41 → 1.41 (0 %)  | 1.61 → 1.95 (+21 %) | 1.61 → 1.99 (+24 %) | 1.65 → 3.17 (+92 %) | 1.64 → 3.13 (+91 %)   |
| High     | desktop | 9.10 → 8.89 (−2 %)  | 8.78 → 8.80 (0 %)  | 9.20 → 9.64 (+5 %)  | 9.23 → 9.48 (+3 %)  | 9.74 → 11.81 (+21 %) | 9.81 → 11.77 (+20 %) |
| High     | phone   | 2.30 → 2.01 (−13 %) | 2.02 → 2.01 (−1 %) | 2.39 → 2.59 (+9 %)  | 2.38 → 2.51 (+6 %)  | 2.49 → 3.89 (+56 %) | 2.47 → 3.81 (+54 %)   |

The second run of the whole frame (10 run, 10 stand, 40 run, 40 stand): Low desktop +7, +8, +34, +34 %; Low phone +18,
+16, +89, +90 %; High desktop +4, +4, +19, +18 %; High phone +6, +6, +54, +54 %.

JS inside `render()`, CPU ms, median (raymarched → meshes):

| Graphics | Size    | 1 run       | 1 stand     | 10 run      | 10 stand    | 40 run      | 40 stand    |
| -------- | ------- | ----------- | ----------- | ----------- | ----------- | ----------- | ----------- |
| Low      | desktop | 0.31 → 0.31 | 0.31 → 0.33 | 0.23 → 0.26 | 0.22 → 0.25 | 0.25 → 0.43 | 0.25 → 0.42 |
| Low      | phone   | 0.21 → 0.23 | 0.19 → 0.20 | 0.24 → 0.28 | 0.23 → 0.26 | 0.26 → 0.30 | 0.26 → 0.30 |
| High     | desktop | 0.31 → 0.34 | 0.31 → 0.30 | 0.23 → 0.26 | 0.23 → 0.25 | 0.25 → 0.37 | 0.27 → 0.36 |
| High     | phone   | 0.22 → 0.25 | 0.20 → 0.20 | 0.26 → 0.31 | 0.23 → 0.28 | 0.27 → 0.29 | 0.26 → 0.29 |

**Against the goal: missed.** One figure meets it. With 10 figures the entity pass's fence time is lighter, but the whole
frame is 3 to 9 % heavier on High (over the 5 % only at phone size) and 7 to 24 % heavier on Low. With 40 figures the
meshes are much heavier by both numbers: +18 to +21 % a frame on High desktop, +33 to +36 % on Low desktop, +54 to +56 %
on High phone, +89 to +92 % on Low phone. JS is 0 to 0.2 ms higher.

**Where the time goes**, by turning parts off with temporary knobs that are not committed (3 or 5 rounds, standing):

- **40 figures: the figures drawn live.** Without their draws the frame is level with raymarched on High desktop (9.74 →
  9.71 ms) and +9 % on Low phone. They are the crowd's two bosses (and at desktop size a `gall`), too big for a sprite
  cell, drawn every frame at level 0: 29 020 triangles a boss, three times (body and two hulls). With the draws kept but
  scissored to no pixels the cost stays, so it is not fill; without their hulls about half of it goes. **At level 1**
  (4620 triangles) High desktop goes from +20 % to +6 % a frame (entity 1.37 → 0.31 ms) and Low phone from +88 % to
  +41 %.
- **The upload of the figures' data in the frame that draws from it** (the creatures' instance buffers, the humanoid's
  two textures). With those uploads skipped (the draws then read stale data, so take it as a bound) 10 figures at Low
  phone go from +23 % to −5 %, 40 at High desktop from +20 % to +10 %, 40 at Low phone from +88 % to +55 %. Without the
  cells' draws altogether 10 figures at Low phone are −9 %. The scissored clears and the depth invalidate are not it.

The fix built from this is the next subsection.

**Cold start** (`--phase=cold --path=ray|mesh --salt=<n>`, High desktop, 5 alternating runs of each with a new salt, then
the same salt again; ms, median and range):

| Run                    | Linked              | First draws (warm-up) | First frame of 40 | Longest frame while loading |
| ---------------------- | ------------------- | --------------------- | ----------------- | --------------------------- |
| raymarched, new salt   | 10716 (10315–10916) | 14854 (14422–15140)   | 87 (82–94)        | 249 (232–371)               |
| meshes, new salt       | 13814 (13482–14068) | 8377 (7934–8467)      | 530 (507–542)     | 338 (154–490)               |
| raymarched, same salt  | 9916 (9733–10149)   | 14217 (14067–14514)   | 98 (85–101)       | 73 (38–228)                 |
| meshes, same salt      | 12882 (12850–13248) | 7861 (7777–7892)      | 60 (59–63)        | 192 (84–341)                |

Cold, from the first ask to the first frame of 40, the meshes take 22.6 s and raymarched 25.6 s (medians), against about
3 and 4 s on the M4. The warm-up is one blocking call in this bench (8 s with meshes, 15 s raymarched), not counted in
the longest frame. The same salt again is barely faster: the tool opens a fresh profile each run, so this is not a warm
start as a returning player has it.

**Look** (`--phase=look`, Low phone and High desktop): no hole, missing line, depth fighting or flicker over the 8 run
frames that the M4's pictures ([mesh-figs-lines](playtest/runs/mesh-figs-lines/)) do not also have. The slivers at the
boss's edge and the ragged contour at the blotmastiff's chin are in both. No picture added.

### Radeon 780M after the fix: no uploads, coarse hulls (2026-12-03)

The figures' floats as uniforms, the hulls at level 1 and no depth prepass
([decisions](decisions.md#the-figures-data-are-uniforms-the-hulls-coarse-issue-338-2026-12-03)). Same machine, commands and
cases as above, the median of 3 rounds (the High desktop rounds of one case differ by up to 3 %). "Before" is the
table of the subsection above.

Whole frame, ms (raymarched → meshes):

| Graphics | Size | 1 run | 1 stand | 10 run | 10 stand | 40 run | 40 stand |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Low | desktop | 4.13 → 3.85 (−7 %) | 3.88 → 3.91 (+1 %) | 4.25 → 4.00 (−6 %) | 4.19 → 3.89 (−7 %) | 4.40 → 4.24 (−4 %) | 4.37 → 4.24 (−3 %) |
| Low | phone | 1.68 → 1.42 (−16 %) | 1.42 → 1.41 (−1 %) | 1.61 → 1.52 (−6 %) | 1.60 → 1.49 (−7 %) | 1.64 → 1.70 (+4 %) | 1.64 → 1.68 (+2 %) |
| High | desktop | 8.92 → 8.60 (−4 %) | 8.58 → 8.74 (+2 %) | 9.27 → 8.92 (−4 %) | 9.05 → 8.95 (−1 %) | 9.73 → 9.53 (−2 %) | 9.62 → 9.57 (−1 %) |
| High | phone | 2.35 → 2.05 (−13 %) | 2.02 → 2.10 (+4 %) | 2.43 → 2.14 (−12 %) | 2.38 → 2.21 (−7 %) | 2.56 → 2.35 (−8 %) | 2.57 → 2.36 (−8 %) |

Entity pass, GPU ms from fence timers (raymarched → meshes):

| Graphics | Size | 1 run | 1 stand | 10 run | 10 stand | 40 run | 40 stand |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Low | desktop | 0.24 → 0.01 | 0.07 → 0.00 | 0.75 → 0.08 | 0.69 → 0.06 | 0.95 → 0.71 | 0.91 → 0.63 |
| Low | phone | 0.06 → 0.01 | 0.02 → 0.01 | 0.33 → 0.06 | 0.27 → 0.07 | 0.29 → 0.46 | 0.26 → 0.50 |
| High | desktop | 0.05 → 0.01 | 0.02 → 0.00 | 0.20 → 0.02 | 0.17 → 0.01 | 0.24 → 0.21 | 0.22 → 0.18 |
| High | phone | 0.20 → 0.01 | 0.06 → 0.01 | 1.04 → 0.15 | 0.91 → 0.13 | 1.20 → 0.80 | 1.20 → 0.76 |

JS inside `render()`, CPU ms, median (raymarched → meshes):

| Graphics | Size | 1 run | 1 stand | 10 run | 10 stand | 40 run | 40 stand |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Low | desktop | 0.21 → 0.34 | 0.30 → 0.31 | 0.22 → 0.24 | 0.21 → 0.23 | 0.26 → 0.28 | 0.26 → 0.28 |
| Low | phone | 0.20 → 0.23 | 0.19 → 0.19 | 0.23 → 0.26 | 0.23 → 0.24 | 0.27 → 0.28 | 0.24 → 0.27 |
| High | desktop | 0.29 → 0.34 | 0.29 → 0.28 | 0.21 → 0.28 | 0.22 → 0.23 | 0.24 → 0.28 | 0.24 → 0.26 |
| High | phone | 0.25 → 0.23 | 0.20 → 0.20 | 0.24 → 0.27 | 0.28 → 0.24 | 0.27 → 0.34 | 0.26 → 0.28 |

**40 figures with lighter models** (`--budget`): every creature over its budget at level 0 (a boss 6,000 triangles,
others 3,000; 12 of the crowd's 16) is drawn at level 1 always, as a stand-in for the lighter models to come. Whole
frame, ms:

| Graphics | Size | 40 run | 40 stand |
| --- | --- | --- | --- |
| Low | desktop | 4.35 → 4.13 (−5 %) | 4.33 → 4.11 (−5 %) |
| Low | phone | 1.65 → 1.61 (−2 %) | 1.64 → 1.57 (−4 %) |
| High | desktop | 9.65 → 9.41 (−3 %) | 9.63 → 9.39 (−3 %) |
| High | phone | 2.56 → 2.35 (−8 %) | 2.56 → 2.23 (−13 %) |

**Against the goal:** met in every case but one. **40 figures at Low phone with today's models are 2 to 4 % heavier**
(0.04 to 0.06 ms, about the spread of a round; +91 % before); with the stand-ins they are 2 to 4 % lighter. The +4 % of 1
standing figure at High phone is 0.08 ms, and one of its rounds was lighter than raymarched. By the fence timer the same Low phone case is
0.46 to 0.50 ms against 0.26 to 0.29.

**What each part gave** (40 standing, whole frame against raymarched, one run each):

| | Low phone | Low desktop | High desktop |
| --- | --- | --- | --- |
| before | +92 % | +33 % (above) | +18 % |
| uniforms for the uploads | +24 % | – | +2 % |
| and no depth prepass | +15 % | +3 % | – |
| or hulls at level 1 | +13 % | +2 % | – |
| **and both** | +4 % | −2 % | – |

**Look** ([High desktop](playtest/runs/mesh-figs-780m/high-desktop.jpg),
[Low phone](playtest/runs/mesh-figs-780m/low-phone.jpg): raymarched, the meshes before, the meshes now; play distance, then
the boss, a blotmastiff and the hero close up). The uniforms alone change no pixel of the three smaller figures close up. The coarse hulls show
only close up at High: the contour turns in short straight pieces and is thinner in places (the blotmastiff's back and nose).
At play distance it reads the same.

**Not measured:** a phone with this form. The M4, and one large figure filling the screen, are in the next subsection.

## Four monsters that are only meshes (2026-12-03)

The Plumb-Knight, the Charcoal Hound, the Lock-Box and the Blot-Ogre, each beside an existing monster that is drawn as meshes too. Apple M4,
headed Chrome 158 (ANGLE Metal), 1600 × 900, the sprite cache on as in play, the median of 6 rounds of the mesh path:
`node apps/web/tools/creature-bench.mjs --phase=cost --n=1,10 --only=<archetype> --scale=<scale> --rounds=6 --graphics=high` (and `low`).
The new ones are at their scale in the game (1, 1, 1.05 and 1.1). Whole frame in ms, run / stand, and in brackets the entity pass' GPU ms:

| Monster | High, 1 figure | High, 10 figures | Low, 1 figure | Low, 10 figures |
| --- | --- | --- | --- | --- |
| Plumb-Knight | 5.19 / 5.48 (1.00 / 0.93) | 6.00 / 5.83 (1.26 / 1.29) | 2.13 / 2.04 (1.06 / 0.90) | 2.26 / 2.33 (1.19 / 1.71) |
| mantlet, scale 1.2 | 5.29 / 5.15 (0.97 / 0.90) | 5.74 / 5.89 (1.24 / 1.19) | 2.00 / 1.99 (1.30 / 1.18) | 2.23 / 2.31 (1.69 / 1.70) |
| Charcoal Hound | 5.12 / 5.22 (0.97 / 0.94) | 5.78 / 5.92 (1.26 / 1.31) | 2.00 / 2.05 (1.32 / 1.26) | 2.31 / 2.22 (1.76 / 1.77) |
| scrawlhorn, scale 1.1 | 5.24 / 5.23 (0.99 / 0.91) | 6.00 / 6.13 (1.00 / 1.24) | 2.00 / 2.00 (1.30 / 1.26) | 2.46 / 2.36 (1.67 / 1.68) |
| Lock-Box | 5.16 / 5.13 (0.93 / 0.96) | 5.71 / 5.73 (1.27 / 1.28) | 1.99 / 1.97 (1.32 / 1.20) | 2.18 / 2.19 (1.83 / 1.77) |
| shellsnap, scale 1.05 | 5.23 / 5.23 (1.06 / 0.92) | 5.97 / 5.79 (1.21 / 1.20) | 1.98 / 2.03 (1.32 / 1.22) | 2.23 / 2.25 (1.69 / 1.68) |
| Blot-Ogre | 5.34 / 5.18 (0.98 / 0.94) | 6.70 / 6.67 (2.13 / 2.06) | 2.01 / 2.00 (1.39 / 1.34) | 3.17 / 3.08 (2.55 / 2.53) |

- **One figure:** level with the existing ones; what is between them is within the spread of the rounds.
- **Ten Plumb-Knights, Hounds or Lock-Boxes:** within about 0.3 ms of the monster beside them, in both directions.
- **Ten Blot-Ogres miss the goal** (no dearer than a monster of like size): 0.8 to 1.0 ms more a frame than ten mantlets. 9 of the 10 are
  drawn live every frame, where the mantlets come from the sprite cache. His bounding sphere holds the raised arms of the slam, and so near the
  camera its box is over the cache's largest cell (560 px). In the game he is one in three or four of a pack of 3 to 5, so ten of
  him this near are not expected.
- **Against the mantlet of his height** (scale 1.55) he was run twice, and both times other work slowed the machine unevenly: one mantlet at
  High took 9.6 to 10.0 ms, against 5.2 above. Ten at High, whole frame, run / stand: mantlets 12.5 / 11.9 and 12.3 / 13.1, Blot-Ogres 8.0 / 7.9 and
  14.2 / 14.2. At Low: mantlets 2.6 / 4.5 and 4.6 / 2.3, Blot-Ogres 3.4 / 3.3 and 3.2 / 3.5. The frames do not settle it; the entity pass
  was dearer for him in seven of the eight pairs, and 2 of 10 mantlets of that size are drawn live.

**Not measured:** a phone, the Radeon 780M, `pnpm perf:bench`, the cost of the marks on the ground.

### Five beasts, and the Blot-Ogre again (2026-12-03)

The same bench on the same Apple M4 (headed Chrome 158, 1600 × 900, sprite cache on), the median of 3 rounds (`--rounds=3`), each at its
scale in the game (1, 1.15, 1, 0.9 and 0.86; the Fiend and the Cloak at an ordinary monster's rank). The three old monsters below them were
measured in the same hour. Whole frame in ms, run / stand, in brackets the entity pass' GPU ms. The last column: how many of the ten the
cache does not hold.

| Monster | High, 1 figure | High, 10 figures | Low, 1 figure | Low, 10 figures | Live |
| --- | --- | --- | --- | --- | --- |
| Sketch-Wyvern | 4.94 / 5.08 (1.06 / 0.94) | 5.90 / 5.87 (1.44 / 1.42) | 2.00 / 1.94 (1.36 / 1.28) | 2.37 / 2.37 (1.85 / 1.83) | 5 |
| Charcoal Manticore | 5.08 / 4.95 (0.97 / 0.90) | 5.71 / 5.56 (1.34 / 1.40) | 1.97 / 1.87 (1.34 / 1.27) | 2.29 / 2.28 (1.78 / 1.83) | 4 |
| Ink-Drake | 5.15 / 5.17 (1.00 / 0.99) | 5.90 / 5.73 (1.44 / 1.39) | 1.96 / 1.90 (1.36 / 1.35) | 2.31 / 2.25 (1.89 / 1.97) | 6 |
| Crosshatch Fiend | 5.23 / 4.94 (0.99 / 0.97) | 6.00 / 6.10 (1.57 / 1.58) | 1.95 / 1.98 (1.38 / 1.34) | 2.50 / 2.52 (2.01 / 2.15) | 6 |
| Tatter-Cloak | 5.01 / 4.91 (1.06 / 0.91) | 5.73 / 5.80 (1.32 / 1.27) | 1.96 / 2.03 (1.41 / 1.22) | 2.23 / 2.24 (1.79 / 1.84) | 2 |
| Blot-Ogre, again | 4.90 / 5.07 (1.01 / 0.92) | 5.82 / 5.99 (1.53 / 1.52) | 1.94 / 1.91 (1.51 / 1.38) | 2.41 / 2.40 (2.06 / 2.12) | 4 |
| scrawlhorn, scale 1.1 | 5.20 / 4.99 (0.94 / 0.96) | 5.65 / 5.69 (1.26 / 1.27) | 2.02 / 1.93 (1.30 / 1.31) | 2.35 / 2.27 (1.79 / 1.85) | 1 |
| shellsnap, scale 1.05 | 4.99 / 4.88 (0.99 / 0.89) | 5.86 / 5.58 (1.22 / 1.17) | 1.96 / 1.93 (1.40 / 1.26) | 2.19 / 2.16 (1.67 / 1.68) | 0 |
| mantlet, scale 1.2 | 5.13 / 4.92 (0.93 / 0.97) | 5.55 / 5.64 (1.26 / 1.23) | 1.98 / 1.96 (1.38 / 1.28) | 2.19 / 2.23 (1.63 / 1.60) | 0 |

- **One figure:** no dearer than the old ones.
- **Ten Cloaks, Manticores, Drakes or Wyverns:** within about 0.3 ms of the old ones.
- **Ten Crosshatch Fiends are dearer:** 0.45 ms at High and 0.3 ms at Low more than ten mantlets. Its horns and claws make it almost 3 m
  wide and high, and 6 of the 10 are over the largest cell. It is an elite, one in five of a pack.
- **The Blot-Ogre** cost 0.8 to 1.0 ms more than ten mantlets, and now costs 0.2 to 0.35 ms more: the cache measures him by a box round
  the pose he is in (`baked/clip-boxes.ts`), not by the sphere round all his clips. 4 of the 10 are drawn live, where it was 9.
- **Cells of 640 and 720 px** left 1 to 3 of the ten live and gained 0.2 ms or less, for an atlas that can have to be twice as high. Not taken.

**Not measured:** a phone, the Radeon 780M, `pnpm perf:bench`, the cost of the marks on the ground, elites.

## The Overdrawn Colossus as meshes (2026-12-03)

The boss' new model (3,374 triangles at level 0, 1,082 at level 1) against its raymarched figure, one figure at the content's scale of 2.8
(the game draws a boss another 1.55 times larger). Apple M4, headed Chrome 158 (ANGLE Metal), 1600 × 900, the form with the figures' data as
uniforms and the hulls at level 1, the median of 6 rounds:
`node apps/web/tools/creature-bench.mjs --phase=cost --n=1 --only=colossus --scale=2.8 --rounds=6 --graphics=high` (and `low`).

| Graphics | Motion | Whole frame, ms | Entity pass, GPU ms | JS in `render()`, ms |
| --- | --- | --- | --- | --- |
| High | run | 10.88 → 8.72 (−20 %) | 4.66 → 2.16 | 0.21 → 0.23 |
| High | stand | 11.50 → 9.21 (−20 %) | 4.70 → 2.23 | 0.24 → 0.24 |
| Low | run | 6.93 → 4.91 (−29 %) | 4.30 → 2.35 | 0.27 → 0.31 |
| Low | stand | 7.02 → 4.70 (−33 %) | 4.35 → 2.30 | 0.25 → 0.26 |

Raymarched → meshes. The meshes were lighter in the whole frame and in the entity pass in every round. The machine ran other work beside it. Files: 133 kB
(`.glb`) and 48 kB (clips) raw. **Not measured:** a phone, the Radeon 780M, phone size, the cost of the new marks.

### The Ink-Horned Warden in the Colossus' place (2026-12-03)

The same boss' new figure (4,716 triangles at level 0, 1,926 at level 1) against the figure of the table above, both as meshes: main c35f0e0f and
the Warden's branch on it, so before the four monsters. The same machine and command with `--graphics=high` and `low`, desktop size and `--phone`, the
median of 6 rounds. Colossus → Warden:

| Graphics, size | Motion | Whole frame, ms | Entity pass, GPU ms |
| --- | --- | --- | --- |
| High, desktop | run | 10.23 → 12.35 | 2.83 → 2.59 |
| High, desktop | stand | 9.90 → 12.10 | 2.76 → 2.39 |
| High, phone | run | 5.84 → 5.35 | 3.17 → 2.74 |
| High, phone | stand | 6.28 → 4.14 | 2.96 → 2.86 |
| Low, desktop | run | 4.18 → 3.63 | 3.09 → 2.55 |
| Low, desktop | stand | 3.95 → 5.29 | 2.67 → 2.30 |
| Low, phone | run | 1.43 → 1.22 | 1.54 → 1.70 |
| Low, phone | stand | 1.30 → 1.31 | 1.67 → 1.69 |

High at desktop size twice more, 8 rounds each, the order turned about:

| Repeat | Motion | Whole frame, ms | Entity pass, GPU ms |
| --- | --- | --- | --- |
| 1 | run | 11.94 → 10.49 | 3.33 → 2.21 |
| 1 | stand | 10.59 → 11.71 | 2.93 → 2.38 |
| 2 | run | 11.68 → 7.19 | 3.23 → 2.18 |
| 2 | stand | 11.77 → 7.33 | 3.07 → 2.04 |

- **The entity pass** is lighter for the Warden at every desktop and High size, and level to 0.16 ms dearer at Low and phone size.
- **The whole frame does not settle it.** It moved by several ms between two runs of the same code: in the first High run even the smudge, which
  costs next to nothing, took 11.5 ms. Other work may have run beside the last repeats. The Warden was slower in both motions of the first High
  run, standing in repeat 1 and standing at Low and desktop size, and faster or level in the other eight.

Files: 159 kB (`.glb`) and 72 kB (clips) raw. **Not measured:** a real phone, the Radeon 780M, `pnpm perf:bench`, the cost of the marks on the ground.

### Lighter creature bakes, and the M4 (2026-12-03)

Today's shapes baked again within a triangle budget ([decisions](decisions.md#lighter-bakes-for-the-creatures-over-their-triangle-budget-issue-338-2026-12-03)),
and the form of the subsection above measured on an M4 with them and with the new colossus.

**Triangles and files.** 30 creatures were over their budget (the first 15 are bosses: 6,000 / 2,000; the others 3,000 / 800);
all are within it now. Their `.glb` files together: 2,991 KB → 1,950 KB.

| Creature | Triangles L0 / L1 before | after | .glb KB |
| --- | --- | --- | --- |
| old_hog | 19046 / 2794 | 5994 / 2000 | 173 → 85 |
| pumice_gutter | 18340 / 2834 | 6000 / 1998 | 166 → 81 |
| inkwell | 16978 / 2806 | 5967 / 1987 | 157 → 81 |
| undermarker | 15262 / 2746 | 5962 / 2000 | 123 → 59 |
| thread_widow | 14300 / 2082 | 5960 / 1994 | 113 → 60 |
| blot_grandmother | 13358 / 2144 | 5987 / 2000 | 119 → 71 |
| gall | 12828 / 2010 | 5984 / 1998 | 124 → 80 |
| amber_matron | 11776 / 2042 | 5982 / 1969 | 97 → 60 |
| study_pumice | 11656 / 1918 | 5996 / 1968 | 116 → 80 |
| study_flood | 9472 / 1976 | 5928 / 1966 | 82 → 59 |
| last_frame | 9462 / 1568 | 5998 / 1820 | 110 → 89 |
| study_fire | 8585 / 1290 | 6000 / 1414 | 81 → 66 |
| pourer | 8189 / 1556 | 5977 / 1725 | 81 → 68 |
| rasp_mother | 7526 / 1020 | 5876 / 1160 | 62 → 52 |
| varnam_shroud | 6714 / 1419 | 5994 / 1510 | 72 → 68 |
| bristlehog | 13155 / 2288 | 2996 / 798 | 264 → 171 |
| blotmastiff | 12906 / 1700 | 2988 / 800 | 132 → 60 |
| cragling | 10258 / 1350 | 2966 / 798 | 102 → 50 |
| shellsnap | 7856 / 1422 | 3000 / 800 | 119 → 82 |
| scrawlhorn | 7683 / 1320 | 2998 / 798 | 90 → 55 |
| wisp | 7536 / 942 | 2996 / 800 | 97 → 66 |
| draftbow | 6006 / 1094 | 2984 / 800 | 63 → 41 |
| draftsword | 5556 / 1016 | 2998 / 800 | 59 → 41 |
| hatchbeetle | 5240 / 1068 | 2976 / 800 | 92 → 73 |
| puffcap | 4938 / 956 | 2996 / 800 | 66 → 51 |
| wickmoth | 4668 / 814 | 2996 / 786 | 53 → 42 |
| sproutling | 4464 / 872 | 3000 / 798 | 67 → 57 |
| blot_thief | 4022 / 832 | 2998 / 798 | 49 → 42 |
| needlewife | 3384 / 854 | 2962 / 800 | 33 → 30 |
| gilt_kite | 3136 / 576 | 2998 / 592 | 30 → 30 |

The largest simplifier errors are the bristlehog's (6.2 mm at level 0, 19.5 mm at level 1); the others are 1.6 to 4.6 mm and 6 to 11.4 mm.
Closed edges at level 1, which the hulls always draw: 25 of the 30 are closed at it. `amber_matron`, `inkwell` and `pourer`
have 3 open edges there and `rasp_mother` 6 (all four had none), and `varnam_shroud` has 124 (129 before: its body reaches the
edge of its grid). No hole shows at play distance.

**Look** ([before and after](playtest/runs/lighter-creatures/before-after.jpg), 1600 x 900, High, play distance: raymarched, the meshes
before, the meshes now, then both in an attack; taken on #391, before the raymarched world went). No figure looks broken. Close up the
contour is angular, and a boss that fills the screen shows a thin pale seam where two parts meet.

**Machine:** Apple M4 (Mac mini), Chrome 158 headed, ANGLE Metal, commit `8ccd8d48` of the branch `lighter-creatures`. No other bench ran.
**Method:** `creature-bench --phase=cost --graphics=low|high --n=1,10,40 --motion=run,stand --rounds=3 [--phone]`, the median of 3 rounds.
The one figure is the hero. Figures on `RAYMARCHED_ONLY` (the crowd's cragling) are raymarched on both sides.

Whole frame, ms (raymarched → meshes):

| Graphics | Size | 1 run | 1 stand | 10 run | 10 stand | 40 run | 40 stand |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Low | desktop | 2.07 → 1.95 (−6 %) | 1.92 → 1.94 (+1 %) | 2.58 → 2.21 (−14 %) | 2.50 → 2.24 (−10 %) | 2.87 → 2.53 (−12 %) | 2.84 → 2.49 (−12 %) |
| Low | phone | 0.76 → 0.87 (+15 %) | 0.85 → 0.85 (+0 %) | 1.02 → 0.96 (−6 %) | 1.04 → 0.96 (−8 %) | 1.14 → 1.02 (−10 %) | 1.14 → 1.03 (−9 %) |
| High | desktop | 4.99 → 5.09 (+2 %) | 4.86 → 4.90 (+1 %) | 6.02 → 5.71 (−5 %) | 5.92 → 5.65 (−5 %) | 6.91 → 6.41 (−7 %) | 6.75 → 6.62 (−2 %) |
| High | phone | 1.83 → 1.79 (−2 %) | 1.78 → 1.83 (+3 %) | 2.27 → 2.24 (−1 %) | 2.32 → 2.05 (−12 %) | 2.55 → 2.17 (−15 %) | 2.54 → 2.19 (−14 %) |

Entity pass, GPU ms from fence timers (raymarched → meshes):

| Graphics | Size | 1 run | 1 stand | 10 run | 10 stand | 40 run | 40 stand |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Low | desktop | 1.34 → 1.33 | 1.30 → 1.25 | 2.05 → 1.86 | 2.11 → 1.81 | 2.25 → 1.97 | 2.40 → 1.90 |
| Low | phone | 1.12 → 1.08 | 0.99 → 1.01 | 1.68 → 1.58 | 1.74 → 1.65 | 1.74 → 1.72 | 1.75 → 1.73 |
| High | desktop | 1.04 → 0.98 | 0.90 → 0.85 | 1.62 → 1.31 | 1.58 → 1.32 | 1.77 → 1.38 | 1.76 → 1.45 |
| High | phone | 1.18 → 1.10 | 1.06 → 1.07 | 1.76 → 1.57 | 1.84 → 1.48 | 1.98 → 1.68 | 1.94 → 1.55 |

JS inside `render()`, CPU ms, median (raymarched → meshes):

| Graphics | Size | 1 run | 1 stand | 10 run | 10 stand | 40 run | 40 stand |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Low | desktop | 0.62 → 0.65 | 0.60 → 0.58 | 0.65 → 0.68 | 0.66 → 0.69 | 0.65 → 0.78 | 0.73 → 0.78 |
| Low | phone | 0.61 → 0.66 | 0.62 → 0.61 | 0.69 → 0.75 | 0.68 → 0.81 | 0.74 → 0.77 | 0.67 → 0.81 |
| High | desktop | 0.69 → 0.53 | 0.62 → 0.69 | 0.78 → 0.81 | 0.68 → 0.77 | 0.81 → 0.85 | 0.69 → 0.76 |
| High | phone | 0.77 → 0.72 | 0.66 → 0.59 | 0.64 → 0.76 | 0.70 → 0.72 | 0.74 → 0.76 | 0.77 → 0.81 |

**Meshes are cheaper with 10 and 40 figures in every case** (1 to 15 % of a frame). With one figure they are level. The +15 % of 1
running hero at Low phone is noise: its raymarched rounds were 0.91, 0.75 and 0.76 ms, and 11 more rounds gave 0.85 → 0.86 ms
(standing 0.85 → 0.85). JS is up to 0.14 ms higher in a case, and lower in some.

**One large figure close up is not dearer on the M4: it is 24 to 51 % cheaper a frame.** One running boss, its scale 1.55, the camera at
3.2 times that (it fills most of the height, drawn live and not from the sprite cache), 3 rounds. So the dropped depth prepass does
not need to come back for this. It was not measured with the prepass, and the camera distance was a local change to the bench, not an option of it.

| Graphics | Size | old_hog, frame | old_hog, entity | colossus, frame | colossus, entity |
| --- | --- | --- | --- | --- | --- |
| Low | desktop | 5.05 → 2.45 (−51 %) | 4.18 → 1.70 (−59 %) | 5.76 → 3.52 (−39 %) | 4.76 → 2.81 (−41 %) |
| Low | phone | 1.42 → 0.83 (−41 %) | 2.08 → 1.22 (−42 %) | 1.56 → 1.04 (−33 %) | 2.14 → 1.54 (−28 %) |
| High | desktop | 8.06 → 5.51 (−32 %) | 3.92 → 1.36 (−65 %) | 8.62 → 6.52 (−24 %) | 4.46 → 2.42 (−46 %) |
| High | phone | 4.12 → 2.03 (−51 %) | 3.45 → 1.42 (−59 %) | 4.56 → 2.89 (−37 %) | 3.98 → 2.33 (−41 %) |

**Not measured:** the old bakes against the new ones in the same run (the gain of the lighter bakes alone), a real phone, the Radeon 780M with these bakes.

## Figures as meshes: cost (issue 338, 2026-12-03)

> **Replaced** by the lines as hulls (section above). This is the outline of #383, measured on a crowd without its
> heroes (see above).

The figures' production switch ([decisions](decisions.md#the-figures-as-meshes-are-one-production-switch-off-by-default-issue-338-2026-12-03)),
raymarched against meshes. **Machine:** Apple M4, Chrome 158 headed, ANGLE Metal. Another worker's game server
ran on the machine for part of the day; these runs were taken when no other bench ran. A round's spread was up to 0.5 ms,
so read only differences larger than that. The Radeon 780M is not measured yet.

**Method:** `node apps/web/tools/creature-bench.mjs --phase=cost --graphics=high|low --rounds=4 [--phone]`. A crowd
of 1, 10 or 40 figures (every fourth a hero, the rest the creature mix), running on the spot or standing, with the
sprite cache on as in play. Each round runs each path in turn: 60 frames with fence timers for the entity pass's GPU ms
(for the meshes, with their outline), then 60 frames for the JS of `render`. The table gives the median of 4 rounds.
Desktop is 1600 x 900 at ratio 1. Phone is 844 x 390 at ratio 3 with the internal scale pinned at 0.55.

### Entity pass, GPU ms (raymarched → meshes)

| Graphics | Size    | 1 run       | 1 stand     | 10 run             | 10 stand           | 40 run             | 40 stand           |
| -------- | ------- | ----------- | ----------- | ------------------ | ------------------ | ------------------ | ------------------ |
| High     | desktop | 0.61 → 0.57 | 0.71 → 0.93 | 1.38 → 1.74 (+26 %) | 1.57 → 2.00 (+27 %) | 2.09 → 3.18 (+52 %) | 2.04 → 3.22 (+57 %) |
| Low      | desktop | 0.68 → 0.70 | 0.69 → 0.67 | 1.35 → 1.76 (+30 %) | 1.29 → 1.84 (+42 %) | 1.78 → 2.94 (+66 %) | 1.71 → 2.96 (+73 %) |
| High     | phone   | 0.69 → 0.75 | 0.70 → 0.70 | 1.49 → 1.95 (+31 %) | 1.53 → 1.97 (+29 %) | 1.78 → 3.13 (+76 %) | 1.72 → 3.08 (+79 %) |
| Low      | phone   | 0.53 → 0.53 | 0.55 → 0.50 | 1.06 → 1.56 (+48 %) | 1.02 → 1.39 (+36 %) | 1.16 → 1.81 (+56 %) | 1.16 → 1.77 (+53 %) |

One figure (the hero) is equal. The 1-stand High desktop case spread from 0.57 to 1.04 ms on both paths. **With 10 and 40
figures the meshes are heavier in every case.** Each frame, the sprite cache refreshed 1.5 to 2 cells and drew 2 or 3
figures live at 40. That is the same on both paths.

**Where the time goes** (40 standing, High desktop, by turning parts off in an earlier run, before the one clear):

| Part | ms |
| --- | --: |
| The sprite cache's composites | 0.8 |
| Clearing the 4x target (three clears) | 0.73 |
| Resolving it | 0.6 |
| Seeds, rows and ink | 0.7 |
| The mesh draws themselves | 0.18 |
| The marches the meshes replace | about 0.75 |

The composites are on both paths. At 10 figures, with only one or two cells to refresh a frame, the outline's six
passes still cost about 0.4 ms. A smaller scratch target needed more rounds and was slower. That cost goes with the
number of passes, not with the area they cover.

- One `gl.clear` in place of three `clearBufferfv`: 2.94 against 3.26 ms and 2.84 against 3.26 ms at 40 standing. This
  change is kept.
- `invalidateFramebuffer` after the resolve and the rows: +1.3 to 1.5 ms. Dropped.
- A clear without the scissor: slower. Dropped.
- 2 samples instead of 4: 2.50 against 2.94 ms in one run, 3.22 against 2.84 ms in the next. No steady gain, so dropped.

### JS time

CPU ms inside `render()`, median: the same on both paths within 0.1 ms in every case above. The range is 0.18 to 0.47 ms
raymarched and 0.18 to 0.56 ms with meshes. The switch allocates nothing per frame.

### Cold start

`--phase=cold --path=ray|mesh --salt=<n>` covers every creature in the mix and the hero. A new salt gives a cold shader
source; the same salt again gives a warm one. Two cold runs were taken for each path. The table shows ms from the first
ask.

| Path       | Linked (files, parse, link) | First draws (warm-up) | First frame of 40 | Longest frame while loading |
| ---------- | --------------------------: | --------------------: | ----------------: | --------------------------: |
| raymarched |              1101, 1067 |            1390, 1335 |        1127, 1166 |                    23, 19 |
| meshes     |              1930, 1833 |              291, 285 |          582, 488 |                  374, 180 |
| warm: raymarched | 17, 17 | 4, 5 | 23, 20 | 17, 17 |
| warm: meshes | 167, 133 | 4, 2 | 180, 47 | 31, 22 |

Cold, the meshes are ready about 1 s sooner: 2.6 to 2.8 s against 3.6 s in all. Their longest frame while loading
(0.2 to 0.4 s, parsing and uploading files) falls behind a loading screen. A page with the switch on still compiles a
raymarched program for any figure drawn before its meshes are ready.

### Download

The files are fetched only with the switch on, and only an archetype's own. The sizes are the files in `apps/web/src/assets/models`, compressed with brotli at quality 11:

- **Every figure:** 55 files, 4491 kB raw, 2736 kB brotli.
- **A zone:** 802 to 1111 kB brotli. That is its own monsters with the figures every zone shows, through `zoneFigures`.
- **The hero alone** (body, hair, kits, cloaks): 417 kB.
- **The largest files:** `humanoid-hair.glb` 165 kB, `colossus.glb` 161 kB, `humanoid-kits.glb` 149 kB and
  `bristlehog.glb` 99 kB (270 kB raw, 34 parts).

The code is a chunk of its own, loaded with the first file.

## Baked figure meshes: far lines, the drawn bow, grazing steps (issue 338, 2026-12-03)

The outline's distance without the extra half px, the bow's bend and arrow, the string's level 0 at level 1, and no
inner line on a grazed step
([decisions.md](decisions.md#baked-figure-meshes-far-lines-the-drawn-bow-grazing-steps-issue-338-2026-12-03)).
**Machine:** MacBook (Apple M4, macOS 26.1), Chrome 158, ANGLE Metal, on mains power; other agents' sessions were open
(load average 5 to 12 during the bench).

### A crowd

**Method:** as for the outline (below): `node apps/web/tools/shader-bench.mjs --meshfigs=1 --abfigs=8 --crowd=<n>`,
medians of 8 rounds of the mesh figures off and on in one page, one run each, run one after another.

| Humanoids | Entity pass GPU ms, raymarched | meshes | Whole frame ms, raymarched | meshes | Mesh draws |
| --------: | -----------------------------: | -----: | -------------------------: | -----: | ---------: |
|         1 |                          0.854 |  0.883 |                      8.892 |  8.655 |          6 |
|        10 |                          1.842 |  1.892 |                      9.212 |  8.615 |         10 |
|        40 |                          2.238 |  2.250 |                      9.740 |  8.992 |         12 |

The machine was busier than for the outline's section (both paths are slower). The meshes' entity pass is within 0.01 to
0.05 ms of raymarched (the outline's section: 0.04 to 0.32 ms more) and the whole frame 0.24 to 0.75 ms less. The string
at level 0 adds 18 vertices to level 1 (6569 vertices in all); the grazing test is one more fetch on a seed's step.

### The compare

**Method:** `node apps/web/tools/compare-mesh.mjs --subset=full --only=<cases>` (SwiftShader, no bars changed). New
cases: `range-<idle|walk|attack>-<k0|k1|k4|k6|sproutling|blotmastiff>-d<15.5|24|42>` (the default camera is 15.5 m,
the zoom 7 to 42) and `pose-draw-k3-a<1|5>-d<8|15.5|24|42>` (the bow's shot, action 5, near full pull; the `attack`
pose is a melee swing). Pictures (raymarched | before | after): `docs/playtest/runs/mesh-look/`.

| Case                           | Before: IoU, ΔE | After: IoU, ΔE | Note                                              |
| ------------------------------ | --------------: | -------------: | ------------------------------------------------- |
| turn-k6-a2-d24                 |     0.959, 12.0 |     0.966, 3.91 | the line as dark as raymarched (`far-24m.jpg`)    |
| range-idle-k0-d42              |     0.964, 12.0 |     0.954, 3.62 | (`far-42m.jpg`)                                   |
| pose-draw-k3-a1-d8             |     0.970, 1.22 |     0.984, 3.56 | the bend and the arrow; the arrow's ink is the ΔE |
| pose-draw-k3-a5-d8             |     0.974, 1.31 |     0.988, 1.33 | (`bow-8m.jpg`)                                    |
| pose-draw-k3-a1-d15.5          |     0.972, 9.17 |     0.983, 5.53 |                                                   |
| pose-draw-k3-a5-d15.5          |               – |     0.987, 1.44 | with the string's level 0                         |
| pose-draw-k3-a5-d24            |               – |     0.966, 3.52 | 7.24 with level 1's sliver, 5.83 in a run before |
| pose-walk-blotmastiff          |     0.990, 1.38 |     0.988, 1.09 | the 2 px mark is gone (`blotmastiff.jpg`)         |
| turn-k0-a0-d8                  |     0.988, 1.31 |     0.986, 1.47 | no line under the chin (`k0-chin.jpg`)            |
| pose-walk-k6-a1                |               – |     0.976, 1.12 |                                                   |
| creature-bristlehog-a0-d8      |     0.984, 5.75 |     0.980, 5.51 | **no** (ΔE): shape, not tint (below)              |

**The range** (54 cases, before the grazing test and the string's level 0; IoU, SSIM, ΔE):

| Distance | Standing                        | Walking                                     | Attacking                          | Pass  |
| -------- | ------------------------------- | ------------------------------------------- | ---------------------------------- | ----- |
| 15.5 m   | ΔE 0.6 to 3.1, IoU 0.986 up     | ΔE 2.4 to 3.5; kits 0, 1, 6 6.1 to 6.8      | ΔE 0.7 to 2.4; blotmastiff 5.7     | 14/18 |
| 24 m     | ΔE 2.1 to 6.2, IoU 0.966 to 0.979 | ΔE 2.0 to 6.0, IoU 0.949 to 0.983         | ΔE 2.4 to 6.0, IoU 0.942 to 0.979  | 7/18  |
| 42 m     | ΔE 2.8 to 6.0, IoU 0.942 to 0.970 | ΔE 3.1 to 8.2, IoU 0.937 to 0.968         | ΔE 3.5 to 4.9, IoU 0.932 to 0.975  | 1/18  |

At 24 and 42 m the misses are mostly IoU: the mask takes the shadow too, and on a figure 30 to 70 px high a fraction
of a pixel along the edge is a few per cent of the area. Side by side (`far-24m.jpg`, `far-42m.jpg`) they look alike.
Walking at 15.5 m, kits 0, 1 and 6 differ in the scarf's and sleeves' sway (the rig's approximations). A rerun of 13 of
them with the grazing test and the string's level 0 moved ΔE by −1.0 to +0.6.

**The bristlehog's body** (region ΔE 5.75): ink off on the mesh path, ΔE 4.65; shading off on both, 5.27. Over the
pixels body red in both pictures the means are (214, 72, 54) and (213, 72, 54). The region is the raymarched picture's
colour bin, and about 330 of its 4460 pixels are spike, line or background in the mesh's: the bake's spikes are jagged
and a little off. These numbers are from before #375 (since merged into this base with main), which changes the bristlehog;
its re-bake goes with that.

## A long straight run (2026-12-03)

The owner, on a phone: running straight for about 30 s, the hero stops for a moment and runs on. Causes and fix:
[decisions.md](decisions.md) "A run stopped when the clock corrected itself". Every cell is **before → after** (`main` at
`f0d89556` → the branch; the server is the same in both).

**In the browser.** `E2E_RELEASE=1 pnpm e2e straight-run --headed` (`RUN_STRICT=0` on `main`, which got the flow for the
run): Mac mini M4, 60 Hz, headed Chrome 157 on the real GPU, the production bundle, 75 s a scene, a level 30 hero that
never lets go of W or of the touch stick, on a way across the zone that nothing blocks. `4x`, `6x`: the page's CPU slowed
(the worker's is not). A **stand** is the time in which the drawn hero came no farther while the frames went on. `quiet`:
the link silent for 900 ms at 0.3, 25 and 45 s; `server-late`: the game server's process stopped for 700, 1000 and
300 ms at 12, 35 and 55 s. Units differ with the mount's rolled speed and the water on the way (a hero wades slower).

| scene | profile | units run | longest frame ms | frames over 50 ms | longest stand ms | steps back |
| --- | --- | --- | --- | --- | --- | --- |
| hearthmere-w-mount-low | cold | 531 → 640 | 19 → 19 | 0 → 0 | 0 → 0 | 0 → 0 |
| hearthmere-w-mount-low | warm | 531 → 640 | 19 → 19 | 0 → 0 | 0 → 0 | 0 → 0 |
| hearthmere-n-foot-low | cold | 461 → 462 | 19 → 19 | 0 → 0 | 0 → 0 | 0 → 0 |
| hearthmere-s-mount-auto | cold | 590 → 529 | 19 → 19 | 0 → 0 | 0 → 0 | 0 → 0 |
| larkmeadow-e-mount-low-4x | cold | 519 → 557 | 19 → 19 | 0 → 0 | 0 → 0 | 0 → 0 |
| larkmeadow-n-mount-auto-6x | cold | 458 → 517 | 19 → 19 | 0 → 0 | 0 → 0 | 0 → 0 |
| kitefield-w-mount-low-6x | cold | 462 → 462 | 19 → 19 | 0 → 0 | 0 → 0 | 0 → 0 |
| kitefield-s-foot-auto-4x | cold | 303 → 303 | 19 → 19 | 0 → 0 | 0 → 0 | 0 → 0 |
| phone-hearthmere-e-mount-auto-4x | cold | 555 → 667 | 19 → 19 | 0 → 0 | 0 → 0 | 0 → 0 |
| phone-hearthmere-e-mount-auto-4x | warm | 555 → 667 | 19 → 83 | 0 → 1 | 0 → 83 | 0 → 0 |
| phone-larkmeadow-w-foot-low-6x | cold | 473 → 501 | 19 → 19 | 0 → 0 | 0 → 0 | 0 → 0 |
| phone-wide-kitefield-n-mount-low-4x | cold | 557 → 557 | 19 → 19 | 0 → 0 | 0 → 0 | 0 → 0 |
| phone-kitefield-w-mount-low-4x-quiet | cold | 606 → 462 | 19 → 19 | 0 → 0 | 768 → 0 | 16 → 0 |
| phone-hearthmere-w-mount-low-4x-server-late | cold | 530 → 574 | 19 → 19 | 0 → 0 | 818 → 0 | 27 → 0 |
| larkmeadow-w-foot-low-server-late | cold | 478 → 520 | 19 → 19 | 0 → 0 | 817 → 0 | 27 → 0 |

- **Nothing in the rendering stops the run here.** Before the fix too, no scene had a frame over 19 ms: three zones, cold
  and warm shader cache, Low and Auto, on foot and mounted, 4x and 6x, phone sizes. A ground chunk takes
  about 1.3 ms (3.5 ms at p95; timed in Node), two a frame. A Chrome trace of 45 s of the first desktop and phone scene has no main-thread task over 50 ms.
- **The stands come about 11 to 13 s after the server was late** (5 s after the quiet link at the start), not at a place or
  after a distance.
- **One frame of about 83 ms** showed twice in some 50 runs (once on each build, at another time and place, no script and no
  first draw in it). Not traced, not caused by the run.
- **`pnpm perf:compare`**, main → branch, 60 s a scene: no regression past the thresholds (60 fps and no frame over 50 ms in
  all six scenes on both).

**In simulation.** `cargo test --release -p rb_game_room --test own_hero -- --nocapture`: a real `ZoneRoom` and
`ZoneClient`, 80 ms + 0-30 ms jitter each way, one 20 s straight leg on foot, scored after 5 s. A **leap** is how much
longer one drawn step was than its time asks.

| quiet | for ms | when | longest stand ms | longest leap (units) | corrections |
| --- | --- | --- | --- | --- | --- |
| the link | 250 | once, 3 s after the welcome | 199 → 0 | 0.02 → 0.02 | 0 → 0 |
| the link | 250 | once, after 9 s | 0 → 0 | 0.02 → 0.02 | 0 → 0 |
| the link | 250 | every 4 s | 0 → 0 | 0.02 → 0.02 | 0 → 0 |
| the link | 700 | once, 3 s after the welcome | 651 → 0 | 0.02 → 0.02 | 0 → 0 |
| the link | 700 | once, after 9 s | 0 → 0 | 0.02 → 0.02 | 0 → 0 |
| the link | 700 | every 4 s | 0 → 0 | 0.02 → 0.02 | 0 → 0 |
| the link | 1000 | once, 3 s after the welcome | 801 → 0 | 0.02 → 0.02 | 0 → 0 |
| the link | 1000 | once, after 9 s | 0 → 0 | 0.02 → 0.02 | 0 → 0 |
| the link | 1000 | every 4 s | 0 → 0 | 0.02 → 0.02 | 0 → 0 |
| the client's thread | 250 | once, 3 s after the welcome | 0 → 0 | 0.02 → 0.02 | 0 → 0 |
| the client's thread | 250 | once, after 9 s | 0 → 0 | 1.06 → 0.16 | 0 → 0 |
| the client's thread | 250 | every 4 s | 0 → 0 | 1.07 → 0.24 | 0 → 0 |
| the client's thread | 700 | once, 3 s after the welcome | 0 → 0 | 0.02 → 0.02 | 0 → 0 |
| the client's thread | 700 | once, after 9 s | 0 → 0 | 1.11 → 0.15 | 2 → 0 |
| the client's thread | 700 | every 4 s | 55 → 0 | 1.10 → 0.24 | 9 → 0 |
| the client's thread | 1000 | once, 3 s after the welcome | 0 → 0 | 0.02 → 0.02 | 0 → 0 |
| the client's thread | 1000 | once, after 9 s | 0 → 0 | 0.84 → 0.94 | 4 → 2 |
| the client's thread | 1000 | every 4 s | 52 → 52 | 1.15 → 0.74 | 10 → 4 |
| the server's thread | 250 | once, 3 s after the welcome | 0 → 0 | 0.02 → 0.02 | 0 → 0 |
| the server's thread | 250 | once, after 9 s | 198 → 0 | 0.02 → 0.02 | 0 → 0 |
| the server's thread | 250 | every 4 s | 652 → 0 | 0.02 → 0.02 | 0 → 0 |
| the server's thread | 700 | once, 3 s after the welcome | 198 → 0 | 0.02 → 0.01 | 0 → 0 |
| the server's thread | 700 | once, after 9 s | 650 → 0 | 0.02 → 0.02 | 0 → 0 |
| the server's thread | 700 | every 4 s | 151 → 49 | 11.08 → 0.02 | 1 → 0 |
| the server's thread | 1000 | once, 3 s after the welcome | 298 → 0 | 0.02 → 0.01 | 0 → 0 |
| the server's thread | 1000 | once, after 9 s | 797 → 0 | 0.02 → 0.02 | 0 → 0 |
| the server's thread | 1000 | every 4 s | 400 → 582 | 10.54 → 0.02 | 0 → 0 |

- A server that loses 1 s in every 4 still holds the hero: the clock runs 5 % slower, the server 25 %.

### Not covered

- A real phone: its GPU, its heat and its worker's speed. The page's throttle does not reach the worker.
- Whether the live server is late: `game_ticks_dropped_total` on the game node counts it.

## The mesh world on main: switch off, a Mac and WebKit (issue 338, 2026-12-03)

**Machine:** Mac mini (Apple M4, 16 GB, macOS 15.5), mains power, Chrome 157.0.8103.81 (ANGLE Metal) headed, Playwright's WebKit 27.2; other
agents' sessions open (load average 2 to 3). **No phone was measured, nor Safari itself** (its remote automation was not turned on).

### Switch off: the same as main

`main` at `3797f6f5` against the branch, production builds and one Chrome:

- **Requests:** no `props.bin`, `.glb` or mesh code is fetched at the title: 17 requests on both.
- **JS:** 2.9 kB gzip more is always loaded (596.2 → 599.1 kB): the switch and the renderer's hooks. The mesh passes (20.5 kB) are chunks of their own.
- **Shaders:** of 62 different sources the page compiles, 60 are `main`'s but for comments. The other two are the world program's: a define
  (`PROP_MESH 0`), branches it turns off, and one function moved.
- **Pictures:** 84 raymarched views (14 scenes, day and night, High and Low, 64 humanoids of every kit, hair, cloak and face, every creature): 1 pixel
  differs in all of them, and 1 pixel between two runs of `main`.
- **`pnpm perf:bench`**, 60 s a scene, twice. Every window of all four runs is 60 fps with no frame over 50 ms. The first pair
  (`main`, then the branch, each in its own folder) **flagged a regression**: Chrome's CPU in auto/field 16.7 → 27.3 % of a core, and 2 to 11 points more in all
  six windows. The second pair (the branch first, both in one folder) did not show it: -3.1 to +0.4 points, nothing flagged. The same commit gave 27.3
  and 15.0 %, so the first is put down to the run; its cause was not found.

| Second pair | Scene | frame p99 ms | GPU busy % | Chrome CPU % of a core |
| ----------- | ----- | ------------ | ---------- | ---------------------- |
| low | town | 18.97 → 18.63 | 44.3 → 43.1 | 25.0 → 22.5 |
| low | field | 18.51 → 18.29 | 49.9 → 49.1 | 16.2 → 16.6 |
| low | boss | 18.58 → 18.48 | 67.9 → 65.6 | 31.9 → 32.1 |
| auto | town | 18.63 → 18.60 | 90.2 → 92.3 | 15.3 → 13.4 |
| auto | field | 18.26 → 18.47 | 87.2 → 86.2 | 16.4 → 15.0 |
| auto | boss | 18.59 → 18.42 | 92.3 → 91.3 | 33.1 → 30.0 |

### Switch on: frame time on the M4

The scenes and method of the section below, ms a whole frame back to back, median of 8 rounds (6 at the phone sizes and in WebKit).

**The depth is no longer stored.** On a tiled GPU the world target's depth was written to memory each frame and never read. Discarding it took standing at
High from 3.13 to 2.31 ms in town and 3.31 to 2.42 ms in the dungeon (raymarched 2.67 and 2.49): before it, standing was 18 and 33 % dearer than today.

Chrome, 1600 x 900 at ratio 1:

| Place | Graphics | Standing: raymarched → meshes | | Running: raymarched → meshes | |
| --- | --- | ---: | ---: | ---: | ---: |
| town | High | 2.67 → 2.32 | -13 % | 8.10 → 6.08 | -25 % |
| forest | High | 3.33 → 2.63 | -21 % | 11.20 → 6.88 | -39 % |
| birches | High | 3.44 → 3.66 | +6 % | 12.52 → 9.67 | -23 % |
| dungeon | High | 2.49 → 2.40 | -4 % | 6.12 → 6.35 | +4 % |
| town | Low | 2.04 → 1.96 | -4 % | 4.20 → 3.63 | -14 % |
| forest | Low | 2.39 → 2.15 | -10 % | 5.67 → 4.48 | -21 % |
| birches | Low | 2.54 → 2.50 | -1 % | 5.99 → 5.36 | -11 % |
| dungeon | Low | 2.07 → 2.06 | -1 % | 3.98 → 4.12 | +4 % |

Chrome, a phone's size upright, 390 x 797 at ratio 3 (the canvas is capped at 2 at High and 1 at Low):

| Place | Graphics | Standing: raymarched → meshes | | Running: raymarched → meshes | |
| --- | --- | ---: | ---: | ---: | ---: |
| town | High | 1.89 → 1.91 | +1 % | 3.38 → 2.99 | -12 % |
| forest | High | 2.21 → 2.01 | -9 % | 4.58 → 3.63 | -21 % |
| birches | High | 7.79 → 7.65 | -2 % | 6.04 → 5.43 | -10 % |
| dungeon | High | 1.96 → 2.01 | +2 % | 3.18 → 3.26 | +3 % |
| town | Low | 0.76 → 0.75 | -2 % | 1.28 → 1.15 | -10 % |
| forest | Low | 0.86 → 0.80 | -7 % | 1.66 → 1.36 | -18 % |
| birches | Low | 1.28 → 1.21 | -5 % | 1.70 → 1.63 | -4 % |
| dungeon | Low | 0.78 → 0.78 | +1 % | 1.13 → 1.18 | +4 % |

Chrome, sideways, 844 x 390 at ratio 3:

| Place | Graphics | Standing: raymarched → meshes | | Running: raymarched → meshes | |
| --- | --- | ---: | ---: | ---: | ---: |
| town | High | 1.91 → 1.88 | -2 % | 3.69 → 3.32 | -10 % |
| forest | High | 2.31 → 2.13 | -8 % | 5.12 → 3.96 | -23 % |
| birches | High | 2.17 → 2.18 | +0 % | 5.36 → 4.71 | -12 % |
| dungeon | High | 1.89 → 1.96 | +4 % | 3.52 → 3.63 | +3 % |
| town | Low | 0.83 → 0.79 | -6 % | 1.40 → 1.26 | -10 % |
| forest | Low | 0.98 → 0.85 | -13 % | 1.83 → 1.46 | -20 % |
| birches | Low | 0.91 → 0.89 | -2 % | 2.01 → 1.88 | -7 % |
| dungeon | Low | 0.80 → 0.79 | -2 % | 1.38 → 1.34 | -3 % |

WebKit, 1280 x 720 at ratio 1:

| Place | Graphics | Standing: raymarched → meshes | | Running: raymarched → meshes | |
| --- | --- | ---: | ---: | ---: | ---: |
| town | High | 1.85 → 1.66 | -10 % | 5.40 → 4.08 | -24 % |
| forest | High | 2.34 → 1.86 | -21 % | 7.53 → 4.74 | -37 % |
| birches | High | 2.38 → 2.42 | +2 % | 8.46 → 6.66 | -21 % |
| dungeon | High | 1.76 → 1.73 | -2 % | 4.14 → 4.34 | +5 % |
| town | Low | 1.45 → 1.37 | -6 % | 2.83 → 2.58 | -9 % |
| forest | Low | 1.71 → 1.52 | -11 % | 3.88 → 3.16 | -19 % |
| birches | Low | 1.74 → 1.77 | +2 % | 4.12 → 3.78 | -8 % |
| dungeon | Low | 1.49 → 1.47 | -1 % | 2.77 → 2.90 | +5 % |

**Misses:** a dungeon gains nothing and costs 3 to 5 % more when running in most rows; standing in the birches at High costs 6 %. At a
phone's size the gain is 4 to 23 % when running outdoors, less than on a large screen. Upright at High in the birches neither world held its frames (too many dirty tiles).

**Cold start** (5 runs, a new profile and salted shaders each, ms to the first frame on the screen, median): High 443 raymarched, 446 meshes; Low 435 and
449. No difference on a Mac.

### Switch on: in the game

`E2E_WEB=build pnpm e2e mesh-world` (12 zone changes, then Graphics Auto; debug servers), all passed:

| Browser, screen | GL memory, laps 1 to 4 | Auto settles at | Steps in play after it |
| --- | --- | --- | --- |
| Chrome 1280 x 720 (vite dev) | 47.4 MB, level | 0.95 after 7.9 s | 0 |
| Chrome 1280 x 720, raymarched | 37.4 MB, level | 0.95 after 7.7 s | 0 |
| WebKit 1280 x 720 | 47.4 MB, level | 0.90 after 6.3 s | 0 |
| WebKit 1280 x 720, raymarched | 37.4 MB, level | 0.80 after 2.9 s | 0 |
| Chrome 844 x 390 at 3 | 23.5 MB, level | 0.80 after 6.3 s | 0 |
| WebKit 390 x 797 at 3 | 22.7 MB, level | 0.80 after 6.4 s | 0 |
| WebKit 844 x 390 at 3 | 23.5 MB, level | 0.80 after 6.3 s | 0 |

The memory is what the page asked of WebGL (textures, renderbuffers, buffers), not the process' own; the object counts are level too. 60 frames a second at Low, standing and
running, in each WebKit run and the Chrome phone run. Auto resizes the world targets 2 to 5 times in the 8 s it settles, as it does with the raymarched world.

**A trap:** a headed WebKit window falls to 30 frames a second after about 40 s, with either world (they were switched in turn in one page), and Auto then steps down to 0.45.
Headless it stays at 60. The numbers above are headless for WebKit.

### WebKit: programs, pictures, failures

- Every program compiles and links, no GL error in 14 scenes, day and night, High and Low. The 112 pictures (both worlds) equal Chrome's: 28 pixels differ, by 1 of 255.
- On the production build in WebKit and Chrome: a missing `props.bin`, a broken one, a shader that does not compile, no `DecompressionStream` (iOS before 16.4) and a file 12 s late each end in the
  raymarched world. A lost context shows the notice with Reload.

### What the shaders ask of a phone (read and counted, not run)

| | Used at most by a mesh program | WebGL2 guarantees |
| --- | ---: | ---: |
| Texture units, fragment | 4 | 16 |
| Texture units, vertex | 1 | 16 |
| Varyings (vectors) | 7 | 15 |
| Uniform vectors in a program | 79 | 224 fragment, 256 vertex |
| Attributes | 5 | 16 |
| Draw buffers | 4 | 4 |

- **Precision:** no `mediump` or `lowp` in any shader; every one starts with `highp` for float, int and `sampler2D`. So nothing is worked out in 16 bits on a phone.
- **Formats:** the mesh path adds `DEPTH_COMPONENT32F` textures read with NEAREST and a `DEPTH_COMPONENT24` renderbuffer, both guaranteed. Its colour targets are the raymarched world's.
- **Where a phone may still differ:** the four colour targets are 48 bytes a pixel, so an Adreno or Mali splits the picture into more tiles, and geometry (which the raymarched world
  does not have) is worked through for each; the ground writes its own depth, so no GPU can skip hidden ground; the props' depth draw and colour draw must give the same depth
  (`invariant gl_Position` asks for it), or props flicker; a second depth buffer and shadow maps take 8 MB more at Low, 32 MB at High.

## Graphics Low of the mesh world on main: a Mac and WebKit (issue 338, 2026-12-03)

The low pencil (the section below) brought to `main` with the mesh world's switch off, measured as the section above was.
**Machine:** Mac mini (Apple M4, 16 GB, macOS 15.5), Chrome (ANGLE Metal) headed, Playwright's WebKit headless; load average 2 from other
agents' sessions. **No phone was measured, nor Safari itself.**

### Switch off: the same as main

`main` at `d80fe9a4` against the branch:

- **Production builds at the title:** the same 17 requests, 55 programs and textures; no noise texture and no low program is made. JS always
  loaded: 514.5 → 515.9 kB gzip (**+1.4 kB**, at the title; the language and other later chunks are not in it).
- **Shaders:** of 60 different sources after the preprocessor, 58 are the same text. The two final passes multiply one channel by 1.0 (twice), which changes nothing.
- **Pictures** (dev server, Chrome): 72 raymarched views at High and Low, day and night (14 places, 64 humanoids, every creature and pet): **0 pixels differ**.
- **Frame times:** the raymarched frames of the tables below are those of the section above within 5 % (town, High 2.67 and 8.10 ms then and now; Low 2.04 and 4.20 → 2.00 and 4.19).
- **`pnpm perf:bench`**, production web builds, 60 s a scene, run as main, branch, branch, main. Every window of all four is 60 fps with no frame over 50 ms. The first pair
  **flagged auto/field** (GPU busy 72.3 → 91.8 %, 2.1 → 3.8 W); the second flagged nothing (84.9 → 85.9 %, 3.06 → 3.12 W). `main`'s own two runs are flagged against each
  other by the same limits (72.3 and 84.9 %), at the same render scale (0.70), so the first run of `main` is the odd one.

| Second pair | Scene | frame p99 ms | GPU busy % | Chrome CPU % of a core |
| --- | --- | ---: | ---: | ---: |
| low | town | 18.63 → 18.71 | 46.6 → 44.6 | 22.0 → 22.7 |
| low | field | 18.44 → 18.84 | 51.5 → 51.2 | 19.6 → 24.6 |
| low | boss | 18.50 → 18.49 | 74.4 → 73.4 | 40.8 → 38.4 |
| auto | town | 18.31 → 18.58 | 93.7 → 93.6 | 18.1 → 23.4 |
| auto | field | 18.53 → 18.67 | 84.9 → 85.9 | 19.6 → 23.9 |
| auto | boss | 18.52 → 18.58 | 86.7 → 87.8 | 39.6 → 37.9 |

Chrome's CPU moved by up to 5 points either way between runs (low/field: 20.6 → 16.8 in the first pair, 19.6 → 24.6 in the second).

### Switch on: frame time on the M4

ms a whole frame, raymarched → meshes, median of 6 rounds (High at 1600 x 900: 8). **Low is faster than the raymarched Low in every place, at every size, in both browsers.**

Low, Chrome:

| Place | 1600 x 900, standing | 1600 x 900, running | 390 x 797 at 3, standing | 390 x 797 at 3, running | 844 x 390 at 3, standing | 844 x 390 at 3, running |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| town | 2.00 → 1.73 (-14 %) | 4.19 → 2.91 (-31 %) | 0.77 → 0.70 (-9 %) | 1.25 → 0.95 (-24 %) | 0.83 → 0.69 (-17 %) | 1.38 → 1.05 (-24 %) |
| houses | 2.04 → 1.70 (-17 %) | 4.55 → 2.95 (-35 %) | 0.96 → 0.86 (-10 %) | 1.35 → 0.98 (-27 %) | 0.76 → 0.66 (-13 %) | 1.55 → 1.14 (-26 %) |
| field | 1.85 → 1.63 (-12 %) | 3.91 → 3.00 (-23 %) | 0.88 → 0.80 (-9 %) | 1.07 → 0.93 (-13 %) | 0.83 → 0.73 (-11 %) | 1.34 → 1.14 (-15 %) |
| forest | 2.40 → 1.74 (-27 %) | 5.70 → 3.06 (-46 %) | 0.87 → 0.70 (-20 %) | 1.70 → 1.08 (-37 %) | 1.01 → 0.76 (-25 %) | 1.85 → 1.11 (-40 %) |
| pines | 2.32 → 1.78 (-23 %) | 5.78 → 3.40 (-41 %) | 1.01 → 0.83 (-18 %) | 1.62 → 1.05 (-36 %) | 0.92 → 0.72 (-21 %) | 1.91 → 1.32 (-31 %) |
| birches | 2.50 → 2.02 (-19 %) | 6.01 → 3.64 (-39 %) | 1.25 → 1.08 (-14 %) | 1.71 → 1.24 (-27 %) | 0.89 → 0.72 (-19 %) | 1.99 → 1.41 (-29 %) |
| marsh | 2.44 → 1.74 (-29 %) | 6.21 → 3.41 (-45 %) | 1.16 → 0.93 (-20 %) | 1.71 → 1.08 (-37 %) | 0.93 → 0.67 (-28 %) | 2.06 → 1.34 (-35 %) |
| shore | 2.22 → 1.81 (-18 %) | 4.95 → 3.44 (-31 %) | 0.80 → 0.69 (-14 %) | 1.39 → 1.17 (-16 %) | 1.02 → 0.90 (-12 %) | 1.69 → 1.28 (-24 %) |
| farm | 2.31 → 1.92 (-17 %) | 5.01 → 3.30 (-34 %) | 0.85 → 0.74 (-13 %) | 1.29 → 0.93 (-27 %) | 0.88 → 0.73 (-18 %) | 1.69 → 1.21 (-28 %) |
| camp | 2.21 → 1.82 (-18 %) | 4.29 → 2.98 (-31 %) | 1.11 → 0.99 (-11 %) | 1.28 → 0.98 (-23 %) | 0.79 → 0.66 (-16 %) | 1.47 → 1.08 (-26 %) |
| delve | 2.03 → 1.58 (-22 %) | 5.26 → 3.29 (-38 %) | 0.96 → 0.86 (-10 %) | 1.39 → 0.94 (-32 %) | 0.89 → 0.77 (-14 %) | 1.67 → 1.21 (-28 %) |
| beacon | 2.16 → 1.92 (-11 %) | 4.33 → 3.32 (-23 %) | 0.89 → 0.81 (-9 %) | 1.13 → 0.97 (-14 %) | 0.82 → 0.74 (-10 %) | 1.50 → 1.25 (-16 %) |
| boss | 3.99 → 3.59 (-10 %) | 5.68 → 4.08 (-28 %) | 1.22 → 1.09 (-10 %) | 1.76 → 1.42 (-19 %) | 1.16 → 1.02 (-12 %) | 1.61 → 1.21 (-25 %) |
| dungeon | 2.07 → 1.80 (-13 %) | 3.99 → 3.00 (-25 %) | 0.76 → 0.69 (-9 %) | 1.13 → 0.91 (-19 %) | 0.81 → 0.69 (-15 %) | 1.31 → 1.05 (-20 %) |

Low, WebKit:

| Place | 1280 x 720, standing | 1280 x 720, running | 390 x 797 at 3, standing | 390 x 797 at 3, running | 844 x 390 at 3, standing | 844 x 390 at 3, running |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| town | 1.42 → 1.20 (-15 %) | 2.79 → 1.94 (-31 %) | 0.73 → 0.67 (-9 %) | 1.21 → 0.86 (-29 %) | 0.79 → 0.67 (-16 %) | 1.33 → 0.96 (-28 %) |
| forest | 1.67 → 1.25 (-25 %) | 3.86 → 2.07 (-46 %) | 0.83 → 0.67 (-20 %) | 1.59 → 1.01 (-37 %) | 0.94 → 0.68 (-28 %) | 1.80 → 1.05 (-42 %) |
| birches | 1.68 → 1.40 (-17 %) | 4.07 → 2.64 (-35 %) | 1.21 → 1.04 (-14 %) | 1.63 → 1.12 (-31 %) | 0.86 → 0.70 (-19 %) | 1.93 → 1.31 (-32 %) |
| dungeon | 1.42 → 1.24 (-13 %) | 2.69 → 2.00 (-26 %) | 0.74 → 0.67 (-10 %) | 1.09 → 0.83 (-24 %) | 0.76 → 0.64 (-16 %) | 1.26 → 0.96 (-24 %) |

High, Chrome, is what it was in the section above, within 3 %: its small losses (a dungeon, standing in the birches) are still there:

| Place | 1600 x 900, standing | 1600 x 900, running | 390 x 797 at 3, standing | 390 x 797 at 3, running | 844 x 390 at 3, standing | 844 x 390 at 3, running |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| town | 2.67 → 2.31 (-13 %) | 8.10 → 6.08 (-25 %) | 1.89 → 1.91 (+1 %) | 3.39 → 2.94 (-13 %) | 1.91 → 1.84 (-4 %) | 3.70 → 3.26 (-12 %) |
| forest | 3.33 → 2.63 (-21 %) | 11.22 → 6.85 (-39 %) | 2.19 → 2.00 (-9 %) | 4.59 → 3.62 (-21 %) | 2.30 → 2.13 (-7 %) | 5.08 → 3.95 (-22 %) |
| birches | 3.43 → 3.64 (+6 %) | 12.52 → 9.63 (-23 %) | 7.82 → 7.66 (-2 %) | 6.04 → 5.42 (-10 %) | 2.17 → 2.18 (+0 %) | 5.33 → 4.67 (-12 %) |
| dungeon | 2.48 → 2.41 (-3 %) | 6.12 → 6.34 (+4 %) | 1.95 → 1.99 (+2 %) | 3.18 → 3.25 (+2 %) | 1.89 → 1.93 (+2 %) | 3.53 → 3.62 (+3 %) |

High in WebKit at 1280 x 720: -21 to +3 % standing, -37 to +4 % running, as before.

### WebKit and the game

- Every program compiles, no GL error. 144 pictures (both worlds, High and Low, day and night, figures too) equal Chrome's: 25 pixels differ, by 1 of 255.
- `pnpm e2e mesh-world`, 12 zone changes at Low: the GL objects and their bytes are level from lap 1 to 4 in WebKit (390x797 and 844x390 at 3) and Chrome (1280 x 720). At
  844x390 the mesh world holds 85.0 MB, the raymarched one 78.2 MB. (The flow now counts `texStorage2D` too, so its totals are higher than in the section above.)
- `pnpm e2e zone-change` on a production web build, switch off and on: enters, 6 zone changes, no frame over 50 ms in either.
- A missing, broken or 12 s late `props.bin`, no `DecompressionStream`, and each of the five low programs failing to compile end in the raymarched world, in both browsers. A lost context shows the notice.
  **This was broken for the two final programs:** one that did not compile left the loading screen up for good. Fixed here.
- `world-bench --seams=1`: 0 rows, but 2 in the birches at 390x797, the same on `main`; not looked into.

### What the low form asks of a phone (read and counted, not run)

| | Used at most | WebGL2 guarantees |
| --- | ---: | ---: |
| Uniform vectors, vertex: the ground (`uPatch` is 64 of them) | 71 active, 82 declared | 256 |
| the same, the shadow map's ground | 71 active, 86 declared | 256 |
| the same, the props (`uInst` is 32) | 44 active, 55 declared | 256 |
| Uniform vectors, a whole program (both stages) | 143 | 224 in a fragment shader alone |
| Texture units, fragment / vertex | 9 / 1 | 16 / 16 |

- **`RGBA32F` read in the vertex shader** (`uProps`, 128 x 64): `texelFetch` with NEAREST is plain WebGL2, no extension; its 4096 numbers fit the 16 bits an instance has. The ground's heights are a filtered `RGBA16F` texture, also plain WebGL2, as before.
- **Targets:** `RG32F` needs `EXT_color_buffer_float`, as the raymarched world's two `RGBA32F` targets do. Where it is missing both fall back to 16-bit floats (`RG16F`, `RGBA16F`, with
  `EXT_color_buffer_half_float`); with neither, the game refuses to start, with either world. With the extension hidden, the mesh Low draws without a GL error in both browsers, but the strokes' place is then in
  16 bits, which draws dotted bands on sand and sea.
- **16 bits:** only the noise texture's fetch is `mediump`. Its values are 8-bit, and a filtered one is rounded by at most 1/2048; what is worked out from them goes into `highp` variables. The coordinates are `highp`.

## Graphics Low on the mesh world (issue 338, 2026-12-03)

The mesh world at Graphics Low, before and after the low pencil
([decisions](decisions.md#graphics-low-on-the-mesh-world-the-low-pencil-and-no-vertex-uploads-issue-338-2026-12-03)), against the raymarched Low.
**Machine:** GEEKOM, Ryzen 9 8945HS, Radeon 780M, Windows 11, Chrome 158 headed, ANGLE D3D11. **No phone was measured**, nor a Mac or WebKit with this change.
**Method:** `apps/web/tools/world-bench.mjs --time=4 --modes=stand,run --graphics=low`: ms a whole frame, back to back, median of 4 rounds of 120 frames, the
paths in turn in one page. "Before" is `mesh-338-base` at #379 with the same tool, "now" is this change on the base with #381. The percentages are against the raymarched
frames of the same run.

### A desktop: 1600 x 900, the world at 880 x 495

| Place | Standing: raymarched | meshes before | meshes now | Running: raymarched | meshes before | meshes now |
|---|---:|---:|---:|---:|---:|---:|
| town | 2.37 | 2.60 (+6 %) | 1.89 (-20 %) | 4.87 | 4.37 (-11 %) | 2.92 (-40 %) |
| houses | 2.36 | 2.44 (+6 %) | 1.78 (-24 %) | 5.17 | 4.67 (-13 %) | 2.92 (-44 %) |
| field | 2.13 | 2.39 (+8 %) | 1.76 (-17 %) | 4.68 | 4.31 (-9 %) | 2.90 (-38 %) |
| forest | 2.51 | 2.80 (+9 %) | 1.98 (-21 %) | 5.46 | 4.63 (-16 %) | 2.94 (-46 %) |
| pines | 2.36 | 2.73 (+12 %) | 1.88 (-20 %) | 5.62 | 5.13 (-10 %) | 3.31 (-41 %) |
| birches | 2.73 | 3.36 (+22 %) | 2.20 (-19 %) | 6.22 | 5.62 (-10 %) | 3.59 (-42 %) |
| marsh | 2.66 | 2.78 (-0 %) | 1.90 (-29 %) | 6.46 | 5.20 (-21 %) | 3.39 (-48 %) |
| shore | 2.44 | 2.52 (+1 %) | 1.96 (-20 %) | 5.41 | 4.71 (-12 %) | 3.34 (-38 %) |
| farm | 2.60 | 2.73 (+5 %) | 2.07 (-20 %) | 5.54 | 4.70 (-14 %) | 3.19 (-42 %) |
| camp | 2.66 | 2.71 (+5 %) | 2.01 (-24 %) | 4.96 | 4.39 (-11 %) | 2.89 (-42 %) |
| delve | 2.24 | 2.48 (+8 %) | 1.74 (-22 %) | 5.68 | 5.12 (-9 %) | 3.26 (-43 %) |
| beacon | 2.41 | 2.66 (+10 %) | 1.98 (-18 %) | 5.34 | 5.25 (-1 %) | 3.31 (-38 %) |
| boss | 3.97 | 4.36 (+10 %) | 3.57 (-10 %) | 5.71 | 5.11 (-10 %) | 3.78 (-34 %) |
| dungeon | 2.29 | 2.58 (+13 %) | 1.96 (-15 %) | 4.22 | 4.26 (+4 %) | 3.01 (-29 %) |

### A phone's size: 844 x 390 at ratio 3, the world at 464 x 215 (`--size=844x390 --dpr=3`)

| Place | Standing: raymarched | meshes before | meshes now | Running: raymarched | meshes before | meshes now |
|---|---:|---:|---:|---:|---:|---:|
| town | 1.29 | 1.63 (+30 %) | 1.02 (-20 %) | 1.79 | 2.08 (+15 %) | 1.26 (-29 %) |
| houses | 1.12 | 1.41 (+25 %) | 0.91 (-19 %) | 1.99 | 2.27 (+14 %) | 1.31 (-34 %) |
| field | 1.19 | 1.50 (+22 %) | 1.04 (-12 %) | 1.79 | 2.16 (+20 %) | 1.28 (-28 %) |
| forest | 1.28 | 1.76 (+37 %) | 1.03 (-20 %) | 2.04 | 2.15 (+5 %) | 1.27 (-38 %) |
| pines | 1.27 | 1.77 (+35 %) | 1.03 (-19 %) | 2.15 | 2.54 (+17 %) | 1.41 (-34 %) |
| birches | 1.27 | 2.10 (+66 %) | 1.06 (-16 %) | 2.34 | 3.20 (+36 %) | 1.52 (-35 %) |
| marsh | 1.39 | 1.79 (+40 %) | 0.95 (-31 %) | 2.37 | 2.74 (+15 %) | 1.45 (-39 %) |
| shore | 1.33 | 1.49 (+16 %) | 1.09 (-17 %) | 1.95 | 2.16 (+12 %) | 1.35 (-31 %) |
| farm | 1.21 | 1.52 (+20 %) | 1.00 (-17 %) | 2.04 | 2.35 (+13 %) | 1.36 (-33 %) |
| camp | 1.22 | 1.55 (+26 %) | 0.99 (-19 %) | 1.91 | 2.34 (+16 %) | 1.29 (-32 %) |
| delve | 1.27 | 1.76 (+38 %) | 1.07 (-16 %) | 2.10 | 2.73 (+29 %) | 1.40 (-33 %) |
| beacon | 1.23 | 1.58 (+28 %) | 1.05 (-15 %) | 2.01 | 2.85 (+42 %) | 1.41 (-30 %) |
| boss | 1.25 | 1.60 (+29 %) | 1.08 (-14 %) | 1.80 | 2.14 (+18 %) | 1.21 (-33 %) |
| dungeon | 1.16 | 1.65 (+39 %) | 1.03 (-11 %) | 1.59 | 1.97 (+23 %) | 1.25 (-21 %) |

The goal was never slower than raymarched Low in any place. The smallest gain is 10 % standing and 21 % running. A
phone's GPU does not scale like this one: its frames are tens of times longer, and its memory is slower, so read the small size
as "the fixed costs are gone", not as a phone's time.

### Where Low's time goes

GPU timer queries round each program (they cost a little themselves), ms a frame, 1600 x 900:

| Pass (ms) | town, running: before | now | birches, running: before | now | dungeon, running: before | now | dungeon, standing: before | now |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| the strokes and paper (`final`, `final:paper`) | 1.05 | 0.63 | 1.34 | 0.72 | 1.25 | 0.73 | 0.23 | 0.11 |
| ground | 0.75 | 0.51 | 1.49 | 0.99 | 0.78 | 0.52 | 0.17 | 0.12 |
| sky and sea | 0.33 | 0.06 | 0.39 | 0.05 | 0.33 | 0.05 | 0.24 | 0.04 |
| props, depth and colour | 0.27 | 0.15 | 0.60 | 0.36 | under 0.02 | under 0.02 | under 0.02 | under 0.02 |
| ink lines | 0.12 | 0.07 | 0.15 | 0.08 | 0.13 | 0.06 | 0.03 | 0.02 |
| figures (not touched) | 0.73 | 0.71 | 1.00 | 0.97 | 1.05 | 1.03 | 0.89 | 0.87 |
| composite of a held frame | – | – | – | – | – | – | 0.33 | 0.26 |
| all passes | 3.29 | 2.13 | 4.98 | 3.20 | 3.58 | 2.43 | 1.94 | 1.45 |

Parts taken out of the shaders, running, before this change (birches, of 1.46 ms in the final pass and 1.63 in the ground):

| Part | ms |
|---|---:|
| the strokes: three lays of pencil noise a pixel | 0.83 |
| the paper's grain, the tufts, the ink's wobble | 0.2 or less each |
| the ground's own drawing (patches, pavers, flowers) | 0.5 |
| the walk from the mesh to the ground's surface | 0.4 |
| the figures' shadow loops | 0.4 |
| the shadow map's 13 taps | 0.3 |
| the clouds' shadow | 0.3 |

The parts overlap and a run moves by about 0.1 ms, so they do not add up. Filling the vertex buffers was the one part no pass showed: it
was paid in the first draw after it, whichever that was (0.35 ms, and 0.8 ms in the birches at the phone's size).

### The rest

| | Raymarched Low | Mesh Low now |
|---|---:|---:|
| cold start to the first frame on the screen (`--cold=5`, median) | 9.6 s | 7.7 s |
| JS inside `render()` at 60 frames a second, median, town / birches / dungeon, standing | 0.40 / 0.42 / 0.38 ms | 0.52 / 0.54 / 0.45 ms |
| the same, running | 0.40 / 0.32 / 0.34 ms | 0.39 / 0.63 / 0.44 ms |
| a pixel's change from frame to frame, running, of 255 (`--strip`), town / forest / birches / dungeon | 22.7 / 26.0 / 26.9 / 29.5 | 22.7 / 26.3 / 27.4 / 29.6 |

The last row is the shimmer: strokes that swim would raise it. A frame in which a quarter of the shadow map is rebuilt costs 0.2 to 0.6 ms more than its neighbours.

**High** gains from the uploads alone: standing 15 to 29 % under the raymarched frame (before: 15 % under to 1 % over), running 19 to 51 % (before: 11 to 46 %). Its
pictures are byte for byte the same in all 14 places, by day and by night.

### Picture

`docs/playtest/runs/mesh-low/`: raymarched | meshes before | meshes now, by day and night, at 1600 x 900 and at the phone's size as its screen shows it, and a strip of a run. What changed at
Low: the patches, curls and berries on leaves, and the streaks on bark and stone, are in other places, as their 3D noise is another one. The strokes, their angle, the paper and the outlines are the same.

## The mesh world as a production path (issue 338, 2026-12-03)

The mesh terrain with the mesh props behind one switch, off by default
([decisions](decisions.md#the-mesh-world-is-one-production-switch-off-by-default-issue-338-p4-2026-12-03)), against the raymarched world.
**Machine:** GEEKOM, Ryzen 9 8945HS, Radeon 780M, Windows 11, Chrome 158 headed, ANGLE D3D11, 1600 x 900 at ratio 1. Nothing
else was measured: not the M4, a phone or Graphics Auto. **Method:** `apps/web/tools/world-bench.mjs`. The numbers in this section
were taken before one last change of two lines to the props' shading (a side turned from the sun); the pictures and the compare after it.

### Frame time (`--time=6`, ms a whole frame, back to back, median of 6 rounds of 120 frames, the paths in turn in one page)

Standing is as in play: held frames, which redraw about a quarter of the world. Running is 5.4 m/s, every frame whole. "Birches" is the densest
forest found (about 200 props in view). The largest spread of a path's rounds was 0.5 ms (birches running at Low 1.6).

| Place   | Graphics | Standing: raymarched | meshes |  diff | Running: raymarched | meshes |   diff |
| ------- | -------- | -------------------: | -----: | ----: | ------------------: | -----: | -----: |
| town    | High     |                 3.32 |   2.95 | -11 % |               10.15 |   6.78 |  -33 % |
| forest  | High     |                 3.89 |   3.29 | -15 % |               12.09 |   6.47 |  -46 % |
| birches | High     |                 4.12 |   3.95 |  -4 % |               14.83 |   8.99 |  -39 % |
| dungeon | High     |                 3.19 |   3.21 |  +1 % |                7.13 |   6.33 |  -11 % |
| town    | Low      |                 2.32 |   2.53 |  +9 % |                4.92 |   4.28 |  -13 % |
| forest  | Low      |                 2.55 |   2.79 |  +9 % |                5.41 |   4.42 |  -18 % |
| birches | Low      |                 2.67 |   3.18 | +19 % |                6.39 |   5.65 |  -12 % |
| dungeon | Low      |                 2.30 |   2.60 | +13 % |                4.27 |   4.31 |   +1 % |

**A miss: standing still at Low costs 0.2 to 0.5 ms more** (of 16.7 ms), the price of the geometry where the march had only
a sixth of a small picture to do. A dungeon at Low gains nothing.

The GPU's clock follows the load, so compare only within a row.

### JS time and allocation

CPU ms inside `render()` at 60 frames a second, High, median (p95):

| Place   | Standing: raymarched |      meshes | Running: raymarched |      meshes |
| ------- | -------------------: | ----------: | ------------------: | ----------: |
| town    |          0.41 (1.00) | 0.54 (1.19) |         0.41 (0.67) | 0.49 (1.08) |
| birches |          0.43 (0.83) | 0.67 (1.43) |         0.26 (0.53) | 0.60 (1.18) |
| dungeon |          0.41 (0.82) | 0.47 (1.11) |         0.35 (0.72) | 0.41 (0.85) |

V8's sampled allocations over 400 frames in the birches at Low: 1.6 to 1.7 kB a frame on the mesh path, 3.6 to 5.1 kB on the raymarched one. All of
it is boxed numbers from code not optimized yet; no arrays or objects are made in a frame.

### Cold start (`--cold=5`, a new browser profile a run, every shader salted; ms from the view's making, median, range)

| Graphics | Path       | Programs linked | First frame | First frame on the screen |
| -------- | ---------- | --------------: | ----------: | ------------------------: |
| High     | raymarched |            3417 |        6108 |      9511 (9455 to 9613) |
| High     | meshes     |            3112 |        5946 |      9138 (8655 to 9426) |
| Low      | raymarched |            3434 |        6057 |      9459 (9411 to 9962) |
| Low      | meshes     |            3107 |        5589 |      8690 (8660 to 8754) |

The mesh path is 0.4 to 0.8 s sooner, and no run of it was slower than the raymarched median. An earlier batch of three runs with other work on the
machine was mixed (the meshes up to 3 s later), so run this on a quiet one. Of the first frame, one at a time: `mesh:ground` 0.54 s, `mesh:sky` 0.18 s, `props:map` 1.92 s (nearly all of it
the 34 kinds' materials), against `world:high:shade` 3.1 to 3.5 s; the first humanoid's 3 s is in both.

**Late meshes:** with `props.bin` held back for 12 s the raymarched world drew first; the off-screen draw took 3.3 s behind the zone's screen,
and the next frame 17 ms. A missing file, a broken one and a shader that does not compile each ended in the raymarched world.

### Download

Only with the switch on: `props.bin` 393 kB (already deflated) and two chunks of code, 56 kB (20 kB gzip). Graphics memory: the sun's shadow map is two textures,
32 MB at High and 8 MB at Low. With the switch off nothing of it is fetched.

### In the real game (local stack, release servers, headed)

`pnpm e2e zone-change` with `E2E_MESHWORLD=1` and `0`: both pass. Six zone changes took 58 ms to 1.9 s with the meshes and
60 ms to 1.8 s without. No program of the world was first drawn in play, and no frame passed 50 ms in the 15 s spent in each zone.
`pnpm perf:bench` (1440 x 900, 20 s a scene, not the usual 60), raymarched to meshes: every window 60 fps, no
regression past the thresholds.

| Graphics | Scene | frame p99 ms  | GPU busy % | Chrome CPU % of a core |
| -------- | ----- | ------------- | ---------- | ---------------------- |
| low      | town  | 17.49 → 18.04 | 71 → 54    | 40 → 46                |
| low      | field | 17.65 → 18.18 | 70 → 60    | 36 → 43                |
| low      | boss  | 18.25 → 17.95 | 71 → 70    | 57 → 61                |
| high     | town  | 17.50 → 17.72 | 71 → 71    | 33 → 35                |
| high     | field | 17.83 → 17.63 | 71 → 71    | 37 → 39                |
| high     | boss  | 20.23 → 18.12 | 80 → 71    | 59 → 60                |

The GPU lowers its clock until it is about 70 % busy, so an equal share can hide a gain. Chrome's CPU goes up by 2 to 7 % of a core: more draw calls.

### Picture

Old | new at day and night, High and Low: `docs/playtest/runs/mesh-world/`. `pnpm compare:mesh --only=view --path=terrain` (SwiftShader, 5/5 pass),
terrain and props against the raymarched picture, with P4b's numbers before this change:

| View    | SSIM before |   now | FLIP before |   now | ΔE before |  now |
| ------- | ----------: | ----: | ----------: | ----: | --------: | ---: |
| town    |       0.968 | 0.983 |       0.022 | 0.015 |      0.26 | 0.13 |
| field   |       0.981 | 0.990 |       0.014 | 0.010 |      0.09 | 0.05 |
| boss    |       0.962 | 0.982 |       0.025 | 0.016 |      0.58 | 0.25 |
| crowd   |       0.967 | 0.984 |       0.023 | 0.014 |      0.31 | 0.15 |
| dungeon |       0.970 | 0.976 |       0.019 | 0.016 |      0.33 | 0.35 |

The full `--only=props` run crashed its tab after 10 of 20 cases on Windows (SwiftShader, about 320 s in). A run of 11 of them finished; the
view itself does not leak (48 changes of path, the same count of GL objects and the same heap).

**What still differs:**

- A prop's shape is the nearest of three baked seeds, so a tree's or a rock's outline is a little another one.
- A house and the windmill's sails are whole. The march cuts a prop off at its 4 m cell.
- The ground reaches the horizon. The march runs out of steps on a long slope and leaves blank paper, more so at Low.
- Shadow edges are the map's: 12 cm a texel at High, 24 cm at Low. A shaded side of foliage seen from very near is a little mottled at Low.
- The shadows of the sails, flames and swaying crowns stand still.

## The own hero: rolls and running (2026-12-02)

The owner: the roll on Space rubber-bands, worse the more it is pressed, and running fast stutters. Causes and fixes:
[decisions.md](decisions.md) "The own hero does not stutter". Every cell is **before → after** (`main` at `6bbca569` →
the branch).

**In the browser.** `E2E_RELEASE=1 pnpm e2e own-hero` (optimized servers, vite dev page; `OWN_STRICT=0` on `main`, which
got the flow and the `lag` fault for the run): geekom (Windows 11), headless Chrome, 62 frames/s, a level 30 hero on a
rare mount (7.3 to 8.5 units/s, its gear is rolled), 15 s a scene, Space every ~150 ms when mashed. `lag` adds the round
trip and up to a quarter of it as jitter each way. **Backwards** is how far the drawn hero, read each frame, went against
its run or roll; an **uneven** frame of a straight run moved it a third more or less than the frame's time.

| round trip | scene | corrections / 10 s | backwards / 10 s (units) | largest in a frame | uneven frames |
| --- | --- | --- | --- | --- | --- |
| local link | running back and forth | 0.7 → 0 | 0 → 0 | 0 → 0 | 16.8 → 0 % |
| local link | running in a circle | 2.6 → 0 | 0 → 0 | 0 → 0 |  |
| local link | standing, mashing Space | 60.2 → 0 | 47.8 → 0 | 0.34 → 0 |  |
| local link | running, mashing Space | 63.5 → 0 | 0 → 0 | 0 → 0 |  |
| +20 ms (~30) | running back and forth | 0 → 0 | 0 → 0 | 0 → 0 | 15.6 → 1.2 % |
| +20 ms (~30) | running in a circle | 1.3 → 0 | 0 → 0 | 0 → 0 |  |
| +20 ms (~30) | standing, mashing Space | 60.1 → 0 | 54.9 → 0 | 0.55 → 0 |  |
| +20 ms (~30) | running, mashing Space | 60.3 → 0 | 0.7 → 0 | 0.08 → 0 |  |
| +100 ms (~125) | running back and forth | 0 → 0 | 0 → 0 | 0 → 0 | 7.8 → 0.3 % |
| +100 ms (~125) | running in a circle | 0 → 0 | 0 → 0 | 0 → 0 |  |
| +100 ms (~125) | standing, mashing Space | 39.2 → 0 | 115.3 → 0 | 2.53 → 0 |  |
| +100 ms (~125) | running, mashing Space | 38.3 → 0 | 17.3 → 0 | 0.38 → 0 |  |

- **No correction is left in any scene**, and no drawn frame goes backwards.
- The uneven frames have no correction behind them: the page drew a tick before the worker had published it.

**In simulation.** `OWN_HERO_SECONDS=60 cargo test --release -p rb_game_room --test own_hero -- --nocapture`
(deterministic, does not depend on the machine): a real `ZoneRoom` and `ZoneClient`, each message 0, 80 or 150 ms (round
trip) plus uniform jitter each way, in order; "lossy" holds the stream 200 ms every 5 s on average; "60 Hz timer" is a
client whose thread only wakes 60 times a second. 60 s after 5 s of warm-up.

| round trip + jitter | play | ticks without their input | presses refused | corrections / 10 s | largest error | backwards / 10 s |
| --- | --- | --- | --- | --- | --- | --- |
| 0 ms, 60 Hz timer | running back and forth | 441 → 53 | 0 → 0 | 12.0 → 0.5 | 0.55 → 0.55 | 7.03 → 0.00 |
| 0 ms, 60 Hz timer | running in a circle | 443 → 53 | 0 → 0 | 26.2 → 0.8 | 0.55 → 0.24 | 9.98 → 0.00 |
| 0 ms, 60 Hz timer | riding in a circle | 444 → 52 | 0 → 0 | 27.8 → 0.7 | 0.83 → 0.35 | 13.33 → 0.00 |
| 0 ms, 60 Hz timer | standing, Space once a cooldown | 443 → 54 | 0 → 0 | 0.5 → 0.0 | 1.10 → 0.01 | 0.08 → 0.00 |
| 0 ms, 60 Hz timer | standing, mashing Space | 440 → 53 | 160 → 0 | 41.3 → 0.0 | 1.11 → 0.01 | 38.12 → 0.00 |
| 0 ms, 60 Hz timer | running, Space once a cooldown | 437 → 54 | 0 → 0 | 18.0 → 0.3 | 1.38 → 0.54 | 9.18 → 0.00 |
| 0 ms, 60 Hz timer | running, mashing Space | 440 → 53 | 160 → 0 | 49.5 → 0.5 | 1.38 → 0.54 | 13.91 → 0.00 |
| 0 ms | running back and forth | 0 → 0 | 0 → 0 | 0.0 → 0.0 | 0.01 → 0.01 | 0.00 → 0.00 |
| 0 ms | running in a circle | 0 → 0 | 0 → 0 | 0.0 → 0.0 | 0.01 → 0.01 | 0.00 → 0.00 |
| 0 ms | riding in a circle | 0 → 0 | 0 → 0 | 0.0 → 0.0 | 0.01 → 0.01 | 0.00 → 0.00 |
| 0 ms | standing, Space once a cooldown | 0 → 0 | 0 → 0 | 0.0 → 0.0 | 0.01 → 0.01 | 0.00 → 0.00 |
| 0 ms | standing, mashing Space | 0 → 0 | 175 → 0 | 55.3 → 0.0 | 1.10 → 0.01 | 50.71 → 0.00 |
| 0 ms | running, Space once a cooldown | 0 → 0 | 0 → 0 | 0.0 → 0.0 | 0.01 → 0.01 | 0.00 → 0.00 |
| 0 ms | running, mashing Space | 0 → 0 | 175 → 0 | 55.3 → 0.0 | 0.84 → 0.01 | 7.39 → 0.00 |
| 80 ms + 0-30 | running back and forth | 0 → 0 | 0 → 0 | 0.0 → 0.0 | 0.01 → 0.01 | 0.00 → 0.00 |
| 80 ms + 0-30 | running in a circle | 0 → 0 | 0 → 0 | 0.0 → 0.0 | 0.03 → 0.01 | 0.00 → 0.00 |
| 80 ms + 0-30 | riding in a circle | 0 → 0 | 0 → 0 | 0.0 → 0.0 | 0.04 → 0.01 | 0.00 → 0.00 |
| 80 ms + 0-30 | standing, Space once a cooldown | 0 → 0 | 0 → 0 | 0.3 → 0.0 | 1.09 → 0.01 | 0.15 → 0.00 |
| 80 ms + 0-30 | standing, mashing Space | 0 → 0 | 174 → 0 | 36.0 → 0.0 | 4.20 → 0.01 | 89.77 → 0.00 |
| 80 ms + 0-30 | running, Space once a cooldown | 0 → 0 | 0 → 0 | 0.3 → 0.0 | 0.83 → 0.01 | 0.01 → 0.00 |
| 80 ms + 0-30 | running, mashing Space | 0 → 0 | 174 → 0 | 36.0 → 0.0 | 4.75 → 0.01 | 32.86 → 0.00 |
| 150 ms + 0-60 | running back and forth | 14 → 13 | 0 → 0 | 0.2 → 0.2 | 0.54 → 0.53 | 0.00 → 0.00 |
| 150 ms + 0-60 | running in a circle | 14 → 13 | 0 → 0 | 1.3 → 0.2 | 0.16 → 0.15 | 0.00 → 0.00 |
| 150 ms + 0-60 | riding in a circle | 14 → 13 | 0 → 0 | 1.5 → 0.2 | 0.23 → 0.19 | 0.00 → 0.00 |
| 150 ms + 0-60 | standing, Space once a cooldown | 15 → 15 | 0 → 0 | 3.0 → 0.0 | 2.20 → 0.01 | 1.40 → 0.00 |
| 150 ms + 0-60 | standing, mashing Space | 18 → 15 | 173 → 0 | 38.0 → 0.0 | 4.21 → 0.01 | 105.47 → 0.00 |
| 150 ms + 0-60 | running, Space once a cooldown | 15 → 15 | 0 → 0 | 3.0 → 0.0 | 1.66 → 0.01 | 0.08 → 0.00 |
| 150 ms + 0-60 | running, mashing Space | 18 → 15 | 173 → 0 | 38.0 → 0.0 | 4.75 → 0.01 | 18.73 → 0.00 |
| 80 ms + 0-30, lossy | running back and forth | 41 → 40 | 0 → 0 | 0.7 → 0.5 | 0.55 → 0.55 | 0.04 → 0.00 |
| 80 ms + 0-30, lossy | running in a circle | 41 → 42 | 0 → 0 | 4.5 → 1.3 | 0.17 → 0.24 | 0.00 → 0.00 |
| 80 ms + 0-30, lossy | riding in a circle | 41 → 42 | 0 → 0 | 4.5 → 1.7 | 0.23 → 0.38 | 0.00 → 0.00 |
| 80 ms + 0-30, lossy | standing, Space once a cooldown | 40 → 41 | 0 → 0 | 4.5 → 0.0 | 4.21 → 0.90 | 2.93 → 0.00 |
| 80 ms + 0-30, lossy | standing, mashing Space | 39 → 41 | 173 → 0 | 37.8 → 0.0 | 8.40 → 0.90 | 108.69 → 0.00 |
| 80 ms + 0-30, lossy | running, Space once a cooldown | 40 → 40 | 0 → 0 | 5.0 → 0.7 | 3.12 → 1.08 | 0.82 → 0.01 |
| 80 ms + 0-30, lossy | running, mashing Space | 39 → 41 | 173 → 0 | 37.8 → 0.3 | 6.23 → 0.64 | 28.12 → 0.00 |

- **Mashing Space: 36 to 55 corrections in 10 s → at most 0.5**, off by up to 8.4 units → 0.9 on the lossy link, and the room
  refused half the presses; now none is sent in vain. The rolls themselves are as many (one a cooldown).
- **The first three rows are the run stutter of a client whose inputs come just late.** The room ran 441 of 1200 ticks
  without their input, each on the way the hero had gone before its turn. The own browser runs above showed the lead at
  1 to 2 ms on `main` and few corrections from it, so on this machine it is rare; a slower or busier one is not measured.
- What is left is a turn that reaches the server late: one tick of a run (0.55 units when it turns right round), smoothed.
- `SNAP_EPSILON` is larger now, so the correction counts of the two builds do not count the same errors. The largest
  error, the backwards travel and the uneven frames do not depend on it.

## e2e run time (2026-12-02)

`pnpm e2e <flow>` was getting slower and workers waited for it. Machine: Apple M4, 10 cores, 16 GB, macOS 15.5, Docker 29.5,
Chrome (the installed one, GPU). **The machine was shared**: another worker drew meshes in headless Chrome and the owner's
own tools ran, so load was 3 to 4 throughout; every "before" and "after" below was taken back to back, in this order and
on this machine, and the figures move by a few seconds from run to run. Seconds, wall clock from the first line the runner
prints to its last (the report's `## Run timing`). "Before" is `origin/main` with only the timing added; "after" is this
branch.

### Before and after

| Flow | Before: first run | Before: second | After: first run | After: second |
| --- | --: | --: | --: | --: |
| `auth` (fresh worktree: nothing built; **cold** includes `pnpm generate`, 42 s before and 45 s after) | 177 + 42, passed | 101, passed | 152, passed | 37, passed |
| `click-talk` (builds warm) | 33, passed | 35, passed | 30, passed | 26, passed |
| `pk-duel` | 48, **failed** (a toast missed) | 191, **failed** (the duel did not end in 150 s) | 57, passed | 61, passed |
| `zone-change` | 281, passed | 281, passed | 273, passed | 276, passed |
| `mobile` | 535, **failed** (a step) | 601, passed | 418, passed | 421, passed |
| `story-ch1` | 730, passed | 482, **failed** (a quest timed out at 240 s) | 494, passed | 705, passed |

"First run" and "second" are two runs in a row on one stack of builds; only `auth` was run with nothing built at all
(a fresh worktree, the first run building every crate). The failures in "before": the `pk-duel` duel between two geared heroes cannot end in the 150 s the flow allows (the heroes
have over 2 000 hit points and lose a few a second; the second run), its first run failed on a toast the next quest toast
had replaced, while a build of my own ran on the machine; `story-ch1`'s teleports were refused by the game server
(below); `mobile`'s first run failed at a step that waits for a target frame, which passed in the second. The second
`story-ch1` after took 705 s because one objective stalled (`m2_01_blots`, "kill inkbound", 90 s, then the kit finished it,
reported as a gap) and another quest took 44 s; the first took 494 s. `zone-change` and the other perf flows keep their
dwell and sleep times: they are the measurement.

### Where a warm run's time went (`click-talk`, before)

| Phase | Before | After |
| --- | --: | --: |
| containers (Postgres, Redis) | 2.5 | 1.2 (side by side with the rest) |
| `cargo build`, nothing changed | 0.7 | 1.0 (side by side) |
| migrate and seed | 3.0 | 2.7 |
| API, then the game server | 1.5 + 1.0 | 1.5 (both at once) |
| vite | 0.5 to 1.6 | 0.6 (side by side) |
| browser | 0.4 | 0.5 (side by side) |
| teardown | 0.7 | 0.7 |
| **start-up and teardown, in all** | **11** | **about 6 + 0.7** |
| sign in, make a hero, enter the zone, per player | 7.3 | 4.6 (`/debug/otp` 0.8 to 3 s before, 10 to 100 ms now) |

### The causes, by size

1. **Flows that waited for something that never came or could not come.** `pk-duel` (150 s, then a failure), `story-ch1`
   (fractional positions in a teleport op, refused by the game server as `expected i32`, silently: 180 s on one quest on
   the first run and a 240 s timeout on the second; `Debug.op` now rounds), `auth` (61 s of a flow of 87: the resend
   cooldown of an address asked for a code twice; the kit lifts it).
2. **Fixed sleeps.** `story-ch1` slept 607 of its 626 s (`E2E_SLEEP_TRACE=1` lists them by line); after a key, a click,
   a teleport, a choice it now waits for the page's answer. `mobile` has 148 `sleep` calls (133 s if each ran once; many are in loops): 42 after a resize now wait for the layout to settle (`settled()`), 7 min instead of 10.
3. **`/debug/otp`** hashed a million candidates in a debug build: 0.8 to 3 s on every sign-in of every flow.
4. **Start-up**: serial, with a 1.5 s sleep for Postgres; now side by side (above).
5. **A run could test a stale bundle**: it never rebuilt the wasm or the content tables. It checks them (0.1 s when
   current) and runs `pnpm generate` (45 s) only when a source is newer.

### Left, with what it would save

| What | Estimated saving |
| --- | --: |
| `story-ch1`: about 100 kills of 2.4 s each (180 s of the 494): a kill takes that long whatever the gear or the cast rate; an opt-in `completeObjective` for kill and collect objectives would cut them. It also gives up what the flow checks (the counters). Owner's call | 3 min |
| `story-ch1`: the stall fallback waits 90 s without progress before the kit finishes an objective (`m2_01_blots`, 1 run in 3); finding why it stalls, or 45 s | 45 to 90 s on a run that stalls |
| `zone-change` 7 dwells of 30 s: `ZC_DWELL=10` exists; it is the measurement | 2.5 min, at the cost of the sample |
| `mobile`: the camera step (45 s) and the sleeps that wait for a camera pose or a banner, not a layout, 700 ms in `standAway` per try (20 s) | 1 to 2 min |
| the flows not in `SHARE_OK` (each needs reading for what it leaves in the room) | 6 s a flow when run together |
| `wanderers` (120 s of sleeps for the service's periods), `reconnect` (fault times), `soak`, `power`, `leak-dom`, `perf-bench`, `intro-video` | measure; not changed |
| the first Rust build (about 70 s, cargo) | none here |

## Baked figure meshes: the outline from the silhouette (issue 338, 2026-12-03)

The mesh figures' outline worked out in screen space from each figure's silhouette, in the sprite cache's cells
([decisions.md](decisions.md#baked-figure-meshes-the-outline-from-the-silhouette-in-the-sprite-caches-cells-issue-338-2026-12-03)).
**Machine:** MacBook (Apple M4, macOS 26.1), Chrome 158.0.8127.89, ANGLE Metal, on mains power; other agents' sessions
were open (load average 2 to 21 across the runs).

### A crowd

**Method:** as P2's (below): `node apps/web/tools/shader-bench.mjs --meshfigs=1 --abfigs=8 --crowd=<n>`,
medians of 8 rounds of the mesh figures off and on in one page, one run each.

| Humanoids | Entity pass GPU ms, raymarched | meshes | Whole frame ms, raymarched | meshes | Outlined a frame | Mesh draws |
| --------: | -----------------------------: | -----: | -------------------------: | -----: | ---------------: | ---------: |
|         1 |                          0.702 |  0.737 |                      7.685 |  7.539 |                1 |          6 |
|        10 |                          1.833 |  1.989 |                      8.860 |  8.128 |                2 |         10 |
|        40 |                          2.131 |  2.454 |                      9.271 |  8.574 |                3 |         12 |

P2 at 40 drew 152 draws, 5.964 ms in the pass and 10.350 ms whole frame. Now the figures are in the sprite cache, so
only the few it refreshes a frame are drawn (1 to 3 here) and the rest are composited. **The whole frame is less than
raymarched at 1, 10 and 40** (0.1, 0.7 and 0.7 ms). **The entity pass is not:** 0.04, 0.16 and 0.32 ms more. That
misses the task's bar for the pass at 40 (no more than raymarched); the whole frame meets it. Two more runs at 40
after the speck rule (below), load average about 3: entity pass 2.036 / 1.941 and 2.027 / 2.218 ms, whole frame
9.221 / 8.558 and 9.112 / 8.479 ms. The pass is within the noise of the bar (−0.10 to +0.32 ms over the three runs);
the whole frame is 0.6 to 0.7 ms less.

**Where the pass's time goes** (40 humanoids, a temporary switch, not committed):

| Variant (40 humanoids)                                        | Entity pass, raymarched | meshes | Whole frame, raymarched | meshes |
| ------------------------------------------------------------- | ----------------------: | -----: | ----------------------: | -----: |
| mesh draws only (no resolve, no outline passes)               |                   2.149 |  1.513 |                   9.226 |  8.442 |
| mesh draws and the resolve (no seeds, rows or ink)            |                   2.074 |  1.770 |                   9.206 |  8.435 |
| all, as first built (the atlas bound twice a frame)           |                   2.173 |  2.559 |                   9.286 |  8.683 |
| all, every scratch target invalidated before it is drawn      |                   2.104 |  3.183 |                   9.230 |  9.285 |
| the atlas bound once, still invalidated                       |                   2.235 |  3.190 |                   9.199 |  9.226 |
| the atlas bound once, not invalidated (**kept**)              |                   2.131 |  2.454 |                   9.271 |  8.574 |
| the same, scratch target 512 x 256 (it grew to 512 x 512)     |                   2.153 |  2.471 |                   9.369 |  8.703 |

The mesh draws cost less than the marches they replace (0.6 ms less). The resolve and the three outline passes add
about 0.25 and 0.7 ms for only 1 to 3 small figures, and do not change with the scratch target's size: it is a cost
per render pass on this tile GPU, not per pixel. `invalidateFramebuffer` (to skip the tiles' loads and stores) made it
0.6 ms worse on ANGLE Metal and was dropped. The sprite cache no longer binds its 64 MB atlas only to clear the meshed
cells (the ink writes them whole), which saved about 0.1 ms. Fusing passes (seeds into the row pass) would cost a
neighbourhood fetch per row sample; it was not tried. On D3D11 (the coordinator's Radeon 780M, P2: meshes 1.8 ms more
than raymarched at 40 on High) the new programs are small: the seeds 1.9 KB, the rows 0.9 KB, the ink 13.9 KB of
fragment code, linked in about 10 ms here.

**Memory:** the scratch target at 1024 x 512 is about 32 MB of 4x MSAA colour, aux and depth (64 B a pixel) and 18 MB
of resolved colour, aux, seeds and rows (36 B a pixel); it grows only when a figure does not fit (to 4096 a side).

### The compare (20 cases)

**Method:** `node apps/web/tools/compare-mesh.mjs --subset=full --only=<20 cases>` (SwiftShader, level 0, no bars
changed). Pictures (raymarched | P2 | new): `docs/playtest/runs/mesh-outline/`.

| Case                      |   IoU |  SSIM |   ΔE | P2's ΔE | Pass                                         |
| ------------------------- | ----: | ----: | ---: | ------: | -------------------------------------------- |
| turn-k0-a0-d8             | 0.988 | 0.986 | 1.31 |    4.13 | yes (P1: 0.95 to 1.31 on this turntable)     |
| turn-k0-a1-d8             | 0.988 | 0.986 | 1.67 |       – | yes                                          |
| turn-k0-a0-d14            | 0.991 | 0.985 | 1.98 |    2.42 | yes                                          |
| turn-k1-a0-d8             | 0.983 | 0.980 | 2.70 |       – | yes                                          |
| turn-k2-a2-d8             | 0.989 | 0.988 | 0.99 |    1.03 | yes                                          |
| turn-k3-a4-d8             | 0.993 | 0.988 | 0.85 |    5.51 | yes                                          |
| turn-k4-a0-d8             | 0.990 | 0.988 | 1.32 |       – | yes                                          |
| turn-k5-a1-d8             | 0.984 | 0.981 | 2.39 |       – | yes                                          |
| turn-k6-a0-d8             | 0.985 | 0.977 | 3.06 |    5.11 | yes                                          |
| turn-k6-a2-d24            | 0.959 | 0.984 | 12.0 |    2.86 | **no** (IoU, ΔE): see below                  |
| pose-attack-k0-a1         | 0.988 | 0.984 | 2.07 |    6.70 | yes                                          |
| pose-attack-k2-a1         | 0.981 | 0.980 | 1.84 |    1.79 | yes                                          |
| pose-attack-k3-a5         | 0.990 | 0.985 | 0.90 |    1.03 | yes                                          |
| pose-attack-k5-a1         | 0.984 | 0.983 | 1.84 |    1.92 | yes                                          |
| pose-attack-k6-a1         | 0.986 | 0.977 | 1.05 |    0.82 | yes                                          |
| pose-attack-k6-a5         | 0.983 | 0.976 | 2.30 |    2.61 | yes (P2's lash was bent; P2 run before: 6.3) |
| pose-walk-k5-a1           | 0.982 | 0.977 | 2.89 |    4.34 | yes                                          |
| pose-walk-blotmastiff     | 0.990 | 0.985 | 1.38 |       – | yes                                          |
| creature-sproutling-a4-d8 | 0.981 | 0.980 | 1.83 |       – | yes                                          |
| creature-bristlehog-a0-d8 | 0.984 | 0.963 | 5.75 |  (4.7)¹ | **no** (ΔE): the body tint, as in P3         |

¹ P3's table (below). **At 24 m** (figures 60 to 70 px high) the mesh's silhouette is about a pixel inside the raymarched
one on the hat's rim and its line lighter at the outer edge; P2's hulls, pushed out, covered that. At 8 and 14 m every
humanoid case passes. The full compare was not run, since the short one has this miss.

### Shimmer over successive frames

**Method:** a temporary script (not committed) rendered 8 successive frames through the compare harness, raymarched and
meshes: a turn (camera yaw in 1.5° steps; kits 6, 1 and 0 standing at 8 m) and a walk (walk phase +0.06 and the clock
+1/60 s a frame; kits 6 and 5, the blotmastiff). Shimmer is measured as the mean |second temporal difference| of
luminance in the crop: steady motion is close to linear from frame to frame, a blinking pixel is not.

| Sequence              | d2 raymarched | d2 meshes | Ratio |
| --------------------- | ------------: | --------: | ----: |
| turn-k6-a1-d8         |             – |         – |  1.02 |
| turn-k1-a0-d8         |             – |         – |  1.03 |
| turn-k0-a1-d8         |             – |         – |  1.01 |
| pose-walk-k6-a1       |         1.147 |     1.404 |  1.22 |
| pose-walk-k5-a1       |         1.032 |     1.376 |  1.33 |
| pose-walk-blotmastiff |         0.512 |     1.092 |  2.13 |

By eye (`walk-k6-shimmer.jpg`: the frames, then |d2| x4 for raymarched and meshes), the outline holds still: the
kit 6 hat's faint second stroke is steadier than the raymarched one, which jumps in a sawtooth (pixels with d2 over 120:
1720 raymarched, 943 meshes). The meshes' excess is in the shading's grain inside the body and in specks: a pixel of
one part poking through another at a bent joint (kit 6's boot, one frame) drew a ring of inner line; a seed in front
of all four neighbours now draws none, and that speck is gone. **Left:** a 2 px mark on the blotmastiff's body where a
part pokes through, there in every frame and changing shape, which raises its ratio; the raymarched figure has none.

## Baked figure meshes, P2 (issue 338, 2026-12-02)

Every humanoid look drawn as meshes behind the same debug flag
([decisions.md](decisions.md#baked-figure-meshes-p2-every-humanoid-look-drawn-as-meshes-issue-338-2026-12-02)): the
four `humanoid-*.glb` of P2's bake, 58 parts, 29898 vertices and 59560 triangles at level 0 (6497 and 12758 at level
1), four draws a run of parts; a figure wears 12k to 14k of them (kit 0 12030, kit 2 14310). The re-bake
with materials in the simplifier came after these runs and holds 29930 vertices and 59623 triangles (6529 and 12822),
0.1 % more: the level 0 numbers below stand. **Machine:** MacBook (Apple M4, macOS 26.1), Chrome 158.0.8127.89, on mains
power; other agents' sessions were open (load average 13 to 17).

### A crowd

**Method:** `node apps/web/tools/shader-bench.mjs --meshfigs=1 --abfigs=8 --crowd=<n>` (headed Chrome, ANGLE Metal,
the bench town at noon, 1600 x 900, Graphics High). `--crowd=<n>` puts n humanoids in a grid 1.3 m apart around the
player, each in its own look: kit `i % 7` (townsfolk every fourth), hair `3i % 8`, cloak `2i % 5`, face `i % 3`, a
helm on every fifth, a shield or a second blade on two of three, half walking, all turned differently; the camera is
the bench's (15.5 m). After the run, the mesh figures off and on in turn, 8 rounds each in one page: 120 whole frames
back to back timed to a sync, then 60 with the renderer's GPU timers in fence mode (the entity pass). Medians of the
rounds; one run each.

| Humanoids | Entity pass GPU ms, raymarched | meshes | Whole frame ms, raymarched | meshes | Mesh draws |
| --------: | -----------------------------: | -----: | -------------------------: | -----: | ---------: |
|         1 |                          0.786 |  0.969 |                      7.667 |  7.678 |         12 |
|        10 |                          1.792 |  2.829 |                      8.779 |  8.584 |        124 |
|        40 |                          2.045 |  5.964 |                      9.222 | 10.350 |        152 |

**At level 0 meshes are worse in a crowd.** The raymarched figures sit in the sprite cache (`sprite-cache.ts`): a
figure is marched into an atlas cell when its picture is out of date, within a budget of 9 % of the target's pixels a
frame, and composited every frame, so ten or forty figures cost little more than one. The meshes draw every figure
every frame, four times. One figure costs 0.18 ms more in the entity pass and the same whole frame; ten, 1.0 ms more
in the pass and 0.2 ms less whole frame; forty, 3.9 ms more in the pass and 1.1 ms more whole frame. (The fence-mode
pass timer and the whole frame disagree on the size: the timer drains the GPU around the pass, and the marches the
meshes save are partly elsewhere in the frame. The whole frame is the number to go by.)

**Where the time goes** (40 humanoids, same method, a temporary switch in the pass, not committed):

| Variant (40 humanoids)                            | Entity pass, raymarched | meshes | Whole frame, raymarched | meshes |
| ------------------------------------------------- | ----------------------: | -----: | ----------------------: | -----: |
| depth draw only                                   |                   2.064 |  1.790 |                   9.183 |  8.485 |
| depth and colour                                  |                   2.172 |  3.416 |                   9.154 |  9.370 |
| and the inner hull                                |                   2.089 |  4.780 |                   9.190 |  9.922 |
| all four draws, scissored to one pixel            |                   2.052 |  4.953 |                   9.175 |  9.390 |
| scissored, no constant arrays in the vertex code  |                   2.030 |  4.831 |                   9.142 |  9.310 |
| scissored, no pose in the vertex code             |                   2.082 |  4.723 |                   9.273 |  9.032 |
| scissored, neither                                |                   2.152 |  4.662 |                   9.361 |  9.252 |
| level 1 meshes, all four draws                    |                   2.267 |  2.815 |                   9.273 |  8.798 |
| level 1 meshes, scissored                         |                   2.038 |  2.390 |                   9.328 |  8.553 |

Scissored to one pixel (no fragment work) the four draws still take 4.95 of the 5.96 ms, and neither the per-vertex
pose (`basePose`) nor the constant arrays the vertex code indexes are the cost: it is the geometry itself, every
figure's level-0 triangles through the M4's vertex and tiling stages four times a frame.

### Level 1 when small on screen

The pass now draws a figure less than `level1Across` (300 px) across on the target at the bake's level 1 (a fifth of
the triangles; p99 error about 8 mm of a bound 2.4 across, so within a pixel there). At the bench camera (15.5 m)
every crowd figure is under it; the compare's 8 m and 14 m figures are over it, its 24 m ones under. Same method, after
the re-bake; `--meshlod=0` forces level 0 in the same build. Load average 2 to 7.

| Humanoids | Level     | Entity pass GPU ms, raymarched | meshes | Whole frame ms, raymarched | meshes | Triangles a draw |
| --------: | --------- | -----------------------------: | -----: | -------------------------: | -----: | ---------------: |
|         1 | 1         |                          0.729 |  0.857 |                      7.728 |  7.545 |             2646 |
|        10 | 1         |                          1.974 |  1.812 |                      8.685 |  8.018 |            28486 |
|        10 | 0, forced |                          1.596 |  2.710 |                      9.165 |  9.076 |           130631 |
|        40 | 1, run 1  |                          2.165 |  2.901 |                      9.278 |  8.954 |           116998 |
|        40 | 1, run 2  |                          2.352 |  2.726 |                     10.182 |  9.822 |           116998 |
|        40 | 1, run 3  |                          1.716 |  2.046 |                      9.764 |  9.376 |           116998 |
|        40 | 0, forced |                          1.956 |  5.906 |                      9.397 | 10.419 |           538728 |
|        40 | 0, forced |                          2.062 |  5.883 |                      9.884 | 11.106 |           538728 |

With level 1 the whole frame is 0.2 to 0.7 ms *under* the raymarched one at every crowd size. The entity pass is not:
forty figures cost 0.3 to 0.7 ms more there (run to run it moves by as much), as the meshes shade every figure every
frame where the raymarched ones are cached sprites. At 40 figures, level 1: depth alone 1.18 ms, with colour 1.75, with
the inner hull 2.19, all four 2.28 (one run). Tried and measured worse, not kept: no depth prepass (the colour draw
writing depth: 3.38 ms, shading overdraw) and the inner lines inked once by the stencil instead of depth writes (2.64
ms). What is left to win in the pass is fragment work (the colour and the inner hull), or drawing the meshes into the
sprite cache's cells, as the marches are.

**Level 1's curvature from level 0** (after the runs above; the triangles drawn are the same). `node
apps/web/tools/compare-mesh.mjs --path=figures --subset=full --only=turn-k0-a0-d14,turn-k0-a0-d24 --meshlod=<px>`
(`0` forces level 0, `100000` level 1), then the two runs' mesh pictures diffed pixel by pixel:

| turn-k0-a0 | Level 0 ΔE | Level 1, own curvature | Level 1, level 0's | Pixels off > 32 of 255, level 0 to level 1 (own / level 0's) | Figure crop px |
| ---------- | ---------: | ---------------------: | -----------------: | -----------------------------------------------------------: | -------------: |
| d14        |       2.42 |                   4.80 |               4.41 |                                                  2191 / 1863 |          71022 |
| d24        |       3.72 |                   7.14 |               6.41 |                                                    816 / 711 |          65536 |

Mesh setup with the nearest-vertex transfer: 166 to 168 ms, against 167 to 271 ms without it in the same minutes (load
average 7 to 8): within the noise.

**Mesh setup** (the files read, each vertex's curvature fitted, the buffers made; on the main thread): 117 to 148 ms
at load. **Link:** `mesh-figure:humanoid` FS 29 KB, ready 566 ms cold (the first run of a changed source) and 23 to
28 ms warm; its first frame built two pipelines cold (245 and 103 ms), the rest under 0.3 ms.

### The compare (every kit)

**Method:** `node apps/web/tools/compare-mesh.mjs --path=figures --subset=full --only=<list>` in three chunks run side
by side (one page each), 147 cases: the turntable of kits 0, 2, 3, 5 and 6 at angles 0, 2, 4 and 6 and 8, 14 and 24
m, every hair style and cloak at 8, 14 and 24 m, the three faces, helm on and off and the three gear flags at 8 m,
and the four poses of every kit at two angles at 8 m. Headless Chrome on SwiftShader (the harness' renderer), figure
cases on a 1152 x 1152 canvas, the default bars (IoU 0.97, SSIM 0.95, chamfer 2 px, depth 0.05 m, ΔE 4), none
changed. Old is the raymarched figure, new the same frame with the meshes on. Code at 0ae199ac (before the P3 merge;
after it the humanoid pictures are the same to the pixel, see below).

- **Self:** 147/147 as expected. **Perturbed:** fails 20/20.
- **Mesh:** 147/147 drawn as meshes; **62 pass every bar.** No case misses chamfer (largest 0.162 px) or depth.
  Misses by bar: ΔE 65, IoU 50, SSIM 7.

| Level (distance)    |   n | Pass | IoU       | SSIM      | ΔE (median)      | Misses              |
| ------------------- | --: | ---: | --------- | --------- | ---------------- | ------------------- |
| 0 (8 and 14 m)      | 114 |   62 | .945-.990 | .938-.975 | 0.71-7.52 (3.34) | ΔE 42, IoU 18, SSIM 7 |
| 1 (24 m, < 300 px)  |  33 |    0 | .939-.971 | .979-.989 | 2.28-9.61 (5.09) | IoU 32, ΔE 23       |

Level 0 by kit (16 cases each: the turntable at 8 and 14 m and the poses):

| Kit             | Pass | IoU       | SSIM      | ΔE        | Chamfer max px |
| --------------- | ---: | --------- | --------- | --------- | -------------: |
| 0 Warden        | 5/16 | .968-.982 | .955-.974 | 2.42-6.70 |          0.091 |
| 2 Emberwright   | 13/16 | .966-.988 | .957-.975 | 0.89-4.70 |         0.095 |
| 3 Strider       | 10/16 | .963-.990 | .950-.974 | 0.71-7.14 |         0.102 |
| 5 Glossator     | 13/16 | .969-.982 | .959-.972 | 1.50-4.34 |         0.090 |
| 6 Tamer         | 6/16 | .945-.978 | .938-.957 | 0.82-7.52 |          0.162 |

Level 0 by group: poses 21/40 (idle 7/10, walk 3/10, attack 4/10, cast 7/10), turntable 8 m 10/20 and 14 m 16/20,
hair 11/16, cloak 2/10 (ΔE 2.86 to 6.45), face 1/3, helm 1/2, gear 0/3. The seven SSIM misses are kit 6's poses and
one turntable angle (.938 to .948) and `hair-05` (.948). Kits 1 and 4 (the townsfolk's dress and the strider's other
kit) had no case; the harness now has a short turntable of each (`OTHER_KITS`, angles 0 and 4 at 8 and 14 m, the
warden's pencils), run after the merge: 4/8 pass, IoU .966-.990, SSIM .954-.974, ΔE 0.70-9.26 (turn-k4-a0-d8 9.26,
its back 0.70); misses ΔE 4, IoU 1.

**What misses, and why the bars stay.** Every level 0 miss is along the outline: the heat maps
([docs/playtest/runs/mesh-p2](playtest/runs/mesh-p2), old | new | heat) are dark inside the figure and bright on its rim, the head's top and the boots most. The
curvature outline's second stroke draws darker and more broken than the raymarched one, which is a faint grey there;
ΔE, the mean colour difference inside the coverage, counts it. That is a regression against P1's one figure: P1's kit 0
turntable at 8 m had ΔE 0.95-1.31 (8/8 pass), P2's 4.1-5.6. The metrics are unchanged since P1; P2 with P1's thin
hull outline (before the curvature outline) read 6.40 at turn-k0-a0-d8 and the curvature outline 4.13, so the line
moved closer but not back to P1's. Kit 6 misses SSIM and IoU in poses too: its staff and lash swing with the pose, and
the sword (`gear-*`, `pose-attack`) is the gear pass' at a slightly different angle. At level 1 (24 m) the coarser
silhouette costs IoU (a one-pixel shift along a 100 px figure is about 0.03, as in P1) and the heavier outline ΔE.
**Open, not tuned away:** the second stroke's weight at level 0, and level 1's outline.

**After the P3 merge** (`--only` of 8 cases, then 2): the humanoid cases read the same as before the merge
(turn-k0-a0-d8 ΔE 4.127, pose-attack-k0-a5 6.709, turn-k3-a0-d24 6.233 at level 1, one figure counted at level 1
through the `MeshFigureSet`), and the creature cases P3's table (creature-sproutling-a0-d8 pass, IoU .975, ΔE 1.07;
its 24 m case at level 1, IoU .965; blotmastiff pass, ΔE 0.34; the arrow and the drop miss as in P3). Self 8/8,
perturbed 6/6.

## Baked creatures drawn as meshes, P3 part 2 (issue 338, 2026-12-02)

The 51 baked creature, pet, drop and arrow models drawn as instanced part meshes behind `__debug.meshFigures(['creatures'])`
([decisions.md](decisions.md#baked-creatures-pets-drops-and-arrows-drawn-as-meshes-p3-part-2-issue-338-2026-12-02)).
**Machine:** MacBook (Apple M4, macOS 15.5), headed Chrome 157.0.8103.81 on ANGLE Metal, 1600 x 900 at pixel ratio 1,
Graphics High, on mains power. Another worker's e2e stack (worktree `e2e-speed`) shares the machine: its game server
ran at about half a core in the first benches and was **idle for all the numbers below** (sampled every 2 s during
every run: peak 0 %). The earlier, noisier runs (the server at 50 to 230 %) gave the same ratios within 2 to 5 %.

### The crowd: 1, 10 and 40 mixed creatures, raymarched against meshes

**Method:** `node apps/web/tools/creature-bench.mjs --phase=ab --n=1,10,40 --rounds=8` (new): Hearthmere's plaza at noon,
the camera at the bench's 15.5 m, the creatures in a grid 1.6 m apart (8 across), half of them walking, each with its own
seed and pencils. The mix of sixteen looks, dealt in this order: sproutling, blotmastiff, mantlet, bristlehog, quillfinch,
cragling, scrawlhorn (elite), puffcap, hatchbeetle, shellsnap, gall, colossus (boss), wisp, smudgemoth, wickmoth, old hog.
Three variants in turn in one page (rounds of 8, the order reversed every other round, 60 frames of warm-up each): the
**raymarched** figures as the game draws them (the sprite cache on), the raymarched figures with the sprite cache off
(every figure marched each frame), and **meshes** (level 1 for a figure under 300 px across, else level 0). Each: 120
whole frames back to back timed to a sync (ms a frame, the GPU busy), then 60 frames with the renderer's GPU timers in
fence mode (the entity pass's ms). Median of 3 runs, each of 8 rounds, after the review's fixes (the table of the first version, 4 runs: 7.51 / 7.65, 8.15 / 8.05, 10.13 / 9.14 ms); the runs agree within 1 %.
(39 of the 40 are in view at 40; all 1 and 10 are.)

| Creatures | Whole frame, ms: raymarched | sprite cache off | meshes | Entity pass, ms: raymarched | sprite cache off | meshes |
| --------: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1  | 7.51  | 7.65  | 7.61 (+0.10) | 0.81 | 0.81 | 0.81 |
| 10 | 8.18  | 8.55  | 8.04 (-0.14) | 1.67 | 2.20 | 1.50 |
| 40 | 10.13 | 12.45 | 9.12 (-1.01) | 3.14 | 5.76 | 2.54 |

Level 0 only (level 1 never) and level 1 only, the same way (2 runs each, the first version's, before the review's fixes):

| Creatures | Whole frame, ms: meshes level 0 | meshes level 1 | Entity pass, ms: meshes level 0 | meshes level 1 |
| --------: | ---: | ---: | ---: | ---: |
| 1  | 7.62 | 7.63 | 0.83 | 0.79 |
| 10 | 8.17 | 8.03 | 1.78 | 1.38 |
| 40 | 9.53 | 8.84 | 3.25 | 1.86 |

Read as it is:
- **Meshes beat the marched figures the game draws at 10 and 40 creatures, and miss by 0.10 ms (1.3 %) at one.** The
  bar was a whole frame at or under the raymarched one at 1, 10 and 40: met at 10 and 40, missed at 1. A lone creature
  is nearly free either way (the entity pass is 0.80 against 0.81 ms, its fixed cost); the sprite cache holds it in a
  cell and draws a picture, and the meshes run six draws of it, which is what the 0.10 ms is: with the sprite cache off
  the raymarched frame is 7.65, the same as the meshes.
- **The sprite cache hides most of the march.** Against the same figures marched every frame the meshes take the entity
  pass from 5.76 to 2.54 ms at 40 (-56 %) and the frame from 12.45 to 9.12 ms (-27 %). Against the cache the gain at 40 is
  0.5 ms of the pass and 1.0 ms of the frame, and it grows with what the cache cannot hold (more figures than its slots,
  figures that change every frame).
- **The cost of the meshes is their triangles.** 40 of the mix are 332 000 level-0 triangles in 166 000 vertices, drawn
  six times (depth, colour, inner lines, outline, the second stroke's two). Level 1 (53 000 triangles) takes the entity
  pass from 3.25 to 1.86 ms at 40; one figure costs the same at either level. That is the cost P2's humanoid crowd
  found (its fix, the level by size, is the one used here, with its 300 px and a 10 % hysteresis); the pose and
  `partFrame` run in every vertex of every draw and are not what the numbers show: at one creature, 2 800 vertices, the
  whole pass is as cheap as the march.
- Default (by size) is between the two columns, as it should: the 40's nearest figures are over 300 px across.

### Link and first draw

**Method:** `--phase=link --path=ray|mesh --salt=<n>`: the programs of the sixteen archetypes of the mix (raymarched: the
entity pass' 16 programs; meshes: 16 `mesh-creature:*` programs) from the first request to every one linked, and the
first frame that draws them, timed to a sync. A fresh Chrome profile each run; `salt` sets PI in every shader source
to 3.14 plus n / 10000 so that the first run of an n compiles every program cold below Chrome too (the system's shader
cache is keyed by the translated source; a comment, or 3 digits past float32's precision, did not change it), and a
second run of the same n is warm. Three of each, median in the table; the first column of the meshes is fetching and
reading the 16 models (about 15 to 161 KB brotli each, 0.89 MB in all) and building their buffers.

| 16 programs, ms | Request / load | Linked | First frame that draws them | Total | Second frame |
| --------------- | -------------: | -----: | --------------------------: | ----: | -----------: |
| raymarched, cold | 0 | 671 | 1404 | 2075 | 7 |
| meshes, cold | 84 | 843 | 1045 | 1970 | 7 |
| raymarched, warm | 0 | 125 | 15 | 237 | 6 |
| meshes, warm | 81 | 104 | 36 | 223 | 7 |

(Total is the median of each run's total, the other columns medians. The three runs, in total: cold raymarched [2104, 2046, 2075], meshes [1983, 1968, 1970]; warm raymarched [237, 138, 240], meshes [223, 216, 224]; the warm raymarched run with 222 ms linked is the first, a cold-ish one.) The mesh programs take 5 % less in all to be ready cold than the raymarched ones, and 1.1 s of the
cold total is the first draw either way (ANGLE Metal builds the pipeline there). The meshes' fragment shaders hold the
surface and none of the SDF (a vertex shader holds the pose), 16.6 KB of fragment and 9.9 KB of vertex source on average
against the raymarched entity shader's 23.9 KB (all 46 archetypes' programs, the humanoid's 42 KB among them), measured
as the sum of sources made by the page. Warm it is a wash: the raymarched total was 138 to 240 ms (two of three runs had a 120 ms first draw) and the meshes 216
to 224; the meshes' load (fetch and decode of the 16 .glb files, 81 ms) is the larger part, which a zone that shows two
or three kinds of creature does not pay.

### The compare

**Method:** `pnpm compare:mesh --only=creature,pet,missile,drop,pose-walk-<archetype>,pose-attack-<archetype>` (the
`figures` path, which now draws a creature case's archetype as meshes; 42 cases: the creature, pet, missile and drop
turntables at two angles, a boss and four monsters at 14 m, and the walk and attack poses of five), headless Chrome on
SwiftShader (the harness' renderer), figure cases on a 1152 x 1152 canvas, thresholds as shipped (IoU 0.97, SSIM
0.95, chamfer 2 px, depth 0.05 m, ΔE 4). Old is the raymarched figure, new the same frame with the meshes on.

Summary by group (the range over the cases of each; **14 of 42 pass every bar**, 9 before the review's fixes):

| Cases | n | IoU | SSIM | Ink chamfer px | Depth m | ΔE | Pass all bars |
| ----- | -: | --- | ---- | -------------- | ------- | -- | ------------: |
| creature | 20 | 0.854-0.987 | 0.866-0.987 | 0.040-0.218 | 0.007-0.063 | 0.4-54.1 | 8/20 |
| pet | 8 | 0.842-0.978 | 0.942-0.973 | 0.048-0.299 | 0.006-0.015 | 0.1-19.4 | 3/8 |
| missile | 2 | 0.750-0.796 | 0.978-0.982 | 0.048-0.139 | 0.010-0.012 | 18.7-19.3 | 0/2 |
| drop | 2 | 0.653-0.753 | 0.950-0.968 | 0.189-0.268 | 0.010-0.023 | 10.2-32.5 | 0/2 |
| poses | 10 | 0.955-0.981 | 0.925-0.976 | 0.036-0.200 | 0.010-0.097 | 0.4-13.0 | 3/10 |

Every case:

| Case | IoU | SSIM | Chamfer px | Depth m | ΔE | Misses |
| ---- | --- | ---- | ---------- | ------- | -- | ------ |
| creature-sproutling-a0-d8 | 0.975 | 0.966 | 0.058 | 0.015 | 1.1 | - |
| creature-sproutling-a4-d8 | 0.965 | 0.963 | 0.059 | 0.015 | 0.7 | iou |
| creature-puffcap-a0-d8 | 0.960 | 0.944 | 0.079 | 0.010 | 0.9 | iou, ssim |
| creature-puffcap-a4-d8 | 0.955 | 0.939 | 0.085 | 0.013 | 1.6 | iou, ssim |
| creature-bristlehog-a0-d8 | 0.978 | 0.959 | 0.072 | 0.011 | 4.7 | deltaE |
| creature-bristlehog-a4-d8 | 0.972 | 0.963 | 0.059 | 0.014 | 5.3 | deltaE |
| creature-wisp-a0-d8 | 0.974 | 0.973 | 0.065 | 0.029 | 0.4 | - |
| creature-wisp-a4-d8 | 0.913 | 0.956 | 0.093 | 0.023 | 2.2 | iou |
| creature-cragling-a0-d8 | 0.945 | 0.888 | 0.218 | 0.046 | 54.1 | iou, ssim, deltaE |
| creature-cragling-a4-d8 | 0.952 | 0.866 | 0.166 | 0.063 | 51.3 | iou, ssim, depth, deltaE |
| creature-shellsnap-a0-d8 | 0.985 | 0.954 | 0.071 | 0.020 | 2.2 | - |
| creature-shellsnap-a4-d8 | 0.970 | 0.963 | 0.051 | 0.011 | 1.6 | iou |
| pet-blotmastiff-a0-d8 | 0.974 | 0.973 | 0.052 | 0.011 | 0.3 | - |
| pet-blotmastiff-a4-d8 | 0.972 | 0.971 | 0.048 | 0.015 | 2.1 | - |
| pet-quillfinch-a0-d8 | 0.946 | 0.964 | 0.155 | 0.009 | 0.8 | iou |
| pet-quillfinch-a4-d8 | 0.917 | 0.963 | 0.143 | 0.009 | 0.6 | iou |
| pet-hatchbeetle-a0-d8 | 0.978 | 0.961 | 0.055 | 0.011 | 1.9 | - |
| pet-hatchbeetle-a4-d8 | 0.969 | 0.959 | 0.061 | 0.009 | 2.1 | iou |
| pet-smudgemoth-a0-d8 | 0.897 | 0.942 | 0.299 | 0.014 | 19.4 | iou, ssim, deltaE |
| pet-smudgemoth-a4-d8 | 0.842 | 0.943 | 0.201 | 0.006 | 0.1 | iou, ssim |
| missile-arrow-a0-d8 | 0.750 | 0.978 | 0.139 | 0.012 | 19.3 | iou, deltaE |
| missile-arrow-a2-d8 | 0.796 | 0.982 | 0.048 | 0.010 | 18.7 | iou, deltaE |
| drop-drop-a0-d8 | 0.753 | 0.950 | 0.268 | 0.010 | 10.2 | iou, ssim, deltaE |
| drop-drop-4-a0-d8 | 0.653 | 0.968 | 0.189 | 0.023 | 32.5 | iou, deltaE |
| creature-mantlet-a0-d14 | 0.987 | 0.987 | 0.040 | 0.014 | 1.7 | - |
| creature-mantlet-a4-d14 | 0.986 | 0.983 | 0.045 | 0.018 | 1.3 | - |
| creature-colossus-a0-d14 | 0.979 | 0.941 | 0.129 | 0.062 | 10.2 | ssim, depth, deltaE |
| creature-colossus-a4-d14 | 0.972 | 0.951 | 0.116 | 0.032 | 3.2 | - |
| creature-gall-a0-d14 | 0.983 | 0.962 | 0.080 | 0.032 | 2.1 | - |
| creature-gall-a4-d14 | 0.985 | 0.975 | 0.055 | 0.007 | 1.4 | - |
| creature-wickmoth-a0-d14 | 0.914 | 0.949 | 0.174 | 0.012 | 8.8 | iou, ssim, deltaE |
| creature-wickmoth-a4-d14 | 0.854 | 0.941 | 0.161 | 0.011 | 2.2 | iou, ssim |
| pose-walk-sproutling | 0.973 | 0.968 | 0.054 | 0.019 | 1.0 | - |
| pose-walk-bristlehog | 0.973 | 0.951 | 0.072 | 0.010 | 5.4 | deltaE |
| pose-walk-shellsnap | 0.955 | 0.925 | 0.133 | 0.019 | 2.9 | iou, ssim |
| pose-walk-blotmastiff | 0.978 | 0.971 | 0.054 | 0.013 | 0.5 | - |
| pose-walk-colossus | 0.966 | 0.942 | 0.200 | 0.087 | 4.0 | iou, ssim, depth, deltaE |
| pose-attack-sproutling | 0.981 | 0.976 | 0.036 | 0.014 | 0.4 | - |
| pose-attack-bristlehog | 0.975 | 0.951 | 0.076 | 0.019 | 9.6 | deltaE |
| pose-attack-shellsnap | 0.957 | 0.933 | 0.087 | 0.018 | 2.4 | iou, ssim |
| pose-attack-blotmastiff | 0.959 | 0.960 | 0.072 | 0.018 | 2.3 | iou |
| pose-attack-colossus | 0.970 | 0.938 | 0.199 | 0.097 | 13.0 | iou, ssim, depth, deltaE |
14 / 42

**Never tuned.** No threshold was moved. The creatures miss mostly on IoU and SSIM, and by one cause:

- **The contour.** The raymarched contour is a band that fades from full ink at 0.5 `w` to nothing at `w`, and `w` has
  a floor of 3 cm (7 px at 8 m): on a figure the size of these it is a soft dark halo that shows whole round a thin part
  (a wing, a fin, an arrow's shaft, a leaf), and the coverage mask takes it as the figure. The hull is a crisp line of the
  same area, about 3 px of ink. The same difference makes the P1 humanoid's outline "harder and darker" than the old
  one; P1's worker is correcting it in `figure-pass.ts`, and the creature pass' hulls are the same constants and take it
  when it lands. The fix that was in this pass' hands: the contour and the half-pixel hit lie 1 / k further out for an SDF
  that returns k times its distance (most creatures: 0.85 or 0.9), which took the sproutling at 8 m from IoU 0.966 to
  0.975 (it passes).
- **Thin things:** the wickmoth (IoU 0.85 to 0.91), smudgemoth (0.84 to 0.90), quillfinch (0.92 to 0.95), the arrow
  (0.75 to 0.80) and the blade and coin drops (0.65 to 0.75) are all halo: their ink is one line of 3 px against a
  band of 7. SSIM stays at 0.93 to 0.97 for them: the picture inside the outline agrees.
- **The cragling** (asked for by name: the pass leaves it raymarched) differs in shape, not in ink (ΔE 52 to 56): its
  lumps' facets depend on the entity seed (the compare's is 0.37, the baked 0).
- **Body tint** (bristlehog ΔE 4.7 to 9.6, colossus 3 to 13 with its boss rim, shellsnap and gall 1 to 3): the lay of the
  body is a little denser than the marched one; the ink noise of `entSurf` is read at the mesh's point, a millimetre from
  the SDF's, and the vertex normals are interpolated. Not looked into further.
- **Depth** (colossus 0.04 to 0.10 m, the cragling 0.05 to 0.06): the soft halo's depth for the colossus, the same cause.
- **Not a miss:** SSIM 0.93 to 0.99 and chamfer under 0.3 px everywhere the line is not the story (the mantlet, gall, the
  blotmastiff, hatchbeetle and shellsnap at 8 m are 0.95 to 0.99 on SSIM).

### Review fixes: lines and colours the metrics do not see

The review of the first version found, in the sample pictures, parts and lines the raymarched figure does not show: a
whole round ear with its own outline on a bristlehog's near side, an arc on a mastiff's shoulder and strokes on its
neck. IoU does not see an extra inner line, so every covered figure was looked at at two angles, raymarched beside meshes
(`apps/web/tools/creature-gallery.mjs`, on the real GPU, under a minute for 100 tiles).
- **Cause, measured:** leaving each of the draws out in turn (the hulls: inner, outline, second stroke) put the ring in the
  outline hull and the arc in the inner hull, not in a seam between parts (the ear is in the head's own mesh). The
  raymarched contour and inner lines read the 3D distance to the union of the figure, so a ray grazing an ear and
  meeting the head behind it sees a near head and draws nothing; a hull compares depth along the ray, where that head is
  far. Fixed with a depth set-back of 3 `w` on the outline hulls and on the inner hull (was 1.5 on the inner), and no
  inner lines on a part the SDF blends into its neighbour (body, head, shell, item, the wisp's puffs). A limb in front of
  a body keeps its inner line.
- **A second error the same look found:** the arrow's shaft was grey and a lantern pole streaked blue: the material is
  read flat per triangle and a long triangle across two materials took its provoking vertex's. Each triangle now takes
  the material most of its corners have (`uniformMaterials`), and the arrow is baked with a fifth of the simplifier's error
  (2 280 level-0 triangles, 23 KB, was 196 and 7 KB).
- **One figure moved to RAYMARCHED_ONLY:** the last frame (a thin frame and panel: a large flat face takes the normals
  of its edge vertices and the boss rim paints it whole). Looked at and left as they are: the wisp's tail (the blend
  between the puffs and the core is lost, a crease and no ring), the wings' flap phase (a 16 to 22 Hz flap: a frozen frame shows another angle).
- **Effect on the compare:** 9 of 42 pass every bar before, 14 after; SSIM rose in every group (creature 0.866 to
  0.987, pet 0.942 to 0.973, missile 0.978 to 0.982), the bristlehog's ΔE halved, the arrow's IoU went from 0.62 to
  0.75 to 0.80. The crowd (above) was measured again after the fixes: the shader and the triangle count changed.

### What is not covered (stays raymarched)

- **By choice** (`RAYMARCHED_ONLY`, `baked/creatures.ts`, each with its reason): the cragling (seed-dependent facets) and
  fifteen figures whose bake leaves large motion unrigged: rubworm, amber matron, undermarker, thread widow, inkwell,
  cellar heart, varnam shroud, gilt kite, blot grandmother, study of flood, of fire and of grief, blot thief, rasp
  mother, draftsword; and the last frame (its thin panel shades wrong). They draw as meshes when asked for by name (the compare harness does).
- **By state:** a monster with its guard up or burrowed (`eExtra` bits 1 and 2): not baked.
- **Not creatures:** the humanoid (P1, P2), worn gear and `gear_item`, story marks and objects, props, terrain, the
  fx pass' bolts, beams and the rank rings (decals, unchanged: they draw under a meshed figure as under a marched one).
- **Level 1 is drawn** (new): under 300 px across a figure uses the bake's 6 mm mesh. P1/P2 noted level 1 of the
  humanoid's hip as a problem; the creatures' level 1 maximum error is 3 to 10 mm and was not looked at figure by figure.

## Baked figure meshes, P1 (issue 338, 2026-12-02)

One figure drawn as meshes: the humanoid in the warden's kit (kit 0, face 0, hair 0, no cloak, no worn gear) from its
baked part meshes, behind the debug flag `__debug.meshFigures(['humanoid'])`
([decisions.md](decisions.md#baked-figure-meshes-p1-one-figure-drawn-as-meshes-issue-338-2026-12-02)).
**Machine:** MacBook (Apple M4, macOS 26.1), Chrome 158.0.8127.89, on mains power; other agents' sessions were open.

### The bake

`pnpm bake:models` (shape `5fe1def4fa2c`; output `.local/bake/models`, the `.glb` copied by hand to
`apps/web/src/assets/models/humanoid-sword.glb`, 161636 bytes, 86006 brotli). Against P0b: the legs are baked whole
(legL / legR 362 / 332 triangles at level 0, worst 2.8 / 3.3 mm, where the owner split left them 0.8 mm rings) and the
hip's worst error at level 0 is 4.2 mm (p99 3.0 mm), not 14.9 mm, after the skirt wave's fix in the SDF. All 12 parts:
11566 / 2338 triangles at level 0 / 1. Level 1 is not drawn: its hip is 46 mm off (a simplifier artefact).

### The compare (kit 0)

**Method:** `pnpm compare:mesh --subset=full --only=turn-k0,hair-00,cloak-0,face-0,helm-off,-k0-` (path `figures`,
the default), headless Chrome on SwiftShader (the harness' renderer), figure cases on a 1152 x 1152 canvas so the crop
is at least 256 px; old is the raymarched figure, new the same frame with the meshes on.

Run on the full kit-0 subset (40 cases; `.local/compare-mesh-p1/latest/report.json`):
- **Self:** 40/40 as expected.
- **Perturbed:** fails 6/6.
- **Mesh:** 40/40 drawn as meshes; 33 pass every default bar (IoU 0.97, SSIM 0.95, chamfer 2 px, depth 0.05 m, ΔE 4).

| Cases                              | IoU          | SSIM        | Ink chamfer px | Depth m     | ΔE        | Pass  |
| ---------------------------------- | ------------ | ----------- | -------------- | ----------- | --------- | ----- |
| Turntable 8 m, a0-a7               | .9718-.9825  | .9678-.9787 | .042-.086      | .014-.024   | 0.95-1.31 | 8/8   |
| Turntable 14 m, a0-a5              | .9784-.9842  | .9723-.9815 | .041-.061      | .015-.021   | 0.90-1.28 | 6/6   |
| Turntable 14 m, a6-a7              | .9779-.9810  | .9735-.9756 | .048-.051      | .012-.014   | 5.36-5.75 | 0/2   |
| Turntable 24 m, a1-a4              | .9713-.9743  | .9915-.9938 | .009-.013      | .014-.019   | 1.98-2.75 | 4/4   |
| Turntable 24 m, a0, a5-a7          | .9665-.9720  | .9905-.9922 | .012-.015      | .011-.018   | 2.56-4.70 | 0/4   |
| Poses idle, walk, attack, cast     | .9706-.9801  | .9590-.9738 | .052-.086      | .013-.021   | 0.83-1.34 | 8/8   |
| Hair, cloak, face, helm (8-24 m)   | .9676-.9842  | .9678-.9938 | .009-.086      | .015-.020   | 1.01-4.70 | 7/8   |

All four poses pass, attack included.

**The task's three bars:**
- SSIM ≥ 0.95 and chamfer ≤ 2 px hold in every case.
- IoU ≥ 0.97 misses only at 24 m, for a0, a6 and a7 at .9665-.9676. `hair-00-d24` is the same picture as `turn-k0-a0-d24`.

Why the bars stay where they are:
- IoU is not scale-invariant. At 24 m the figure is about 100 px tall, so a one-pixel shift along the outline costs about 0.03 IoU.
- The other measures in the same cases say the outline sits in the same place: chamfer is 0.013 px and SSIM 0.99.
- The thresholds were left unchanged so the 8 m and 14 m results keep their meaning.

**ΔE** (not one of the task's bars) misses at 14 m a6-a7 and at some 24 m angles:
- It is the mean colour difference inside the coverage. At small sizes it is dominated by the ink and paper grain on the 1-2 px rim, which the two paths draw at slightly different places.
- The pictures (`docs/playtest/runs/mesh-p1/`, old | new | heat) show no visible change of colour.

The run's one page error is a single 404 resource load. It is most likely `/favicon.ico`, since `compare-harness.html` declares no icon. It happens once per page load, not per case.

### GPU time, link and first draw

**Method:** `node apps/web/tools/shader-bench.mjs --wardens=1 --meshfigs=1 --abfigs=8` (headed Chrome, ANGLE Metal,
the bench town at noon, 1600 x 900, Graphics High, 12 humanoids in the warden's kit, all 12 drawn as meshes). After
the run, the mesh figures off and on in turn, 8 rounds each, in one page: 120 whole frames back to back timed to a
sync (ms a frame), then 60 with the renderer's GPU timers in fence mode (the entity pass's ms). Two runs; the close
row moves the camera to 5 m (a one-off: the bench's camera is at 15.5 m and the game zooms from 7 to 42 m, so 5 m
stands for figures larger on screen than a player's) and the empty row hides every figure. Link
and first draw: separate runs without and with `--meshfigs=1` (a fresh Chrome profile each; the first run of a shader
source is cold below Chrome too, the second warm), from the bench's program table and first frame.

| Entity pass, GPU ms (median of the rounds) | Raymarched | Meshes |
| ------------------------------------------ | ---------: | -----: |
| bench town, run 1                          |      1.649 |  1.640 |
| bench town, run 2                          |      1.683 |  1.626 |
| camera at 5 m                              |      1.766 |  1.574 |
| no figure drawn (grow 0)                   |      1.657 |  1.632 |

| Whole frame, ms (GPU busy, median) | Raymarched | Meshes |
| ---------------------------------- | ---------: | -----: |
| bench town, run 1                  |      8.769 |  8.480 |
| bench town, run 2                  |      8.876 |  8.407 |
| camera at 5 m                      |      8.806 |  8.467 |
| no figure drawn (grow 0)           |      8.482 |  8.317 |

On the M4 the entity pass is almost all fixed cost: 1.65 ms with no figure drawn at all (its targets, cleared and
composited at full size). Twelve figures at the bench's distance add about 0.03 ms raymarched, within the noise, and
nothing measurable as meshes. At 5 m, where the figures fill a good part of the screen, the meshes take 0.19 ms (11 %)
off the pass and bring it back to its floor. The whole-frame gain (0.3 to 0.5 ms) is not all
the figures': the A/B moves the frame by about 0.17 ms with no figure drawn, so read it as 0.15 to 0.3 ms. The
issue's reference GPU (Radeon 780M) was not measured; a GPU with less march throughput should gain more.

| Program (bench, cold / warm run)    | FS KB | Link ready ms | First draw ms             |
| ----------------------------------- | ----: | ------------: | ------------------------- |
| `entity:humanoid` (raymarched)      |  42.2 |    480 / 40   | 463 / 78                  |
| `mesh-figure:humanoid` (P1)         |    27 |    149 / 17   | 87 + 73 / 0.8 + 0.3       |

The mesh program's first frame has six draws (depth, colour, three hulls); its first two each built a pipeline cold
(87 and 73 ms), the rest under 0.2 ms. The first frame took 480 ms raymarched cold and 237 ms with the meshes; warm,
89 and 45 ms. One cold sample each: the cold run is the first of a changed shader source, and the cache below Chrome
keeps it after. With the meshes on, the raymarched humanoid program is still made (a figure the meshes do not cover
needs it), but no longer in the first frame's path of a warden.

### The pattern, for P2 and P3

- **Bake whole what `min` joins, split what `smin` blends.** A part joined to its neighbours by a plain `min` (the
  legs, under the skirt and in the boots) is baked as its own whole taper and the depth test draws the union in any
  pose; parts blended by `smin` (torso, skirt, sleeves) keep P0b's owner split, a cap inside the neighbour.
- **Place in the vertex shader with the SDF's own code.** `SKELETON` and the archetype's pose function run on the same
  instance floats and the figures' time on twos; each part sits in its joint frame (`baked/parts.ts`). Shade in the
  fragment shader with the archetype's own `entSurf` and entities.js's lighting and lays, compiled from the same text
  (`HUMANOID_POSE` / `HUMANOID_SURF`), so a look change reaches both paths.
- **Half a pixel fatter.** The raymarched figure counts a ray within half a pixel as a hit, so push the mesh body out
  by `0.5 pix t` too; at 24 m without it the outline read twice as thick (IoU 0.957, ΔE 11).
- **Lines as hulls.** Outline: back faces pushed out by 0.75 of the contour width `w`, with the SDF's pressure noise.
  Inner lines: front faces pushed out by 0.42 `w` with the depth of the un-pushed surface plus 1.5 `w` (a pushed
  point's own depth inks a grazing blade whole). The second stroke: a 1.275 `w` hull writing depth only, then a 1.75 `w`
  one gated by the same noise. Six draws of one instanced mesh, one program.
- **Level of detail from the bound.** The sprite cache gives a figure under about 60 px one shade lay of two; work out
  the same size from the archetype's bound in the vertex shader. A meshed figure is never sprite-cached.
- **Measure on a large figure.** At a normal distance the march is a small share of the entity pass on an M4; the
  gain shows where figures are large, and on a weaker GPU.

## Mesh terrain with mesh props, P4a with P4b (issue 338, 2026-12-02)

Both debug flags on: the mesh terrain with its shadow map and the baked props, the props casting into the map and
reading it, and no prop SDF marched
([decisions.md](decisions.md#mesh-terrain-with-mesh-props-one-shadow-map-for-both-issue-338-p4a-with-p4b-2026-12-02)).
**Machine:** MacBook (Apple M4, macOS 26.1), Chrome 158 headed, ANGLE Metal, on mains power; other agents' sessions
were open. **Method:** `node apps/web/tools/shader-bench.mjs --mesh=1 --meshprops=1 --ab=8` (the bench town at noon,
1600 × 900, Graphics High; `pnpm bake:props` first): after the run, 120 whole frames back to back (the held frame
dropped, `gl.finish` before and after) with both flags off and both on in turn, 8 rounds each, in one page.
`--abwalk=1` makes every round walk the same 18 m from the same place (the static shadow layer rebuilds twice a round).
23 prop instances in view, 5 draws, 7356 triangles.

### Frame time in town (ms a whole frame, GPU busy)

| Run      | Both off, rounds                        | median | Both on, rounds                         | median |  gain |
| -------- | --------------------------------------- | -----: | --------------------------------------- | -----: | ----: |
| standing | 8.52 8.45 8.38 8.48 8.46 8.82 8.90 8.88 |   8.50 | 6.89 6.78 6.79 6.87 7.00 7.18 7.35 7.25 |   6.94 |  18 % |
| standing | 8.63 8.52 8.44 8.61 8.62 8.91 8.88 8.86 |   8.63 | 6.90 6.85 6.92 6.82 6.97 7.14 7.23 7.33 |   6.94 |  20 % |
| walking  | 8.06 7.99 8.01 8.21 8.48 8.97 8.99 8.96 |   8.48 | 6.92 6.91 7.01 7.30 7.73 7.88 7.93 7.92 |   7.73 |   9 % |
| walking  | 8.03 8.39 8.34 8.64 8.74 8.99 9.00 8.96 |   8.74 | 7.08 7.29 7.42 7.55 7.87 7.86 8.01 7.85 |   7.85 |  10 % |

The mesh terrain alone was 6 % slower than the raymarched pass (above, "Mesh terrain, P4a"); with the props as meshes
too the whole frame is 18 to 20 % shorter standing. Walking keeps about half of that: at 9 m/s (0.15 m a frame,
faster than a player runs, so the static layer rebuilds every 53 frames, a quarter of its 2048² map a frame) the
frames with both on cost about 0.8 ms more than standing, while the raymarched frames cost the same. The rebuild (the
terrain patches and every prop near the focus drawn along the sun) and the patches' changes of detail were not
timed apart. The 780M (the issue's reference) was not measured.

### Link and first draw (`--json`; ready ms is from the request to linked)

| Program                | FS KB | ready ms, cold | first draw ms, cold | first draw ms, warm | with both on        |
| ---------------------- | ----: | -------------: | ------------------: | ------------------: | ------------------- |
| world:high             |  74.3 |             70 |                   – |                   – | the fallback only   |
| mesh:ground            |  22.7 |            418 |                  76 |                 2.1 | drawn               |
| mesh:sky               |  16.5 |            121 |                  35 |                 0.6 | drawn               |
| props:high:map         |  37.7 |            254 |          74 and 119 |                 2.5 | drawn               |
| mesh:shadow:propmesh   |   0.3 |             33 |                  96 |                 0.5 | drawn               |
| mesh:shadow:terrain    |   0.3 |              8 |                 2.8 |                 4.4 | drawn               |
| mesh:props:high        |  64.3 |              – |                   – |                   – | **no longer built** |
| mesh:shadow:props      |  52.9 |              – |                   – |                   – | **no longer built** |
| world:high:mesh        |  74.3 |              – |                   – |                   – | **no longer built** |

The three programs that held the prop SDFs (191 KB of fragment shader between them, ready 258 to 435 ms cold and
first drawn in 88 to 292 ms in the P4a and P4b runs) are not made with both flags on; the programs that replace them are
54.5 KB and link in 254 ms at most, in parallel and without blocking the main thread.

**First frame:** 534 ms with a cold Metal cache for the new programs (their first draws are about 400 ms of it; the
first humanoid draw, 100 to 118 ms, is in every run), against 135 ms with both flags off and 166 ms once the cache is
warm. **A miss: turning both flags on still freezes the first frame about 0.4 s on a cold cache.** Before, the mesh terrain
alone froze 0.57 s and the props alone 0.49 s. Metal keeps the pipelines across Chrome runs, so
only the first run of changed shader source is cold. A ship version draws these programs once, off screen, behind the
loading screen.

### Picture

`shader-bench --shot` (town at noon, M4), pixels off by more than 2 of 255: both on against both off 5.2 % (mean 2.1;
the prop silhouettes and material of P4b, and now the props' map shadows: the lamp's and the well's land on the mesh
ground); both on against the props flag alone 2.2 % (mean 0.7: the shadow map's penumbra against the march's).
`pnpm compare:mesh --only=view --path=terrain` (SwiftShader, 5/5 pass; the props rows are now drawn on the mesh terrain,
against the raymarched picture):

| View    | mesh terrain SSIM / FLIP | terrain and props SSIM / FLIP | ΔE terrain and props |
| ------- | -----------------------: | ----------------------------: | -------------------: |
| town    |          0.9912 / 0.0099 |               0.9676 / 0.0219 |                 0.26 |
| field   |          0.9956 / 0.0063 |               0.9810 / 0.0135 |                 0.09 |
| boss    |          0.9917 / 0.0091 |               0.9622 / 0.0247 |                 0.58 |
| crowd   |          0.9895 / 0.0107 |               0.9665 / 0.0226 |                 0.31 |
| dungeon |          0.9794 / 0.0142 |               0.9702 / 0.0186 |                 0.33 |

## Mesh terrain, P4a (issue 338, 2026-12-02)

The ground as chunked meshes and the sun's shadow from a shadow map, behind `__debug.meshTerrain(true)`
([decisions.md](decisions.md#mesh-terrain-and-a-sun-shadow-map-behind-a-debug-flag-issue-338-p4a-2026-12-02)).
**Machine:** MacBook (Apple M4, macOS 26.1), Chrome 158, ANGLE Metal, on mains power. Other agents' sessions were open.

**Method.** `node apps/web/tools/shader-bench.mjs` (the renderer in a headed Chrome with a new profile: cold shader
cache, the town at noon, 1600 × 900, Graphics High). `--mesh=1` turns the flag on before the first frame. `--ab=8` then
draws 120 whole frames back to back (the held frame dropped each time, `gl.finish` before and after) with the flag off
and on in turn, 8 rounds each, in the same page: the GPU's clock moves too much between two runs (fence timings of one
pass differed by ±20 % between runs of the same build), while the in-page A/B repeats within about 5 %.

### Frame time in town (`--ab=8`, ms a whole frame, GPU busy)

| Path              | Rounds                                                | Median |
| ----------------- | ----------------------------------------------------- | -----: |
| raymarched (base) | 8.75 8.72 8.71 8.92 8.98 9.33 9.57 9.50               |   8.98 |
| mesh terrain      | 9.04 8.85 8.95 8.92 9.49 9.72 9.93 9.86               |   9.49 |

**A miss: the mesh path is about 6 % slower on the M4**, not faster. Where the time goes (medians of `--ab=6` runs with
one part of the mesh path switched off, raymarched / mesh; each pair from one page, before back-face culling):

| Mesh path with                         | raymarched | mesh | what it says                                   |
| -------------------------------------- | ---------: | ---: | ---------------------------------------------- |
| everything                             |       9.17 | 9.72 |                                                |
| no props pass                          |       9.26 | 6.68 | the props pass (a fullscreen march) ≈ 3.0 ms   |
| no ground patches                      |       9.22 | 5.92 | the ground ≈ 3.8 ms                            |
| ground: the walk only, no shading      |       8.64 | 6.68 | the ground's shading ≈ 3 ms                    |
| ground: no shadow-map taps             |       8.92 | 8.01 | the 26 taps ≈ 1.5 ms                           |

Back-face culling then took about 0.3 ms off the mesh path (same picture); skipping the dynamic layer's taps where no
caster stands towards the sun gained nothing measurable and was dropped; the static layer's taps on the ground are
about 0.5 ms. The props pass is the world pass' own march with the ground taken out, so it costs most of what the
world pass did, and the ground is paid on top: the mesh path wins only once the props are meshes too (P4b; without
the props pass the frame is 28 % shorter). The 780M (the issue's reference, 8.8 of 11.9 ms in the world pass) was not
measured.

### Link and first draw (`--json`, cold cache)

| Program               | FS KB | ready ms | first draw ms |
| --------------------- | ----: | -------: | ------------: |
| world:high (base run) |  73.6 |       57 |           3.5 |
| mesh:ground           |  22.2 |      438 |          88.7 |
| mesh:props:high       |  64.2 |      266 |         291.5 |
| mesh:shadow:props     |  52.9 |      435 |          88.4 |
| mesh:shadow:terrain   |   0.3 |      287 |          94.2 |
| mesh:shadow:casters   |   0.3 |      284 |           5.9 |

The mesh programs link in parallel with the others (no main-thread block), but **their first draws freeze the page
for about 0.57 s** on the M4 (Metal builds the pipeline at the first draw). The flag is debug only; before it could
ship, the programs need drawing once off screen while the loading screen is up, as the world pass' are.

### Flag off: `pnpm perf:bench`, base and branch

`pnpm perf:bench` (1440 × 900 at ratio 2, 60 s a scene) on the base (`25d471e1`) and the branch, then
`pnpm perf:compare`: no regression past the thresholds (all six windows 60 fps, frame p99 within 0.16 ms, no frame over
50 ms). The bench does not turn the flag on: it shows only that the default path is unchanged (the renderer's one hook,
`worldAlt`, costs nothing while it is null). The branch's first run failed once in the field (the transfer to
`ow:0:-1` was followed by a re-entry to town; the zone flow, which this branch does not touch); the second passed.

### Picture (`pnpm compare:mesh --only=view --path=terrain`, SwiftShader, 5/5 pass)

| View    |   SSIM |   FLIP | chamfer px |    ΔE |
| ------- | -----: | -----: | ---------: | ----: |
| town    | 0.9912 | 0.0099 |      0.026 | 0.052 |
| field   | 0.9956 | 0.0063 |      0.026 | 0.082 |
| boss    | 0.9917 | 0.0091 |      0.021 | 0.062 |
| crowd   | 0.9895 | 0.0107 |      0.025 | 0.057 |
| dungeon | 0.9794 | 0.0142 |      0.035 | 0.322 |

On the M4 (`shader-bench --shot`, town at noon), 2.0 % of pixels differ from the raymarched picture by more than 2 of
255 (mean 0.6): the shadow map's penumbra on the ground and a figure's shadow edge, the grain on a wall face in the
dungeon, the ink along a ledge.

## Props baked to instanced meshes, P4b (issue 338, 2026-12-02)

The 34 prop SDFs (`vendor/world/props.js`, `endgame-props.js`) baked to one `.glb` a kind (`pnpm bake:props`) and drawn
as instanced meshes behind a **debug flag** (`?meshProps` with `VITE_DEBUG_TOOLS=1`, or `PencilView.setMeshProps`); the
SDF props stay the default. Design: [decisions.md](decisions.md) "Props baked to instanced meshes".

Machine: Apple M4, Chrome 158 headed, ANGLE Metal; the compare images are headless SwiftShader. Bake: 34
kinds in 46 to 80 s (`.local/bake/props/bake.md`; the slower with other work on the machine), 1 to 3 variants a kind (a look at one seed or palette; scale, turn,
tint and sway are instance attributes), 3 levels of detail each.

| Kind (examples)   | Variants | Tris L0 / L1 / L2 | .glb B | brotli B |
| ----------------- | -------- | ----------------- | ------ | -------- |
| tree              | 3        | 1209 / 343 / 123  | 60552  | 36437    |
| pine              | 3        | 689 / 179 / 69    | 43548  | 22449    |
| bush              | 3        | 1036 / 305 / 90   | 54792  | 31227    |
| rock              | 3        | 975 / 323 / 131   | 54464  | 31382    |
| willow            | 3        | 1004 / 275 / 75   | 53528  | 30592    |
| house             | 1        | 166 / 54 / 48     | 9868   | 3012     |
| well              | 1        | 512 / 190 / 108   | 13952  | 7008     |
| campfire          | 1        | 3060 / 874 / 282  | 40432  | 30001    |
| **all 34**        |          |                   | 862820 | 477322   |

The other 26 kinds are in `bake.md`. **Download for a zone:** only the kinds a zone places. One biome's own props are
77 to 146 kB brotli (a forest of tree, birch, bush, rock and stump 138 kB; the swamp with willow 127 kB; the
crystal highlands 77 kB); all 19 kinds the biome tables use, 376 kB; the 15 site and structure kinds (house, well,
stall, lamp, ...) about 100 kB more. The debug flag loads all 34 up front (0.48 MB brotli); a ship version would load by kind. Not measured: decode
time a kind and a first visit over a throttled network (P0b's glb-against-raw numbers are the nearest).

**Draw cost** (`shader-bench.mjs --angle=metal`, the bench town, high graphics, 120 walking frames of `view.profile`;
23 prop instances in view, 5 draws, 7356 triangles; 4 runs each, SDF and mesh interleaved). The mesh props draw
inside the world pass' timer slot, so the world pass ms is the whole of the props' cost:

| World pass GPU ms | run 1 | run 2 | run 3 | run 4 | median |
| ----------------- | ----- | ----- | ----- | ----- | ------ |
| props as SDF      | 9.05  | 9.89  | 9.61  | 7.84  | 9.33   |
| props as meshes   | 6.42  | 7.52  | 7.49  | 5.90  | 6.95   |

About 25 % less on this scene, but the runs spread by 2 ms (the other passes moved by as much between runs: this
machine is not quiet), so read it as "no worse, probably 1.5 to 3 ms better". The scene is sparse; a dense forest
should favour meshes more (a mesh pays by triangles on screen, the march pays by the steps of every pixel that nears
a prop), but that is not measured.

**Compile and first draw** (same runs; main thread blocked 0 ms in all):

| | SDF | mesh |
| --- | --- | --- |
| world program link | 34 to 51 ms (`world:high`) | the same, plus `world:high:mesh` 28 ms warm (258 to 287 ms cold) and `props:high` 60 to 63 ms warm (385 to 481 ms cold) |
| first draw of the world program | 1 to 4 ms | 1.8 to 1.9 ms warm; 197 to 224 ms on the runs after a cold Metal cache |
| first draw of the props pass | – | 1.4 ms warm; 72 + 123 ms on a cold run (two slow draws, the first of each pipeline) |
| first frame | 66 to 131 ms | 55 to 63 ms warm; 486 to 596 ms cold |

The cold figures are the first mesh run of each batch (2 of 5 runs; the other three were warm, though every run used a
fresh Chrome profile): the program's pipeline is built on its first draw and something below Chrome keeps it after. A ship version would draw one frame of the props off screen while
the zone loads. **The world shader link time did not fall:** the mesh world program still holds every prop SDF,
because `shadowMarch` marches them for the shadows. With P4a's mesh terrain on too, `world:*:mesh` is not built at
all (the section "Mesh terrain with mesh props" above).

**Compare** (`pnpm compare:mesh --only=props,view-town,view-field,view-boss`, SwiftShader 640x360, old = SDF,
new = mesh; `.local/compare-mesh/latest/report.html`). Self test 23 of 23, perturbed fails 2 of 2. Each prop case is one
prop alone in an empty 5 x 5 cells, no figure near it (a figure hides a small prop, and the player's see-through
reveal changes the SDF's drawing near a house or a tree); the camera is on the prop's cell. Two angles a kind
(a1 / a5); the town, field and boss views are the real world with its props and figures.

| Case                    | SSIM          | FLIP          | max dE |
| ----------------------- | ------------- | ------------- | ------ |
| view-town               | 0.974         | 0.017         | 0.3    |
| view-field              | 0.985         | 0.011         | 0.0    |
| view-boss               | 0.967         | 0.021         | 0.6    |
| tree                    | 0.981 / 0.968 | 0.017 / 0.035 | 0.3    |
| pine                    | 0.965 / 0.961 | 0.021 / 0.039 | 0.3    |
| bush                    | 0.990 / 0.974 | 0.010 / 0.029 | 0.3    |
| rock                    | 0.990 / 0.971 | 0.013 / 0.033 | 0.4    |
| willow                  | 0.976 / 0.962 | 0.020 / 0.038 | 0.3    |
| cairn                   | 0.992 / 0.975 | 0.009 / 0.029 | 0.3    |
| campfire                | 0.988 / 0.972 | 0.010 / 0.030 | 0.3    |
| crystal                 | 0.989 / 0.973 | 0.010 / 0.029 | 0.3    |
| well                    | 0.958 / 0.947 | 0.038 / 0.052 | 1.2    |
| house                   | 0.920 / 0.916 | 0.052 / 0.070 | 1.9    |

Silhouettes match (chamfer at most 0.15 px everywhere). The house is the worst: its SDF is cut off along a cell edge
(cells are 4 units; the march tests only the prop of the ray's own cell, so a house wider than a cell is clipped), and
the mesh shows the whole house with its chimney and windows. The well differs in the same way, less. Not yet
confirmed by moving the prop inside one cell, so read the house and well numbers as a defect of the SDF render, not
of the mesh.

**Triangle budget, islands and ridges** (a note from the owner's Blender sheet). *Willow* was 2901 triangles a variant
(8704 for its three), 2 to 3 times any other kind, from the canopy's ripples (a 7 cm sine) at the 0.25 % error the
other kinds use; its levels now take 2.4 times the error (`SETTINGS.lodScale`), 1004 / 275 / 75 triangles (the file half the
size, 53.5 kB), and the compare shows no change that a person sees (SSIM 0.976 / 0.962). Campfire (3060, one
variant, six shells of flame) is the largest left; it was not asked for. *Tiny shells:* the bake counts connected
shells and now drops any smaller than 2.5 voxels across (`dropIslands`); none were found: every kind but willow
(2: the trunk and the canopy) and campfire (6) is a single shell, so the contours are not islands. *Ridges:* the share
of edges whose faces meet at more than 40 degrees is 0.2 to 5.3 % at level 0 for tree, bush, rock, cairn and
haystack (willow 8 %: its ripples), so they are not a mesh of micro-ridges; level 2 reaches 4 to 27 %, as a coarse
mesh does. The props pass draws no hull and no crease line (the lines of a mesh prop are the post pass' ink of
the g-buffer, as the SDF's are), so none of this costs ink; the willow and bush pictures show no extra lines. *Haystack:* its SDF is
`sdEllipsoid` of 0.95 x 0.92 x 0.95 cut at the ground, a near-sphere (a dome): its 1248 triangles at level 0 are
more than a sphere needs, and its levels 1 and 2 (392 and 142) show it.

**Misses and limits** (what the flag does not do yet):

- **No inked hull.** The post pass draws the ink from the g-buffer id and distance, which the mesh pass writes, but
  the hull (the outline the gear pass grows from `_OUTLINE`) is not made for props; the lines come only from the
  post pass.
- **No prop shadows** on the ground or on each other: a mesh prop gets the terrain's shadow only. A shadow map is P4a
  (with the mesh terrain on too, the props cast and receive it: "Mesh terrain with mesh props" above).
- **Flat material per vertex**: the SDF's `mat_*` is evaluated at the baked surface point, not per pixel, so fine
  texture in the SDF (the roof's shingles, bark grain) is smoothed to the vertex density.
- **Static animation kinds**: reeds, windmill sails, flames and orbs animate by `uTime` inside the SDF; the bake strips
  it, so they are at rest (the sway of trees and bushes is the vertex shader's).
- **Story props** are entity archetypes, not prop SDFs; they are not covered.
- The vertex shader writes depth per vertex (planar), an approximation for a large triangle meeting the ground.

## Baked creatures, pets and missiles, P3 part 1 (issue 338, 2026-12-02)

The bake half of phase P3 ([decisions.md](decisions.md) "Baked creatures, pets and missiles"). Nothing is drawn from
the meshes yet (P1's drawing pattern is not on the base), so the perf bench, `perf:compare` and the first-draw numbers
do not apply; the pass GPU ms, first-draw freeze and link time rows of the P3 PR are the drawing part's.

**Machine and method.** Mac, Apple M4, macOS 15.5, headless Chrome 157.0.8103.81 on `ANGLE Metal Renderer: Apple M4`,
Node 24. `pnpm bake:creatures --blender=/opt/homebrew/bin/blender --reps=3` (the whole run took 3 min 12 s with the
Blender checks): 51 models, 170 parts, the same pipeline as P0b (GPU field on a voxel grid per part, Surface Nets,
meshoptimizer to level 0 at 1.5 mm and level 1 at 6 mm), with the grid step from the part's size (the longest side over
150, between 4 and 8 mm, or the rig's own: 3 mm for the arrow's 17 mm shaft). **Bake ms** is a model's parts, the median
of 3 runs each (one part is baked once before to warm up), and in brackets the worst part; the P0 budget was about 50 ms
a part in a worker: 48 of 170 parts miss it (the largest, the
undermarker's body, takes 377 ms; the mean is 48 ms), which does not matter while
the meshes are baked offline and shipped, and would if they were baked in the browser on first use.
**Max error** is the field's |distance| over its slope at every vertex and at each triangle's centroid and edge
midpoints of level 0, where the part shows (outside the figure or in what it owns), away from its caps; **p99** its
99th percentile. The slope is the gradient's length from the normal's four taps (at least 0.25): several creature terms
are scaled (`d * 0.85`, a cap `* 0.68`), so plain |d| would read low (the humanoid's slope is about 1, so P0b's numbers
stand). **Posed** is the new check: level 0's vertices are placed by the rig's part frames under each of seven poses
(idle, two walk phases, attack, cast, hurt, lunge; `uTime` set so the idle sway and flaps are off rest) and the SDF is
probed there; the number is how far a vertex floats *outside* the posed figure (inside it is hidden by what covers it).
**Cap poke** is the same for the vertices on a part's cap, which sit inside the neighbouring part at rest and must stay
inside it.

| Model | Parts | Triangles L0 / L1 | .glb KB (brotli) | Bake ms (worst part) | Max error L0 (mm) | p99 L0 (mm) | Posed, worst of 7 poses (mm) | Cap poke (mm) |
| ----- | ----- | ----------------- | ---------------- | -------------------- | ----------------- | ----------- | --------------------------- | ------------- |
| sproutling | 6 | 4464 / 872 | 66.7 (33.5) | 176 (123) | 3.2 | 2.3 | 0.6 | 1.8 |
| puffcap | 5 | 4938 / 956 | 65.6 (36.3) | 143 (104) | 5.7 | 2.9 | 7.2 | 6.4 |
| bristlehog | 6 | 7106 / 1234 | 88.7 (49.7) | 217 (102) | 10.9 | 2.7 | 72.7 | 22.0 |
| wisp | 8 | 7536 / 942 | 97.1 (49.0) | 151 (67) | 3.2 | 2.3 | 36.7 | 36.4 |
| cragling | 5 | 10258 / 1350 | 102.4 (60.7) | 260 (83) | 6.1 | 3.0 | 4.3 | 2.3 |
| shellsnap | 11 | 7856 / 1422 | 119.0 (58.9) | 195 (69) | 5.1 | 4.1 | 52.0 | 18.8 |
| drop-coin | 1 | 302 / 94 | 8.3 (3.7) | 22 (22) | 3.7 | 2.7 | 0.0 | 0.0 |
| drop-sack | 1 | 1094 / 276 | 15.4 (9.9) | 29 (29) | 2.7 | 2.1 | 1.9 | 0.0 |
| drop-flask | 1 | 866 / 198 | 13.1 (7.9) | 24 (24) | 2.8 | 2.2 | 2.1 | 0.0 |
| drop-gem | 1 | 148 / 12 | 6.6 (2.1) | 19 (19) | 4.2 | 2.6 | 0.0 | 0.0 |
| drop-blade | 1 | 262 / 84 | 7.8 (3.3) | 12 (12) | 5.3 | 3.3 | 1.5 | 0.0 |
| drop-mace | 1 | 466 / 84 | 9.3 (4.6) | 15 (15) | 2.8 | 2.0 | 1.2 | 0.0 |
| drop-armor | 1 | 814 / 202 | 12.6 (7.7) | 22 (22) | 8.7 | 2.3 | 5.6 | 0.0 |
| drop-ring | 1 | 696 / 184 | 11.8 (6.9) | 11 (11) | 4.2 | 2.2 | 1.4 | 0.0 |
| drop-shield | 1 | 300 / 82 | 8.1 (3.6) | 20 (20) | 10.1 | 3.4 | 1.0 | 0.0 |
| arrow | 1 | 2280 / 444 | 23.1 (16.0) | 27 (27) | 5.1 | 3.2 | 2.3 | 0.0 |
| blotmastiff | 7 | 12906 / 1700 | 131.8 (76.6) | 228 (69) | 4.9 | 2.8 | 62.7 | 33.0 |
| quillfinch | 3 | 1804 / 338 | 29.7 (14.9) | 43 (21) | 8.5 | 4.3 | 1.4 | 0.6 |
| hatchbeetle | 10 | 5240 / 1068 | 92.1 (40.7) | 147 (68) | 4.2 | 2.8 | 15.6 | 5.0 |
| smudgemoth | 3 | 1966 / 316 | 31.3 (16.0) | 72 (29) | 9.3 | 6.6 | 3.7 | 1.3 |
| scrawlhorn | 6 | 7683 / 1320 | 89.6 (51.1) | 151 (50) | 3.3 | 2.3 | 101.6 | 122.1 |
| wickmoth | 3 | 4668 / 814 | 53.1 (34.5) | 99 (41) | 9.5 | 5.4 | 7.2 | 1.5 |
| needlewife | 1 | 3384 / 854 | 32.5 (23.9) | 71 (71) | 14.5 | 4.6 | 47.4 | 0.0 |
| rubworm | 1 | 2362 / 590 | 25.4 (17.9) | 50 (50) | 4.0 | 2.1 | 89.3 | 0.0 |
| midge | 3 | 2844 / 506 | 38.6 (22.9) | 71 (50) | 10.6 | 7.3 | 2.7 | 1.3 |
| mantlet | 3 | 2756 / 628 | 38.5 (21.7) | 92 (61) | 5.3 | 2.5 | 4.4 | 1.4 |
| old_hog | 6 | 19046 / 2794 | 173.3 (109.5) | 322 (120) | 11.3 | 4.5 | 109.0 | 113.1 |
| amber_matron | 1 | 11776 / 2042 | 97.1 (77.6) | 331 (331) | 15.1 | 3.3 | 116.5 | 0.0 |
| hush_poser | 1 | 3144 / 558 | 30.4 (22.6) | 69 (69) | 7.5 | 3.7 | 84.2 | 0.0 |
| lantern_mother | 4 | 5506 / 1194 | 64.9 (41.6) | 144 (120) | 13.1 | 5.7 | 12.2 | 0.0 |
| gall | 5 | 12828 / 2010 | 124.1 (77.8) | 346 (178) | 8.5 | 2.8 | 26.9 | 2.1 |
| undermarker | 1 | 15262 / 2746 | 123.2 (97.7) | 377 (377) | 14.6 | 3.5 | 111.6 | 0.0 |
| thread_widow | 1 | 14300 / 2082 | 113.3 (90.6) | 280 (280) | 13.5 | 3.2 | 90.4 | 0.0 |
| last_frame | 7 | 9462 / 1568 | 109.6 (62.3) | 275 (109) | 13.3 | 3.5 | 9.6 | 1.6 |
| inkwell | 5 | 16978 / 2806 | 157.0 (105.4) | 441 (258) | 14.3 | 7.2 | 79.5 | 3.0 |
| cellar_heart | 3 | 3530 / 834 | 45.2 (27.7) | 96 (81) | 5.2 | 2.6 | 110.7 | 9.5 |
| varnam_shroud | 3 | 6714 / 1419 | 71.9 (48.2) | 301 (202) | 12.6 | 4.1 | 89.8 | 4.7 |
| pourer | 3 | 8189 / 1556 | 80.7 (54.7) | 220 (190) | 10.7 | 2.9 | 19.1 | 0.6 |
| gilt_kite | 1 | 3136 / 576 | 30.3 (22.5) | 68 (68) | 6.3 | 2.6 | 685.5 | 0.0 |
| blot_grandmother | 3 | 13358 / 2144 | 118.7 (78.6) | 258 (188) | 4.6 | 2.5 | 173.4 | 25.6 |
| colossus | 7 | 29020 / 4620 | 254.7 (160.9) | 606 (238) | 11.3 | 2.8 | 11.1 | 9.2 |
| rasp_mother | 1 | 7526 / 1020 | 61.8 (48.8) | 150 (150) | 10.8 | 3.9 | 361.7 | 0.0 |
| pumice_gutter | 5 | 18340 / 2834 | 166.1 (107.3) | 365 (230) | 5.1 | 2.4 | 95.3 | 23.9 |
| study_flood | 1 | 9472 / 1976 | 81.7 (64.9) | 271 (271) | 15.9 | 5.4 | 101.0 | 0.0 |
| study_fire | 3 | 8585 / 1290 | 81.0 (52.6) | 177 (139) | 22.3 | 4.3 | 779.4 | 74.4 |
| study_grief | 1 | 3798 / 746 | 36.0 (27.5) | 93 (93) | 15.1 | 7.7 | 120.3 | 0.0 |
| study_road | 3 | 4792 / 902 | 52.1 (33.0) | 140 (105) | 6.6 | 3.9 | 99.9 | 2.5 |
| study_pumice | 5 | 11656 / 1918 | 116.0 (71.2) | 214 (124) | 6.9 | 2.5 | 64.7 | 12.1 |
| blot_thief | 3 | 4022 / 832 | 49.2 (31.1) | 118 (102) | 8.9 | 2.7 | 144.2 | 20.1 |
| draftsword | 3 | 5556 / 1016 | 59.5 (39.5) | 89 (62) | 21.1 | 7.7 | 628.1 | 3.1 |
| draftbow | 3 | 6006 / 1094 | 63.0 (42.6) | 86 (60) | 21.1 | 9.1 | 210.6 | 3.1 |
| **all 51** | 170 | **344917 / 58747** | **3563** (2257) | **8195** | | | | |

Read the posed column by model:

- **Exact or close (up to about 12 mm, most a few mm):** the arrow, the drops, sproutling (0.6 mm), the cragling,
  quillfinch, smudgemoth, wickmoth, midge, mantlet, puffcap, the lantern mother (with her three lights), last frame and
  colossus (with arms and hands).
- **Walk on stretched legs, about 15 to 35 mm:** a leg is one piece from hip to foot that turns and stretches, so a
  round thick leg elongates its rounded end (gall's, the pourer's), and a leg that bends at the knee (shellsnap,
  hatchbeetle) is straightened. The bristlehog's 73 mm is its SDF: it cuts a leg at the plane `z = 0` of its quadrant
  when the leg swings to the middle, where a rigid leg crosses it.
- **Large, listed as not rigged (`still` in each model's extras):** the flames and drips of the study of fire, the
  gilt kite and the grandmother (their parts move with the clock), the legs some figures write out by hand
  (amber matron, thread widow, undermarker), the rubworm's segments, the sword arm of the draftsword, the bow of the
  draftbow, rasp mother's arm, the cellar heart's pulse, the pouring spout and the study of flood's and grief's
  bits. A head dipping with the lunge (scrawlhorn, old hog: 0.12 to 0.17 m) leaves its cap showing (122 and 113 mm).
  The wisp's tail puffs follow the SDF but meet the core as plain spheres where the SDF blends them (a 0.12 smooth
  minimum): 37 mm.

| Model | idle | walk-a | walk-b | attack | cast | hurt | lunge |
| ----- | ---- | ------ | ------ | ------ | ---- | ---- | ----- |
| bristlehog | 21 | 73 | 19 | 17 | 6 | 26 | 16 |
| wisp | 21 | 33 | 32 | 37 | 29 | 26 | 16 |
| shellsnap | 7 | 29 | 27 | 52 | 3 | 12 | 12 |
| blotmastiff | 8 | 49 | 28 | 22 | 63 | 37 | 9 |
| scrawlhorn | 3 | 3 | 3 | 74 | 3 | 3 | 102 |
| old_hog | 7 | 7 | 7 | 72 | 7 | 7 | 109 |
| blot_grandmother | 173 | 121 | 72 | 31 | 157 | 50 | 37 |
| pumice_gutter | 5 | 36 | 47 | 44 | 16 | 5 | 95 |
| study_fire | 211 | 418 | 216 | 541 | 394 | 779 | 160 |
| draftsword | 9 | 9 | 9 | 628 | 263 | 9 | 628 |
| gilt_kite | 686 | 445 | 478 | 199 | 356 | 272 | 54 |
| rasp_mother | 9 | 9 | 9 | 203 | 9 | 9 | 362 |
| sproutling | 0 | 0 | 1 | 1 | 1 | 0 | 0 |
| puffcap | 5 | 7 | 6 | 6 | 5 | 6 | 6 |
| colossus | 11 | 7 | 11 | 11 | 11 | 11 | 11 |
| gall | 5 | 27 | 16 | 5 | 5 | 5 | 5 |
| last_frame | 10 | 10 | 10 | 10 | 10 | 10 | 10 |

Totals: 344917 level 0 and 58747 level 1 triangles in all; the shipped `.glb` files are 3563 KB in all (2257 KB brotli), from
7 KB (the arrow) to 255 KB (the colossus). Level 0 runs from 150 triangles (a gem) to 1 100 (a sack), 4 500 to 10 300 for a
critter, 1 800 to 12 900 for a pet and 2 400 to 29 000 for a monster or boss, against the humanoid's 12 000; level 1
(6 mm) from 12 to 4 600. Level 0 is as strict as the humanoid's 1.5 mm, which a figure drawn a few hundred pixels tall
does not need: the drawing phase picks its level (or a coarser one) by distance. The meshopt decode of a model is
about a millisecond (P0b: 1.2 ms for the humanoid's 164 KB).

Read back through `baked/model.ts` (`readBakedGlb`, in Node) against the baked arrays: position error 1.4e-04
(quantization, 14 bits), normals 0.38°. Blender 5.3
(`apps/web/tools/bake/check-glb.py`, headless) opens the plain `.glb` of all 51 models with twice the parts as meshes
(both levels) and the same level 0 triangle count. The bake's own shaders link in 9 ms on average (13 at most), for a
field and a probe program of the archetype's own GLSL. A side by side of the raymarched pictures (`pnpm compare:mesh`,
the new `creature`, `pet`, `missile`, `drop` and `pose` cases) and the baked meshes in Blender (Workbench shading, not
the pencil look): [docs/playtest/runs/bake-creatures/sheet.png](playtest/runs/bake-creatures/sheet.png), made by
`apps/web/tools/bake/preview-glb.py`.

## Baked figure meshes, P0b (issue 338, 2026-12-02)

The bake prototype and the file format choice ([decisions.md](decisions.md) "Baked figure meshes"). Nothing is drawn
from it yet, so the perf bench and `perf:compare` do not apply.

**Machine and method.** Mac, Apple M4, macOS 26.1, headless Chrome 158.0.8127.89 on `ANGLE Metal Renderer: Apple
M4`, Node 24. `pnpm bake:models --blender=/opt/homebrew/bin/blender` (default 21 bench runs per form), shape
`a8f9af185bcb`: the humanoid, plain look with the sword. **Bake ms** per part is the GPU field (one draw per slice and
one read back), Surface Nets, two simplifications, the probe and building the vertices; one part is baked once before
to warm up. **Surface error** is the SDF's |distance| probed at every vertex and at each triangle's centroid and edge
midpoints of a level, where the part shows (outside the figure or in what it owns), away from its caps. The bench is
`fetch` (`no-store`) of the file from a local server, the read into the gear layout (`baked/model.ts`), upload of
level 0 and a draw with a one-pixel read back; warm is the median of runs 2 to 21. The network rows use Chrome's
network emulation (download and RTT as named), 6 runs each.

| Part      | Voxel (m) | Grid      | Bake ms   | Triangles L0 / L1 | Max error L0 / L1 (mm) | p99 L0 (mm) |
| --------- | --------- | --------- | --------- | ----------------- | ---------------------- | ----------- |
| head      | 0.01      | 83×84×95  | 49.0      | 3252 / 710        | 3.78 / 10.57           | 2.45        |
| chest     | 0.008     | 63×53×90  | 24.9      | 2206 / 372        | 2.98 / 9.31            | 2.35        |
| hip       | 0.008     | 65×40×63  | 22.1      | 1270 / 222        | 14.93 / 12.35          | 10.19       |
| armL      | 0.006     | 39×73×40  | 14.1      | 452 / 74          | 2.49 / 7.13            | 2.15        |
| armR      | 0.006     | 39×73×40  | 11.7      | 554 / 96          | 2.41 / 6.87            | 2.41        |
| handL     | 0.006     | 41×38×41  | 5.1       | 466 / 90          | 2.43 / 8.39            | 2.13        |
| handR     | 0.006     | 41×38×41  | 6.3       | 504 / 92          | 2.43 / 8.39            | 2.02        |
| legL      | 0.006     | 35×28×35  | 6.2       | 458 / 54          | 0.08 / 0.05            | 0.08        |
| legR      | 0.006     | 32×28×35  | 5.7       | 484 / 64          | 0.78 / 0.00            | 0.78        |
| footL     | 0.006     | 43×75×58  | 23.9      | 874 / 200         | 2.80 / 8.91            | 2.19        |
| footR     | 0.006     | 43×76×58  | 18.0      | 868 / 198         | 2.89 / 8.11            | 2.09        |
| blade     | 0.004     | 85×256×43 | 20.6      | 592 / 108         | 2.38 / 8.25            | 2.00        |
| **all 12** |          |           | **207.5** | **11980 / 2280**  |                        |             |

Every part is within the 50 ms budget (head 45 to 55 ms over four runs, the rest under 32 ms; mean 17 ms). The legs
show little: the skirt covers most of them. The hip's 15 mm is the SDF, not the mesh ([decisions.md](decisions.md));
P1 fixed it in the SDF (4.2 mm, below).

| File                        | Bytes  | gzip   | brotli |
| --------------------------- | ------ | ------ | ------ |
| humanoid-sword.glb (meshopt) | 163668 | 93104  | 86640  |
| humanoid-sword.plain.glb    | 430176 | 248677 | 206270 |
| humanoid-sword.bin (raw)    | 435568 | 256414 | 203814 |

| Form, local server | Fetch ms | Decode ms | First draw ms | Total ms (warm) | Total ms (first run) |
| ------------------ | -------- | --------- | ------------- | --------------- | -------------------- |
| glb                | 1.0      | 1.5       | 1.0           | 3.5             | 12.2                 |
| glb, brotli        | 1.6      | 1.2       | 1.0           | 3.9             | 5.0                  |
| raw                | 0.9      | 0.1       | 0.9           | 1.8             | 2.3                  |
| raw, brotli        | 2.8      | 0.1       | 0.9           | 3.8             | 3.6                  |

The first glb run includes the meshopt decoder's WebAssembly start (once per page). Warm totals move by about 1 ms
between runs; the decode column is steady.

| First visit, network | glb, brotli: total ms | raw, brotli: total ms |
| -------------------- | --------------------- | --------------------- |
| 5 Mbit/s, 80 ms      | 232.8                 | 418.9                 |
| 20 Mbit/s, 40 ms     | 92.8                  | 135.5                 |
| 100 Mbit/s, 10 ms    | 24.8                  | 33.2                  |

Read back against the baked arrays: glb position error 3.7e-5 (quantization, 14 bits), normals 0.37°; plain glb and
raw within float32 (normals 0.04°: they are renormalized). Blender 5.3 (`apps/web/tools/bake/check-glb.py`) opens both glb forms with the same 24 meshes and triangle
counts (it skips the quantized `_OUTLINE`, an int8 custom attribute).

## Baked humanoid looks, P2 part 1 (issue 338, 2026-12-02)

Every humanoid look baked into part meshes ([decisions.md](decisions.md) "Baked humanoid looks"). Nothing draws them
yet (P1's one-figure path has not merged), so the perf bench and `perf:compare` do not apply.

**Machine and method.** Mac, Apple M4, macOS, headless Chrome 157 on `ANGLE Metal Renderer: Apple M4`, Node 24.
`pnpm bake:humanoid --ship=1 --blender=/opt/homebrew/bin/blender` (11 bench runs per file), shapes body
`294b2fb68be7`, hair `ec682da2bc16`, kits `1ec8dab447ee`, cloaks `59ed2577656e`. **Bake ms** per part is
the GPU field (one draw per slice and one read back), Surface Nets, two simplifications, the probe and building the
vertices; one part is baked once before to warm up. **Bytes** are the part alone in a meshopt-compressed, quantized
`.glb` (the shipped form). **Max error** is the part field's |distance| probed at every vertex and at each triangle's
centroid and edge midpoints of a level, away from the caps (the same measure as P0b). Voxel in mm. The bake ms of the 58 parts add up to 1.36 s; with the page transfers
(base64 over the debugging protocol) they take 6.2 s wall clock, and the whole run with the look check, the bench, the
network emulation and Blender about 80 s.

| Part | Voxel | Bake ms | Tris L0 / L1 | Bytes L0 / L1 | Max error L0 / L1 (mm) | p99 L0 (mm) |
| ---- | ----- | ------- | ------------ | ------------- | ---------------------- | ----------- |
| head | 10 | 27.8 | 1962 / 480 | 14317 / 3777 | 2.59 / 8.53 | 2.07 |
| chest | 8 | 10.0 | 822 / 176 | 6122 / 1530 | 2.66 / 4.81 | 2.50 |
| hip | 8 | 12.1 | 1260 / 236 | 9228 / 1977 | 14.93 / 14.52 | 10.19 |
| hipRobe | 8 | 19.1 | 1220 / 242 | 8915 / 2020 | 17.72 / 12.00 | 9.06 |
| armL | 6 | 8.9 | 460 / 96 | 3505 / 960 | 2.72 / 6.79 | 2.02 |
| armR | 6 | 10.0 | 454 / 76 | 3477 / 804 | 2.68 / 6.93 | 2.20 |
| handL | 6 | 5.0 | 466 / 90 | 3676 / 885 | 2.43 / 8.39 | 2.13 |
| handR | 6 | 4.6 | 456 / 86 | 3621 / 872 | 2.35 / 9.14 | 2.13 |
| legL | 6 | 4.1 | 458 / 54 | 3592 / 650 | 0.08 / 0.05 | 0.08 |
| legR | 6 | 5.5 | 484 / 64 | 3770 / 731 | 0.78 / 0.00 | 0.78 |
| footL | 6 | 13.1 | 874 / 200 | 6489 / 1723 | 2.80 / 8.91 | 2.19 |
| footR | 6 | 12.5 | 868 / 198 | 6496 / 1717 | 2.89 / 8.11 | 2.09 |
| legTallL | 6 | 3.1 | 200 / 24 | 1712 / 422 | 0.00 / 0.00 | 0.00 |
| legTallR | 6 | 2.8 | 216 / 22 | 1802 / 416 | 0.00 / 0.00 | 0.00 |
| footTallL | 6 | 10.5 | 926 / 194 | 6882 / 1682 | 2.58 / 8.78 | 2.07 |
| footTallR | 6 | 10.5 | 908 / 186 | 6786 / 1586 | 3.08 / 9.77 | 2.01 |
| hair0 | 10 | 26.5 | 1860 / 400 | 13477 / 3204 | 4.29 / 11.45 | 2.66 |
| hair0Tail | 10 | 27.0 | 2102 / 464 | 15183 / 3664 | 4.29 / 9.83 | 2.75 |
| hair0Bare | 10 | 28.3 | 1948 / 420 | 13976 / 3369 | 4.24 / 10.55 | 2.61 |
| hair1 | 10 | 23.9 | 1834 / 408 | 13333 / 3233 | 4.12 / 10.07 | 2.59 |
| hair2 | 10 | 30.9 | 2228 / 510 | 15945 / 4004 | 4.38 / 9.30 | 2.56 |
| hair3 | 10 | 27.1 | 2208 / 490 | 16033 / 3861 | 3.97 / 9.16 | 2.52 |
| hair3Helm | 10 | 27.2 | 1948 / 420 | 13976 / 3369 | 4.24 / 10.55 | 2.61 |
| hair4 | 10 | 33.0 | 3444 / 788 | 24325 / 6011 | 3.69 / 13.75 | 2.61 |
| hair5 | 10 | 32.2 | 3966 / 772 | 28364 / 5917 | 3.70 / 9.79 | 2.26 |
| hair6 | 10 | 18.2 | 1346 / 304 | 9867 / 2486 | 4.07 / 10.19 | 2.55 |
| hair7 | 10 | 28.2 | 2038 / 486 | 14710 / 3822 | 4.30 / 10.46 | 2.27 |
| cloak1 | 5 | 26.5 | 408 / 50 | 3048 / 622 | 2.02 / 5.40 | 1.56 |
| cloak2 | 5 | 46.8 | 480 / 58 | 3576 / 637 | 1.77 / 3.92 | 1.47 |
| cloak3 | 5 | 40.4 | 610 / 70 | 4489 / 769 | 3.38 / 6.06 | 1.55 |
| cloak4 | 5 | 46.9 | 480 / 58 | 3576 / 637 | 1.77 / 3.92 | 1.47 |
| cloak2Robe | 5 | 51.1 | 568 / 72 | 4127 / 772 | 2.09 / 3.83 | 1.38 |
| cloak3Robe | 5 | 49.5 | 616 / 70 | 4539 / 768 | 2.93 / 8.18 | 1.53 |
| cloak4Robe | 5 | 51.6 | 568 / 72 | 4127 / 772 | 2.09 / 3.83 | 1.38 |
| k0Scarf | 6 | 17.7 | 1172 / 300 | 8677 / 2453 | 3.11 / 9.75 | 2.00 |
| k0Blade | 4 | 22.3 | 422 / 104 | 3166 / 983 | 2.87 / 10.59 | 2.12 |
| k0Blade2 | 4 | 32.8 | 460 / 122 | 3343 / 1053 | 6.18 / 16.25 | 2.80 |
| k0Shield | 8 | 9.6 | 350 / 72 | 2730 / 775 | 3.88 / 7.49 | 3.32 |
| k1Hat | 8 | 36.6 | 2068 / 286 | 14172 / 2274 | 4.27 / 8.81 | 4.13 |
| k1Cap | 8 | 16.0 | 988 / 240 | 7314 / 2008 | 3.46 / 11.05 | 2.21 |
| k1Apron | 8 | 6.7 | 172 / 48 | 1477 / 603 | 2.60 / 7.76 | 2.37 |
| k2Hood | 8 | 48.4 | 2110 / 498 | 15158 / 3916 | 2.93 / 11.27 | 2.05 |
| k2Mantle | 8 | 34.0 | 1246 / 322 | 9017 / 2602 | 3.05 / 9.15 | 2.12 |
| k2Staff | 5 | 23.2 | 588 / 144 | 4165 / 1264 | 2.68 / 9.06 | 2.10 |
| k3Hood | 8 | 47.4 | 2014 / 470 | 14529 / 3694 | 2.84 / 10.13 | 2.11 |
| k3Cowl | 8 | 16.7 | 818 / 204 | 6176 / 1755 | 2.76 / 9.35 | 2.10 |
| k3Bow | 5 | 16.7 | 628 / 144 | 4581 / 1290 | 3.33 / 10.40 | 2.19 |
| k3String | 2.5 | 10.6 | 44 / 6 | 567 / 334 | 2.42 / 5.75 | 2.42 |
| k3Dagger | 4 | 8.9 | 184 / 38 | 1503 / 547 | 2.49 / 6.96 | 2.18 |
| k5Cap | 6 | 43.4 | 1374 / 292 | 9949 / 2436 | 2.99 / 9.24 | 2.10 |
| k5Strap | 5 | 7.4 | 238 / 30 | 1962 / 488 | 1.80 / 5.68 | 1.71 |
| k5HipBag | 5 | 10.6 | 358 / 92 | 2864 / 955 | 2.61 / 6.10 | 2.42 |
| k5Quill | 4 | 32.3 | 530 / 148 | 3879 / 1293 | 3.63 / 8.00 | 2.13 |
| k5Pot | 4 | 7.7 | 304 / 60 | 2506 / 728 | 2.91 / 7.65 | 2.17 |
| k6Hat | 6 | 99.8 | 2230 / 480 | 16041 / 3784 | 5.86 / 20.24 | 2.02 |
| k6Strap | 5 | 6.2 | 198 / 24 | 1691 / 420 | 2.15 / 13.05 | 1.91 |
| k6HipBag | 5 | 13.6 | 310 / 80 | 2463 / 828 | 2.57 / 13.73 | 2.02 |
| k6Lash | 4 | 12.2 | 354 / 72 | 2777 / 789 | 3.14 / 12.40 | 2.15 |

Every part is within the 50 ms budget except the Tamer's hat (about 100 ms: a 175 x 138 x 175 grid for the brim). The hips' 15
and 18 mm are the SDF, as in P0b (the hem wave has no direction on the skirt's axis); every other part is within 4.4 mm
except the two-handed blade (6.2 mm) and the Tamer's hat (5.9 mm).

| Set | Parts | Bake ms | Tris L0 / L1 | .glb bytes | gzip | brotli | Worst max error L0 (mm) |
| --- | ----- | ------- | ------------ | ---------- | ---- | ------ | ----------------------- |
| body | 16 | 160 | 12034 / 2424 | 183432 | 96966 | 89875 | 17.72 |
| hair | 11 | 303 | 24922 / 5462 | 250400 | 180067 | 168607 | 4.38 |
| cloaks | 7 | 313 | 3730 / 450 | 46848 | 23220 | 21487 | 3.38 |
| kits | 24 | 581 | 19160 / 4276 | 287260 | 162663 | 152271 | 6.18 |
| **all** | 58 | 1356 | 59846 / 12612 | **767940** | **462916** | **432240** | |

A figure wears 12 to 18 parts, **10 294 to 16 480 triangles** at level 0 and at most 3 586 at level 1, in the 68 looks
below (P0b's one look: 11 980). The whole download is **768 KB** (463 KB gzip, 432 KB brotli) for the four files; a
zone needs `body` first (90 KB brotli), and `hair`, `kits` and `cloaks` only for the looks in it.

| Set, local server | Fetch ms | Decode ms | First draw ms | Total ms (warm) | Total ms (first run) |
| ----------------- | -------- | --------- | ------------- | --------------- | -------------------- |
| body | 1.4 | 1.4 | 0.9 | 3.8 | 3.8 |
| hair | 2.7 | 2.0 | 1.2 | 5.7 | 7.6 |
| cloaks | 0.6 | 0.4 | 0.5 | 1.5 | 1.3 |
| kits | 2.9 | 2.1 | 1.0 | 6.3 | 7.3 |

| First visit, network (each file alone, brotli) | Total ms per file |
| ---------------------------------------------- | ----------------- |
| 5 Mbit/s, 80 ms | body 235, hair 359, kits 334, cloaks 125 |
| 20 Mbit/s, 40 ms | body 86, hair 116, kits 112, cloaks 56 |
| 100 Mbit/s, 10 ms | body 26, hair 32, kits 31, cloaks 16 |

**Does a look's set of parts make the figure?** For 68 looks (every kit with and without a helm and gear, all 8
hair styles on three kits, all 4 cloaks on three kits, every gear flag) `bake:humanoid` takes the parts the look table
(`baked/humanoid-looks.ts`) names, puts them at their rest frames and compares them with the SDF figure of that look
(`eSpare` and kit, every material). *Coverage*: the figure's surface (sign changes of its distance on a 15 mm grid,
placed by interpolation, about 40 000 points a look) against the nearest triangle: **worst 7.54 mm**, p99 at most
2.60 mm and at most 0.13 % of a look's surface more than 5 mm from a triangle (level 1: worst
14.07 mm). *Excess*: the meshes' own points outside the figure: 3.62 mm
at most for every part but the hips, whose 10 to 12 mm are the SDF's skirt axis again. The check found two faults on
the way, both fixed: the hood cut at a plane too high (a hole of 18 mm at the blend with the mantle), and the staff
below the coarse box.

Read back against the baked arrays: glb position error at most 6.3e-5 (quantization, 14 bits), normals 0.38°; plain glb
within float32 (0.03°). Blender 5.3 (`apps/web/tools/bake/check-glb.py`) opens all 8 files (4 sets, meshopt and plain)
with every part and level, the same triangle counts as the bake.

## Zone changes: the stall on entering a zone (2026-12-01)

The first change into a zone froze the picture on Windows. Fix: [decisions.md](decisions.md) "A cold zone change".

**Machine and method.** Windows mini PC, Ryzen 9 8945HS, Radeon 780M (driver 32.0.21030.2001), Windows 11 Pro 26200,
headed Chrome 158.0.8127.88 on `ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11)`,
1600 x 900 at pixel ratio 1; Postgres and Redis in Podman, API and game server native over loopback. Not a quiet
machine (other agent sessions open). `E2E_RELEASE=1 pnpm e2e zone-change --headed` (new): a new browser profile each
run (Chrome's shader cache empty; the AMD driver's own cache is not cleared), a new hero's entry from the hero list,
then a level 30 Warden through Larkmeadow, Kitefield, Hearthmere, Larkmeadow, Hoarwood and Hoarwood's dungeon by the
real transfer. **On screen** is from the transfer to the new zone being visible: the later of the hero's first frame,
the end of any long frame that began by then, and the overlay going. Records:
`docs/playtest/runs/zone-change/{before,after,after-no-preload}/`. Base is `e2bc5cb0` with only the timing marks added.

### Where the time went (base)

| Part of a first change | Measured | How |
| --- | --- | --- |
| Fetch | the ticket call, 25-90 ms. No asset is fetched or decoded: figures, ground and sound are made in the page. The new sim worker's first message came 15-19 ms after it was made (debug-server run) | API call times, `Worker` wrapper |
| Figure link (ANGLE's threads) | about 0.8 s for a zone with one new figure, with the old zone's last picture up | `warmed` mark: the warm-up draws as soon as the program is linked |
| Figure first draw (GPU process) | the one frame of 0.70-0.80 s: no script in its long animation frame, nothing in the page's WebGL calls | frame gaps, LoAF, hitch log |
| Texture upload | the ground's `texSubImage2D` calls, 1-3 ms of main-thread time in all | WebGL call timing (debug-server run) |
| Scene and ground build | engine up 15-20 ms after the warm-up, the hero in a frame about 15 ms later; ground generation about 100 ms of script over some 30 frames (2 chunks a frame), no long frame from it | marks, a V8 CPU profile |
| HUD | no long frame with HUD script | LoAF |
| Dungeon | **13.2 s** of warm-up: a dungeon warmed every figure in the game (32 more first draws; long frames up to 2.0 s) | marks, hitch log |

A first run against **debug** servers read 3.3-3.4 s for the same first changes: about 1.7 s of that was the debug
game server building the new zone's room (`zone room started` in its log). With optimized servers, as deployed, that
wait is not there. `smooth-play`, which earlier sections timed zone changes with, runs debug servers
too, so its first-change times include it.

### Before and after

Milliseconds to the new zone on screen; two runs where two are given.

| Change | Before | After | After, compiles ahead off (1 run) | Longest frame, before / after |
| --- | --: | --: | --: | --: |
| First into Larkmeadow | 1731, 1683 | **895, 947** | 1732 | 767-800 / 700-717 |
| First into Kitefield | 1517, 1578 | **1032, 1046** | 1713 | 700-733 / 683 |
| First into the dungeon | 15 221 (1 run) | **1833, 1893** | 1951 | 2017 / 717-733 |
| First into Hoarwood (nothing new to build) | 81 (1 run) | 66, 71 | 81 | under 50 |
| Later changes | 49-60 | 60-71 | 64, 67 | one of 217 before; none in the two `after` runs (one of 83 with compiles ahead off) |

- **Rebased** onto `a237dbc0` (with #317, #318 and #319), one more run: Larkmeadow 918, Kitefield 1063, the dungeon
  1873, the others 66-68; no frame over 34 ms in any stay. In the 5 s after the third change, already on screen, one
  frame of 150 ms (the base had its 217 ms one on the same change in one run). Its cause was not looked into.
- **The long frame that is left** is the new figure's first draw, one call in the GPU process. The page cannot paint
  through it. What stays on the screen is now the overlay: a CDP screencast of an `after` run shows it held through the
  freeze ([overworld](playtest/runs/zone-change/after/held-overworld.jpg),
  [dungeon](playtest/runs/zone-change/after/held-dungeon.jpg)). Before, it was the old zone's last picture.
- **Compiles ahead** take the link out of the next change (about 0.7-0.8 s) when the player stayed long enough: 8 s,
  then about a second a figure. A change made sooner, or to a zone that is not beside the last, is as in the "off"
  column. The dungeon has none (its door's theme is not looked at ahead).
- **In play** no frame over 34 ms came in any 30 s stay after a change, with the compiles ahead on (seven stays in each
  of two runs) or off. The hero stood still; combat during a compile was not measured.
- **Quick changes** show no overlay. An early build showed it for 47 ms when a ticket took 246 ms; it now stays down
  once the zone is in view.
- **ANGLE's OpenGL back end** (`E2E_CHROME_ARGS=--use-angle=gl`, the same machine, standing in for a Mac or a phone;
  one run, 5 s stays): every change on screen in 62-154 ms, no frame over 50 ms, no overlay. Its hero-list entry, 8 s
  after the list showed, had frames of 0.9-1.35 s while 48 figures were first drawn. That loop is unchanged: slicing it
  by script time was tried and did nothing (the loop's script fits one 8 ms slice, the cost is in the GPU process). No
  base run was made for that entry.

### Not covered

The hero list's entry (issue #309; about 0.5 s here after 8 s on the list, with a 283 ms frame, the same before and
after). A new hero who goes straight in, before the title has warmed anything: the Windows check's 3.4 s script frame
came on such an entry, and was neither reproduced nor changed here. Lairs, rifts and arenas were not played (their
lists have a unit test). A real network, a real Mac or phone, Intel or NVIDIA GPUs, Edge, Firefox, Safari.

## Remote entities under jitter (2026-12-01)

Occasional stutter of monsters and other players: the client drew remote entities a fixed 2 ticks behind the ping
clock's server tick, with no extrapolation, so one late snapshot froze them and the next made them jump. Fixed by the
arrival-based `RenderClock` (jitter-sized delay), bounded extrapolation and a blend back
([mmo.md §9.3](specs/mmo.md)).

**Method.** `cargo test -p rb_sim_netcode --test zone_jitter -- --nocapture` (Apple M4, macOS; the result is
deterministic, seed 52, and does not depend on the machine). A scripted server sends `ZoneDelta`s of 8 monsters
walking known piecewise-linear paths at 5 units/s (a heading every 2 s, every 4th segment standing) at 20 Hz, and
Pongs to the client's Pings, through one ordered TCP-like stream: each message arrives 40 ms + uniform jitter late,
never before the one sent earlier, and on the gap links a lost segment holds the stream 200 to 400 ms (one every 5 s
on average). A real `ZoneClient` gets each message at its arrival time, `advance`s and `sample`s at 60 frames a
second; 60 s are measured after 3 s of warm-up. Per frame and entity: **error** is the drawn position against the
true position at the render tick (units); a **stall** is a frame where the monster truly moved more than 0.04 but
was drawn moving less than 0.004 (% of moving frames); a **snap** is a frame whose drawn move is more than 0.25 off
the true move (per minute per entity); **delay** is server time minus render tick.

Before (fixed 2 ticks + RTT/2 behind the ping clock, no extrapolation):

| link | error mean / p99 / max (units) | stalled frames % | snaps / min / entity | render delay ms |
| --- | --- | --- | --- | --- |
| clean (0–5 ms) | 0.002 / 0.006 / 0.006 | 0.00 | 0.00 | 140 |
| jitter 0–150 ms | 0.046 / 0.352 / 0.461 | 26.95 | 85.53 | 161 |
| 0–30 ms + 200–400 ms gaps / 5 s | 0.014 / 0.553 / 1.366 | 2.95 | 7.37 | 142 |
| 0–150 ms + gaps / 5 s | 0.057 / 0.521 / 1.297 | 28.62 | 86.58 | 159 |

After (`RenderClock` delay `clamp(1.25 + 3·jitter/dt, 1.25, 4)` ticks, extrapolation ≤ 200 ms then hold, blend
back at about 120 ms):

| link | error mean / p99 / max (units) | stalled frames % | snaps / min / entity | render delay ms |
| --- | --- | --- | --- | --- |
| clean (0–5 ms) | 0.002 / 0.006 / 0.006 | 0.00 | 0.00 | 108 |
| jitter 0–150 ms | 0.002 / 0.007 / 0.074 | 0.00 | 0.00 | 244 |
| 0–30 ms + 200–400 ms gaps / 5 s | 0.003 / 0.056 / 0.353 | 0.27 | 0.00 | 148 |
| 0–150 ms + gaps / 5 s | 0.002 / 0.007 / 0.011 | 0.00 | 0.00 | 247 |

- On a clean link the delay drops by 32 ms (1.25 ticks after the arrival instead of 2 ticks + RTT/2).
- Under heavy jitter the delay rises by about 85 ms. The clock pays that delay to remove the 27 % stalled frames. The
  delay is capped at 4 ticks (200 ms past an on-time arrival).
- What is left on the gap link is the hold after 200 ms of extrapolation: a 400 ms hold still stops a walker for up
  to 200 ms, then the blend brings it back without a snap.
- Cost: `ZReplica::sample` stays one pass over the live ids with fixed per-id arrays sized in `new`. It runs one
  more pose lookup per entity only on the frame after late data arrives. `server_to_client_loopback_replicates_predicts_and_does_not_allocate`
  still passes. Not measured in the browser (no `pnpm perf:bench` run): the change is a few float operations per
  entity per worker tick.
- Not addressed: the server's byte budget can skip an entity for a tick (priority accumulator). The client now bridges
  that skip by extrapolation, but it is a separate source of stalls on crowded screens.

## macOS: "it stutters now and then" (2026-12-01)

The Mac half of the check in the Windows section below: the **client only**, on macOS. **No recurring or periodic hitch
was found.** Single long frames did come, a few in half an hour, with no period and no cause named for the long ones.
No code changed.

**Machine.** Mac mini Mac16,10 (Apple M4, 10 cores, 16 GB), macOS 26.1 (Darwin 25.1.0), AC power. Headed Chrome
158.0.8127.38, `ANGLE (Apple, ANGLE Metal Renderer: Apple M4)`, under `caffeinate`, about 09:45 to 11:20. Node 24.22.1,
pnpm 10.34.8. Postgres and Redis in Podman; API and game server native, over loopback. This was not a quiet machine:
agent sessions, an editor, Orca and another project's containers were open (load average about 3 to 6). Edge is not
installed, so `smooth-play` ran Chrome only (`SMOOTH_CHANNELS=chrome`). Safari and Firefox were not run.

**Build.** `main` at `a41282c4`, the production web bundle with the debug kit (see the Windows section for how it
differs from the live build). `main` moved on during the runs; the later commits were not measured.

### Perf bench, two rounds

`pnpm perf:bench` (1440 × 900 at ratio 2, 60 s a scene after 10 s). All 12 windows (town, field and boss at Low and
Auto, twice): **no frame over 50 ms, no long task, no Auto scale step or resize**. fps average 60, p5 59–60, frame p95
17.2–18.4 ms, p99 17.5–18.6 ms, longest frame 25.1 ms.
[Round 1](playtest/runs/perf-bench/stutter-mac-r1/bench.md),
[round 2](playtest/runs/perf-bench/stutter-mac-r2/bench.md).

### `smooth-play`

[Data](playtest/runs/smooth-play/stutter-mac/smooth.json): 5 minutes of play a visit, 1600 × 900, the default Graphics
(Low). Frames during zone changes are counted apart.

| Visit | Frames in play | Over 50 / 100 ms | The frames: time since page start (s), length (ms) | Sign-in usable (s) |
| --- | --: | --: | --- | --: |
| cold profile | 16 947 | 2 / 1 | 21.2: 50; 37.7: 217 | 1.46 |
| warm | 10 674 | 1 / 1 | 171.2: 167 | 0.41 |

- No figure program was first drawn in play (only the minimap, the held frame's paper and the post composite).
- The three long animation frames had no script. For the 217 ms one the hitch log also saw the JS heap shrink by
  2.4 MB, which it treats as a hint only; neither of the other two had that.
- One zone change in the cold visit had a frame over 50 ms (worst 184 ms); none in the warm one (worst 19 ms).
- **Miss, not looked into:** in the warm visit one transfer to Kitefield (`ow:1:-1`) did not reach a ticking zone within
  120 s (the log has a change to `ow:0:0` at about the time of the request). The Windows run and the issue 168 section
  saw this transfer fail too. The warm row has fewer frames because of the wait.

### Longer field sessions

A temporary flow (not committed): a level 30 Tamer in gear and god mode walking in Larkmeadow with the camera turning,
three more monsters of the next type spawned every 20 s and skills cast for 10 s of each 20 s. 1440 × 900 at ratio 2.
[`sessions.json`](playtest/runs/stutter-watch-mac/sessions.json) has every frame gap over 25 ms. Times are from the
window's start.

| Session (Graphics) | Seconds measured | Frames | Gaps over 50 ms: time (s), length (ms) |
| --- | --: | --: | --- |
| untraced (Low) | 300 | 17 969 | 3.1: 404; 80.8: 142 |
| untraced, the same page right after (Auto) | 300 | 18 000 | none (longest 31) |
| traced in 20 s chunks (Low) | 482 | 28 949 | 170.3: 54 |
| traced in 20 s chunks (Low) | 729 | 43 545 | seven: one of 2473 at 67.3 s, six of 56–90 |

- **Untraced, all runs:** about 30 minutes of measured play (bench 12, `smooth-play` about 8, field 10) had 5 frames
  over 50 ms (one of them 50.0 ms), 4 of them over 100 ms (142–404 ms). Their times show no period. The Windows
  section's early pair (two frames about 0.3 s apart) was not seen.
- The two long ones in the field had no long task, and their long animation frames had no script and 0 ms of blocking
  time. The hitch log saw no first draw by the game and no Auto change. This is the same shape as the 348 ms gap noted
  under "Skill effects: final compare" below.
- **None of the frames over 100 ms of the untraced runs was caught in a trace, so their cause is not known.** "No script"
  does not by itself prove that the GPU process or the compositor held them.
- The traced sessions cost more (Chrome CPU 52–57 % against 24–26 % untraced), so their counts are not compared with the
  others. The 2473 ms gap in the last one came with no long task, long animation frame or hitch-log entry, as when Chrome
  stops drawing a page (a covered window, say); that was not confirmed, and its trace chunk was not kept.

**What the traces of shorter gaps show** (four gaps, 47–73 ms between animation frames, categories `gpu`, `viz`, `cc`
and the DevTools timeline; more for the first):

- In two (49 and 73 ms) no thread of any process had a task over 19 ms: the main thread and the GPU process' main thread
  were mostly idle. The first had a display-link callback about 6 ms late, the second a 19 ms one on the compositor
  thread.
- In one (48 ms) a 40 ms main-thread frame task started late in the gap; no single call inside it explains the time.
- In one (65 ms) a canvas `pointermove` took 31 ms, 30 of them a forced style recalculation and layout:
  `normPointer` (`features/mmo/mmo-zone.ts`, from `onMove`) reads `canvas.getBoundingClientRect()`. The recalculation
  took 23 ms for 247 elements, where the same trace's others have a median of 0.13 ms and a p99 of 1.25 ms (the next
  longest, for about as many elements, 2.4 ms). The read only brings forward work that was already waiting, and it was
  slow once. It was left as it is.

### A cause these frame times cannot see: late updates (from the code, not measured)

A player may call it lag when frames are on time and the others in the world stand still, then jump. The client draws
them at the estimated server tick minus half the minimum round trip minus `INTERP_TICKS` (2 ticks, 100 ms at 20 Hz;
`ZoneClient::advance`, `crates/sim/netcode/src/zone/client.rs`), and `ZReplica::sample` (`zone/replica.rs`) clamps to
the newest frame it holds, with no extrapolation. The delay has no term for jitter (the measured jitter goes to the
input lead only). So an update that is later than the best round trip by more than the margin left (50 to 100 ms: the
100 ms less the wait for the next tick) holds every other entity in place. On a WebSocket, a lost TCP segment on a path
with a longer round trip than that can do it. The own hero is predicted and keeps moving. All runs here were on
loopback, so none of them tests this.

### What this does not cover

A real network and a busy live server, sessions over 12 minutes, a quiet machine, a laptop on battery, a 120 Hz display,
Intel Macs, Safari, Firefox, phones. Real players' frames over 50 and 100 ms a minute are in the anonymous performance
reports (`rb_bin_cli perf summary`); they were not read for this check.

## Windows: "it stutters now and then" (2026-12-01)

Players said the game hitches every so often. This is the **client on native Windows** only (no WSL for the game or the
browser); the server is checked separately, and the Mac is a separate run. **No recurring or periodic hitch was found.**
One repeatable pair of hitches was traced to Chrome compiling its own pipelines for drawing the page. No code changed.

**Machine.** Windows mini PC, Windows 11 Pro 26200, Ryzen 9 8945HS (8 cores, 16 threads), Radeon 780M (integrated,
driver 32.0.21030.2001), 31 GB, a 1920 × 1080 60 Hz display, power plan Balanced. Chrome 158.0.8127.88 (and Edge
157.0.4341.46 in `smooth-play`), headed, `ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0,
D3D11)`. Node 24.22.1, pnpm 10.34.8. Postgres and Redis in Podman; API and game server native. Idle agent and browser
processes were open (total CPU 10–20 % in a 10 s sample before the runs).

**Build.** `main` at `a41282c4`, the production web bundle with the debug kit. Live's web was `a42208f0` with a server
equal in sim to `1243150f`. The sim, wasm and content crates and `content/` do not differ between those two, so the two
live builds do not disagree about the sim. `a41282c4` adds one sim change on top (#302).

### Perf bench, two rounds

`pnpm perf:bench` (1440 × 900 at ratio 1, 60 s a scene after 10 s). All 12 windows (town, field and boss at Low and
Auto, twice): **no frame over 50 ms and no long task**. fps average 59.8–60, frame p95 17.1–17.5 ms, p99 17.5–19.2 ms,
longest frame 28.4 ms; no Auto scale step or resize inside a window. Heap growth in a window was at most 0.5 MB in
round 1. [Round 1](playtest/runs/perf-bench/stutter-win-r1/bench.md),
[round 2](playtest/runs/perf-bench/stutter-win-r2/bench.md); `perf:compare` of the two flags nothing.

### `smooth-play`

[Report](playtest/runs/smooth-play/stutter-win/report.md): about 5 minutes of play a visit. Graphics is the default
(Low).

| Browser, visit | Frames in play | Over 50 / 100 ms | Worst (ms) | Zone changes, first into each / later (s) |
| --- | --: | --: | --: | --- |
| Chrome, cold profile | 16 286 | 4 / 2 | 150 | up to 3.7 / 0.63–0.76 |
| Chrome, warm | 9 036 | 0 / 0 | 33 | 0.65–0.74 / 0.63–0.76 |
| Edge, cold profile | 9 946 | 1 / 0 | 67 | up to 1.5 / 0.53–0.83 |
| Edge, warm | 16 251 | 2 / 0 | 67 | 0.63–0.64 / 0.62–0.75 |

- No figure program was first drawn in play (only the minimap, the held frame's paper and the post composite).
- The hitch log has 0.8–3.4 s main-thread frames at zone changes in the cold visits. The flow counts zone changes apart
  from play.
- The sign-in card was usable after 25.9 s (Chrome) and 34.0 s (Edge) cold, 2.5 and 2.7 s warm.
- **Miss, not looked into:** three transfers to Kitefield (`ow:1:-1`) did not reach a ticking zone within 120 s
  (Chrome warm twice, Edge cold once). The issue 168 section below saw the same. Nothing here says whether the cause is
  in the client, the server or the flow.

### Longer field sessions

A temporary flow (not committed): a level 30 Glossator in god mode walking a loop in Larkmeadow, fighting the monsters
met there, the camera turned every 9 s, 1440 × 900 at ratio 1. A new browser profile per run. It recorded every pair of
drawn frames more than 34 ms apart ([`sessions.json`](playtest/runs/stutter-watch/sessions.json)). Times are from the
window's start, 10 s after the setting was applied.

| Session (Graphics) | Minutes | Frames | The pair: time (s), length (ms) | Other gaps over 50 ms |
| --- | --: | --: | --- | --- |
| plain (Low) | 5 | 17 997 | 57.1 / 57.4: 56, 131 | 133 ms at 147.4 s |
| plain, the same page right after (Auto) | 5 | 18 002 | none | none |
| traced in chunks (Low) | 8 | 28 838 | 55.0 / 55.2: 85, 162 | none |
| traced in chunks (Low) | 4 | 14 538 | 70.9 / 71.2: 57, 153 | none |
| traced, with Skia and Dawn categories (Low) | 3 | 10 838 | 54.0 / 54.2: 86, 156 | none |
| pipeline events traced throughout (Low) | 5 | 17 964 | 54.0 / 54.2: 59, 136 | 687 ms at 111.7 s |

- **No period.** The pair came once in each of the five new-profile Low sessions, 54–71 s in. `smooth-play`'s cold
  Chrome visit had the same shape (83 and 150 ms, 0.28 s apart, 46 s after the page started); its warm visits did not
  have it in play.
- In the sessions with detail, no long task; the long animation frames for these gaps had no script and 0 ms of
  blocking time. The hitch log saw no first draw by the game and no Auto change.
- **Not explained:** the 133 ms gap at 147 s (not traced), and the 687 ms one (no script, no pipeline compile near it;
  seen only in the run that traced for 5 minutes without a break).
- Loopback networking, in the sessions with net stats: no resync, 1 snap in all (the last session), 2–11 corrections a
  session. This says nothing about a real network.

### The cause of the pair: Chrome's page rasterizer, not the game's renderer

In the chunked traces, the GPU process' main thread sits in a `RendererRasterWorker` flush
(`RasterDecoderImpl::DoEndRasterCHROMIUM::Flush`, or Graphite's `addRenderPass`) for each of the two stalls, and the
game's WebGL command buffers wait behind it. Inside it Skia Graphite, which draws the page's HTML, calls
`createGraphicsPipeline`, and Dawn compiles the shaders with FXC:

| Stall | Pipelines Chrome made (shortened names) | FXC (ms) |
| --- | --- | --- |
| first | `CoverBoundsRenderStep` + `LinearGradient4` + dither | 8 + 62 |
| second | `AnalyticRRectRenderStep` + `LinearGradient4` + dither; MSAA `AnalyticRRectRenderStep` + `HardwareImage` | 39 + 88 |

(FXC times from the last session.) In that 5-minute session FXC ran **4 times, 197 ms in all, all inside the pair**.
The other four pipelines (one at 2 s, three after the pair) took about 1 ms or less each to create and had no FXC run.

- **Likely trigger, not proven:** the HUD. `LinearGradient4` is what a two-colour hard-stop gradient looks like, and the
  HUD hatches with `repeating-linear-gradient` in many places (`features/world/styles/ui.css`: `.slot .cool` the
  cooldown sweep, `.bar.hp i`, `.bar.xp i`, `.np .mini i`; `styles/game.css`; `features/mmo/mmo.css`). Just before the
  stalls Chrome painted the status bars, the hotbar and `.cool`, but it had painted those elements before. The trace
  does not say which element or shape asked for the new pipeline. No game function is on the stack.
- **Probably once per browser profile** (inferred: Chrome keeps compiled GPU shaders on disk, and the warm visits did
  not show the pair). A restart on the same profile was not traced, and neither was what a Chrome or driver update does.
- **No fix.** It is two hitches of about 60 and 150 ms early in a profile's play. Removing it would mean drawing the
  right gradient shapes behind the loading screen or dropping the hatching, and neither is shown to work. It does not
  account for a stutter that keeps coming back.

### What this does not cover

These runs do not reproduce what players describe as coming back every so often. Not measured: a real network (server
distance, jitter, loss; the stack was loopback), a busy live server and other players, sessions over 8 minutes, a
weaker or older GPU, a laptop on battery, display scaling (ratio 1.25–2) in these runs, a 120 Hz or faster display,
Firefox, phones. The anonymous performance reports (`POST /perf/reports`, [client.md](specs/client.md) §12.4) carry
real players' frames over 50 and 100 ms a minute with their GPU and browser, and are the next place to look.

## Skill effects: final compare (issue 209, 2026-12-01)

The final bench of the effect build plan ([skill-effects.md](content/skill-effects.md) §7, with the §6.4 rule: frame
p95, long frames and allocations per frame must not get worse). All five effect PRs are in. **No performance regression
that comes from the effects was found.** The compare changed no game code. The allocation rule is not met (below); a
later change took `Math.hypot` and written module `let` fractions out of two effect files, and its one allocation run is
under "Heap and allocations".

**Builds.** Head `a2e9d670` (`wave/2026-12-01` with #287) against two bases:

- `ff0946f1`, before the first effect PR. The range also holds the class kit PRs (#277, #278, #280), #279, #285 and
  #287, so it is not the effects alone. This base also got #279's debug-only code (`clearDrops`, a longer hitch log),
  which the head's flow needs.
- `80b6bfae`, right after #279 (held frames, adaptive scale and other renderer fixes): the effect recipes without
  #279's renderer changes.

**Method.** The head's `perf-bench` flow for every build, with the production bundle, as in "Perf bench" below. Mac mini
Mac16,10 (Apple M4, 10 cores, 16 GB, Darwin 25.1.0, AC power), headed Chrome 158.0.8127.38, ANGLE Metal, 1440 × 900 at
ratio 2, 10 s to settle and 60 s a scene, under `caffeinate`, about 05:57 to 07:23. Rounds 1 and 2 ran all three scenes
at Low and Auto (`PERF_HEAP=1 PERF_PASSES=1 PERF_SHOTS=1`); rounds 3 and 4 reran field and boss, because rows were noisy
(`PERF_ONLY=field,boss PERF_HEAP=1`). The order of the builds changed between rounds. One more run per build sampled
allocations (`PERF_ONLY=boss PERF_GRAPHICS=low PERF_ALLOC=1 E2E_MINIFY=0`). `bench.json` says "local changes" for the
two new switches (and the debug code on `ff0946f1`). The load average at the start of a run was about 2.5 to 4.3: idle
agent sessions, Orca, Chrome and the Podman VM (with another project's idle containers). A process list taken after the
`ff0946f1` round 4 fight run showed an unrelated editor process at about 95 % of one core; it may have touched that run
or the `80b6bfae` run after it.

Artifacts: `playtest/runs/perf-bench/issue-209-final-<before|after279|head>-<1|2|fight-3|fight-4|alloc>/`
(`before` is `ff0946f1`, `after279` is `80b6bfae`).

### `perf:compare`

| Round | `ff0946f1` → head | `80b6bfae` → head |
| --- | --- | --- |
| 1 | [no regression](playtest/runs/perf-bench/issue-209-final-before-vs-head-1.md) | [1 flag](playtest/runs/perf-bench/issue-209-final-after279-vs-head-1.md): Auto boss GPU W 2.77 → 4.61 |
| 2 | [3 flags](playtest/runs/perf-bench/issue-209-final-before-vs-head-2.md), CPU %: Low field 17 → 27.4, Low boss 32.2 → 47.7, Auto town 13.6 → 23.6 | [1 flag](playtest/runs/perf-bench/issue-209-final-after279-vs-head-2.md): Low boss CPU % 34.7 → 47.7 |
| 3 (field, boss) | [no regression](playtest/runs/perf-bench/issue-209-final-before-vs-head-3.md) | [no regression](playtest/runs/perf-bench/issue-209-final-after279-vs-head-3.md) |
| 4 (field, boss) | [1 flag](playtest/runs/perf-bench/issue-209-final-before-vs-head-4.md): Auto boss GPU W 12 → 16.54 | [2 flags](playtest/runs/perf-bench/issue-209-final-after279-vs-head-4.md): Auto boss GPU % 85.4 → 99.9, GPU W 5.49 → 16.54 |

No flag is on frame time, fps, long frames or long tasks, and no flag showed in more than two rounds against one base.
CPU % and GPU flags also come up between two runs of one build: `80b6bfae` round 1 against round 2 has Auto field GPU W
2.45 → 6.67 and Auto boss GPU % 84 → 92.6, W 2.77 → 12.86; the head has Low field CPU % 17 → 27.4 and Auto boss GPU W
4.61 → 8.13.

### Boss fight, every run

Values are rounds 1, 2, 3, 4.

| Graphics, number | `ff0946f1` | `80b6bfae` | head |
| --- | --- | --- | --- |
| Low, fps avg | 60 in all | 60 in all | 60 in all |
| Low, frame p95 ms | 18.32, 18.54, 18.03, 18.21 | 18.29, 18.23, 18.36, 18.34 | 18.38, 18.37, 18.24, 18.34 |
| Low, frame p99 ms | 18.69, 18.70, 18.50, 18.60 | 18.74, 18.61, 18.64, 18.69 | 18.66, 18.88, 18.66, 18.67 |
| Low, frames > 50 ms, long tasks | 0 | 0 | 0 |
| Low, Chrome CPU % | 40.1, 32.2, 38.6, 34.2 | 37.6, 34.7, 34.9, 41.7 | 38.1, 47.7, 40.5, 36.4 |
| Low, GPU busy % | 83.1, 83.7, 85.5, 85.8 | 82.4, 84.2, 85.0, 84.7 | 80.5, 82.0, 81.1, 83.3 |
| Low, GPU W | 2.56, 2.64, 2.94, 3.04 | 2.53, 2.52, 3.20, 3.03 | 2.63, 2.57, 2.41, 3.39 |
| Auto, fps avg | 59.3, 59.3, 59, 59.1 | 60 in all | 60, 60, 60, 59.1 |
| Auto, frame p95 ms | 18.36, 18.26, 18.53, 18.52 | 18.30, 18.34, 18.43, 18.26 | 18.43, 18.44, 18.22, 18.41 |
| Auto, frame p99 ms | 21.30, 20.93, 21.32, 19.40 | 18.78, 18.68, 18.70, 18.60 | 18.68, 18.87, 18.69, 18.85 |
| Auto, frames > 50 ms | 4, 5, 4, 4 | 0 | 0 |
| Auto, long tasks | 4 each | 0 | 0 |
| Auto, scale at the end | 0.77, 0.79, 0.78, 0.74 | 0.60, 0.70, 0.70, 0.65 | 0.65, 0.70, 0.60, 0.75 |
| Auto, Chrome CPU % | 38.8, 33.3, 39.3, 36.9 | 36.4, 35.1, 34.7, 40.3 | 35.2, 43.4, 40.2, 37.4 |
| Auto, GPU busy % | 98.3, 99.3, 99.6, 93.3 | 84.0, 92.6, 87.6, 85.4 | 83.3, 86.1, 85.1, 99.9 |
| Auto, GPU W | 15.69, 15.89, 16.36, 12.00 | 2.77, 12.86, 8.66, 5.49 | 4.61, 8.13, 4.53, 16.54 |

- **Auto boss GPU in round 4.** The head ran the GPU full (99.9 %, 16.5 W, fps 59.1, fps p5 58) and ended at its
  highest scale, 0.75, with no frame over 50 ms. In the other three rounds it was at 83 to 86 % and 4.5 to 8.1 W.
  `ff0946f1` was at 93 to 99.6 % and 12 to 16.4 W in all four. Auto's GPU load follows where the adaptive scale settles.
- **Low boss CPU.** The head's median is 39.3 %, against 36.4 % and 36.25 % for the bases (means 40.7, 36.3, 37.2). The
  ranges overlap, the round 2 value (47.7) makes much of the gap in the means, and rounds 3 and 4 raised no CPU flag. A
  cost of a few points cannot be ruled out; it is under the compare's threshold.
- **GPU timer, Low boss, rounds 1 and 2** (the `fx` pass, ms): `ff0946f1` 5.83, 6.24; `80b6bfae` 5.66, 6.39; head 6.06,
  5.79. On ANGLE Metal the pass times add up to more than a frame, so compare them only with each other.

### Town and field

- **Low:** 60 fps in every run but one (below), frame p95 17.7 to 18.6 ms, no long task. **Miss:** in head round 4, Low field had one
  gap of 348 ms between frames (fps 59.7), with no long task. The other three head rounds and both bases had none there;
  `80b6bfae` had one gap of 168 ms in Auto field in round 3. The cause was not looked into.
- **Auto:** head and `80b6bfae` held 60 fps in town and field (59.9 in one `80b6bfae` run) with no long task. `ff0946f1` had 3 to 9 frames over 50 ms and 3 to 7 long
  tasks in every Auto town and field run. The head's gain there is also in `80b6bfae`, so it is not from the recipes.
- Chrome CPU in the field was 16 to 27.4 % for the head, 15.2 to 24.6 % for `80b6bfae` and 17 to 22.3 % for
  `ff0946f1` (both Graphics settings). In the town (2 runs each) it was 15.3 to 23.6 %, 15 to 20.9 % and 13.6 to 21 %.

### Heap and allocations

**Heap growth** over a 60 s window (`PERF_HEAP`: main thread, used JS heap after a forced collection at both ends) was
the same in all three builds: boss −0.1 to 0.6 MB, field (Low, rounds 1 to 4) 0.1 to 0.3 MB, Low town 0.4 to 0.5 MB.
The head's heap starts about 0.6 to 0.9 MB larger than `ff0946f1`'s in the boss scene.

**Allocations** (`PERF_ALLOC`: V8's sampling profiler, one sample per 16 KiB, collected objects included, Low boss, one
run each, about 3600 frames):

| Sampled in 60 s | `ff0946f1` | `80b6bfae` | head |
| --- | --: | --: | --: |
| All, MB | 88.8 | 92.2 | 89.9 |
| Debug kit chunk (the bench's driver), MB | 36.3 | 35.6 | 35.0 |
| `mmo-boot` chunk, MB | 14.5 | 16.3 | 15.5 |
| `mmo-settings` chunk, MB | 13.0 | 14.6 | 13.5 |
| `plates` chunk, MB | 9.0 | 9.8 | 9.7 |

- The page's total and each game chunk are no higher in the head than in `80b6bfae`. The largest rise of one function,
  the minimap's `add` (1.6, 1.2, 2.1 MB in the table's order), is not effect code.
- **Miss:** allocations per frame are not 0 in any of the three builds, the base from before the effects included, and
  these totals hold the bench's own driving. So §6.4's "stays at 0" is not shown for the page as a whole.
- Some effect functions had samples in the head and none, or fewer, in `80b6bfae`: `wetInk`, `scatter`, `aimOf`,
  `aim`, `paintMark` and `paintScatter`, with one or two samples each in `telegraph`, `castSkillFx` and `drop`.

**Follow-up on those rows (same day).** Reading them found no closure, per-call object literal, spread or string
building. A scratch microbenchmark (Node 24.22.1, `used_heap_size` over 20,000 calls, not committed) found:

- `Math.hypot` and each write of a fraction to a module `let` allocate about 11 B a call, also in optimized code;
  `Math.sqrt` and a write to a `Float64Array` allocate nothing. `skill-vfx.ts` (aim direction, a beetle's fall point,
  chain length) and `ZoneImpact.telegraph` now use the latter two.
- The rest is V8 putting a fraction in a new heap number. It moves with V8's choices: the same wet-ink frame
  (`ResourceFx.draw`, held quads only) allocates 0 B when V8 inlines `PencilFx.put` and 65 B with
  `--no-turbo-inlining`. That this is also what Chrome's rows hold is an inference: its samples name a function, not
  what it allocated. The likely sources are fraction arguments to `put`, `spawn` and `light` and fraction returns when
  not inlined, code still in a lower compiler tier, and `spawn` reading its options from objects of many shapes.

One more allocation run with the change (same method; `.../issue-209-final-fixed-alloc/`, whose `heap.json` also names
each row's main callers). KB sampled in 60 s:

| Function | `ff0946f1` | `80b6bfae` | head | head with the change |
| --- | --: | --: | --: | --: |
| `wetInk` | 0 | 0 | 144 | 80 |
| `paintMark` | 0 | 16 | 64 | 160 |
| `paintScatter` | 0 | 0 | 112 | 48 |
| `aimOf` | 0 | 0 | 64 | 48 |
| `aim` | 0 | 0 | 48 | 48 |
| `scatter` | 0 | 0 | 80 | 16 |
| `drop` | 0 | 0 | 16 | 16 |
| `telegraph` | 0 | 0 | 32 | 0 |

`castSkillFx` has none in the changed build; `spawn` and `hit`, sampled before the effects too (160 and 208 KB in
`ff0946f1`), have 144 and 16 KB.

- **Miss:** the effect functions are **not** gone from the profile. Over these rows, `spawn` and `hit`, the changed
  build has 576 KB in 60 s, about 160 B a frame (head 784 KB; `ff0946f1`, with its own `castSkillFx`, 592 KB). A row
  is a few samples and rows move both ways between runs (a run of another, discarded variant of the change had
  `wetInk` at 144 and then 208 KB), so **no gain in Chrome is claimed** from the change.
- Not done: passing the effect calls' fractions through preallocated typed arrays and giving all effect options one
  shape. It changes about 45 call sites, and zero samples would still not be certain.
- `PencilFx` also empties its particle and light arrays (`length`) and pushes again; in Node, V8 then allocates a new
  backing array. A preallocated store was tried and not kept: its Node results were mixed.
- Older allocations outside the effects are larger and untouched (KB or MB in the first head run): `mmo-boot`
  `onFrame` 5.1 MB (the `Math.hypot` row, about 1 MB, is mostly under it), its entity list about 3.3 MB and `screen`
  about 1.6 MB; the minimap's `add`, `update`, `build` and `minimap`, and `collectLights`, `forEachProp`, `markCaster`
  and `render` in `mmo-settings`; `update`, `Slot`, Preact's `peek` and `place` in `plates`.

### Not covered

- The boss scene casts for one hero, a `lvl30-geared` Glossator with only two skills on the bar. The other classes,
  their effect recipes, a party and many players casting at once were not measured.
- Windows (the geekom) and a phone were not measured. Graphics Medium and High were not run.

## Impact feedback and telegraphs (issue 209 PR B, 2026-12-01)

PR B draws hits by element, kill bursts and telegraphs, adds the damage number classes, camera shake and hit-stop. Base
`9d9d8b63` (with PR C), head `1cf11204`; PR D, merged after the runs, is not in either build. Mac mini M4 (Mac16,10,
16 GB), Chrome 158, ANGLE Metal, 1440 × 900 at ratio 2, 60 s a scene (`PERF_ONLY=field,boss PERF_GRAPHICS=low,auto
pnpm perf:bench`, then `pnpm perf:compare`). Other agents' sessions were open on the machine (load average 3 to 6).
Only the boss scene casts skills. `perf:compare` found no regression past the thresholds in either pair of runs.

| Graphics, scene | fps avg | fps p5 | frame p95 ms | frame p99 ms | GPU % | GPU W | Chrome CPU % |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Low, field | 60 → 60 | 60 → 60 | 18.49 → 17.89 | 18.70 → 18.53 | 77.7 → 80.0 | 2.14 → 2.03 | 16.3 → 15.6 |
| Low, boss | 60 → 60 | 60 → 60 | 18.26 → 18.18 | 18.57 → 18.61 | 84.4 → 84.1 | 2.67 → 2.93 | 32.6 → 34.3 |
| Auto, field | 60 → 60 | 60 → 60 | 18.03 → 17.40 | 18.51 → 18.50 | 85.2 → 85.5 | 6.77 → 6.01 | 16.3 → 15.7 |
| Auto, boss, first pair | 60 → 59.1 | 59 → 58 | 18.31 → 18.40 | 18.62 → 18.85 | 96.1 → 99.5 | 14.53 → 17.21 | 35.6 → 35.5 |
| Auto, boss, rerun | 60 → 60 | 59 → 60 | 18.52 → 18.51 | 18.74 → 18.75 | 86.7 → 86.1 | 9.11 → 8.44 | 32.7 → 37.2 |

No frame over 50 ms and no long task in any run. The first Auto boss pair ran head first; the rerun ran base first, and
the fps and GPU gap did not come back (noise). Chrome CPU in that rerun read 4.5 points higher for the head, against -0.1
in the first pair. Not measured: a phone, Windows, and allocations per frame (the new pools are made once; no run counted
the heap).

## Skill effect shapes (issue 209 PR A, 2026-12-01)

PR A adds 9 shapes to the one effect program (`fx`) and schedules phased casts. Base `dc4d643d`, head `1a968110`.
Mac mini M4 (Mac16,10), Chrome 158, ANGLE Metal. Other agents' work ran on the machine (load average 3 to 5).

**Compile of `fx`** (`node apps/web/tools/shader-bench.mjs`, Graphics High, fresh Chrome profile, base and head in
turn, 5 runs each). macOS keeps its own Metal shader cache outside the Chrome profile, so for a cold compile each run
had a new constant in the shader's last line (a temporary edit of `vendor/gfx/passes/fx.js`, the same on both sides).

| `fx` | FS KB | ready ms, cold (5 runs) | median | ready ms, Metal cache warm, median | main thread blocked ms |
| --- | --- | --- | --- | --- | --- |
| base | 31.8 | 531, 171, 166, 179, 156 | 171 | 44 | 0 to 0.1 |
| head | 40.6 | 220, 209, 212, 194, 242 | 212 | 51 | 0 |

The cold compile grew by 41 ms (+24 %), in the background, under the loading screen. With the cache warm the two are
within the noise.

**Windows (geekom, Radeon 780M, D3D11): no result for the head, a miss.** Three runs each in turn, 03:45 to 03:49,
shared with another worker's perf task. The base linked `fx` in 8.9 and 9.1 s in its second and third runs (the first
run's log and JSON file disagree, so it is not used). In all three head runs the bench's 240 frames ended before `fx`
linked, so there is no head time and no ratio. No more runs were made there, to leave the machine to the other task. To
do on a quiet machine, with a run long enough for every program to link.

**Perf bench**, field, Graphics Low, 60 s, 1440 × 900 at ratio 2 (`PERF_ONLY=field PERF_GRAPHICS=low pnpm
perf:bench`, then `pnpm perf:compare`): no regression past the thresholds. The scene casts no skills, so it covers
the cost of the larger shader and the idle schedule, not of a cast.

| Build | fps avg | fps p5 | frame p95 ms | frame p99 ms | > 50 ms | long tasks | GPU % | GPU W | Chrome CPU % |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| base | 60 | 60 | 17.89 | 18.59 | 0 | 0 | 77.5 | 1.96 | 16.7 |
| head | 60 | 60 | 18.15 | 18.60 | 0 | 0 | 79.4 | 2.07 | 16.9 |

An earlier head run beside another worker's Rust build read 26.5 % Chrome CPU (frame p95 18.44 ms, GPU 77.6 %); it is
not used. In the run in the table the local server binaries were the base's (`--reuse-build`); web and wasm were the
head's.

## Windows (geekom): boss, crowd and Graphics Auto (issue 170, 2026-12-01)

Issue 170 (takes over 133): High lost 4–12 fps in boss and crowd scenes on D3D11 after `ENT_ONE_LOOP` (PR 124), and
Auto climbed and dropped. Changes: [decisions.md](decisions.md) "Windows D3D11: the one loop for large figures only".

**Machine.** GEEKOM A8 MAX: Ryzen 9 8945HS, Radeon 780M (integrated), Windows 11 Pro 26200, mains power; Chromium
158.0.8127.88 (the e2e harness's) headed, ANGLE D3D11 (`AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0
ps_5_0`). Base: `wave/2026-12-01` at `fb7cd4d5` (its `packages/` and `apps/web` checked out over the branch for the
run, so both use the branch's bench script and server). Head: this branch before its rebase (the renderer is the
same after it).

**Method.** `pnpm perf:bench` (1440 × 900 at ratio 1, the geekom's own ratio; 10 s to settle, 60 s a scene) with
`PERF_GRAPHICS=high,medium,low,auto`, `PERF_PASSES=1` (new: after each window, 4 s of the renderer's timer queries
give the GPU ms per pass) and the new count of Auto's scale steps and resizes inside each window (the debug kit's
hitch log). `pnpm e2e render-perf` (headless on the GPU, ratio 2: 2880 × 1800, the setting of #133's numbers; GPU ms
per pass with fences at a pinned scale of 1.0, High). `node apps/web/tools/shader-bench.mjs` (new profile: cold shader
cache; new `--entloop`, `--warm=1`, `--creatures=1`). Another agent ran a shader bench on the machine from 03:45 to
03:49; the run it overlapped was thrown away and run again.

**A bench fault found on the way.** The boss scene's top-up counted inkblots by archetype (`puffcap`), never matched,
and spawned 4 more every 2 s: the "boss" rows of every earlier perf bench (here and in "Perf bench" below) are a
growing crowd of 250 to 670 creatures. Fixed (by the monster's key). That crowd is kept below as the creature-crowd
stress; the town (20 extra figures) is the crowd of 20+ the issue asks for.

### Where the time goes (GPU ms per pass, timer queries, base)

| Scene (High, scale 1, ratio 1, unless named) | figures | world | entities | fx | whole frame |
| --- | --: | --: | --: | --: | --: |
| town, 20 extra figures | 30 | 8.8 | 1.8 | 0 | 11.9 |
| field | 2 | 8.1 | 1.3 | 0 | 11.7 |
| boss fight (fixed) | 38 | 8.5 | 3.9 | 0.33 | 14.5 |
| creature crowd (the old boss scene) | 260 | 9.3 | 4.0 | 0.25 | 14.9 |
| creature crowd, Low, later in the run | 642 | 2.7 | 11.1 | 0.12 | 15.5 |
| creature crowd, Auto, end of the first base run | 736 | 1.7 | 21.9 | 0.12 | 24.9 |

The world pass is steady per scale; fx are never more than 0.33 ms; the entity pass grows with the figures, and past
512 figures (the sprite cache's old size) every extra one was marched live: 18–22 ms. Auto then took the world scale to
its floor (0.45) and gained nothing.

### The entity pass at ratio 2 (`render-perf`, High pinned at scale 1, two runs each)

| Scene | base: entities | head: entities | base: whole frame | head: whole frame |
| --- | --: | --: | --: | --: |
| boss (Glossator) | 11.23, 10.79 | 6.95, 7.37 | 21.85, 21.68 | 18.17, 18.82 |
| boss, Tamer with its companion | 17.66, 19.25 | 14.48, 12.36 | 29.26, 30.79 | 26.83, 25.27 |
| market, 40 extra figures | 16.8, 9.39 | 7.23, 25.72 | 29.45, 22.44 | 19.86, 40.01 |

The creatures' march without the one loop: −25 to −35 % of the entity pass in both boss fights (#133 measured the one
loop at +37–41 %). The market swung 3× between runs of the same code (its figures' first compiles and warm-ups fall in
its window); it is not read. Runs: `docs/playtest/runs/render-perf/issue-170-{base,head}{,-2}/`.

### Perf bench, base → head

Boss fight (the fixed scene, `PERF_ONLY=boss`, [base](playtest/runs/perf-bench/issue-170-boss-base/bench.md),
[head](playtest/runs/perf-bench/issue-170-boss-head/bench.md),
[compare](playtest/runs/perf-bench/issue-170-boss-base-vs-head.md): no regression):

| Graphics | fps avg | fps p5 | ft p95 | ft p99 | GPU busy % | scale | Auto's steps in the window |
| --- | --- | --- | --- | --- | --- | --- | --- |
| High | 60 → 60 | 59 → 60 | 17.59 → 17.15 | 18.93 → 17.39 | 84.6 → 85.3 | 1 | – |
| Medium | 60 → 60 | 60 → 60 | 17.21 → 17.2 | 17.52 → 17.45 | 72.4 → 71.8 | 0.75 | – |
| Low | 60 → 60 | 60 → 60 | 17.21 → 17.2 | 17.49 → 17.5 | 71.6 → 71.5 | 0.55 | – |
| Auto | 60 → 60 | 60 → 60 | 17.18 → 17.18 | 17.48 → 17.48 | 72.7 → 71.6 | 0.7 → 0.7 | 1 → 0 |

Town (20 extra figures) and field, every setting, both runs: 60 fps, p5 60, ft p95 17.1–17.4 ms, no frame over 50 ms
except one in head's High town (p99 17.43 → 18.12), GPU 67–71 %; Auto settled at 0.8 / 0.5 on base (its field run had
the crowd's 56 figures in view) and 0.7 / 0.7 on head, with no scale step or resize inside any head window
([base](playtest/runs/perf-bench/issue-170-base-clean/bench.md), [head](playtest/runs/perf-bench/issue-170-head-clean/bench.md)).

Creature-crowd stress (the old boss scene, the same runs; [compare](playtest/runs/perf-bench/issue-170-crowd-base-vs-head.md)):

| Graphics | figures | fps avg | fps p5 | ft p99 | GPU busy % | entities ms |
| --- | --- | --- | --- | --- | --- | --- |
| High | 260 → 259 | 59.8 → 60 | 58 → 60 | 20.6 → 18.1 | 92.4 → 86 | 4.03 → 3.24 |
| Medium | 482 → 471 | 60 → 60 | 60 → 60 | 17.62 → 17.87 | 78.4 → 71.8 | 5.11 → 3.65 |
| Low | 642 → 529 | 59.2 → 60 | 57 → 60 | 29.94 → 17.61 | 90.3 → 78.5 | 11.11 → 10.74 |
| Auto | 636 → 673 | 57.7 → 52.2 | 52 → 45 | 31.06 → 31.01 | 90.3 → 95.1 | 14.6 → 16.56 |

Auto's row is the one regression the compare flags: base stepped the world scale to 0.45 mid-fight (2 steps in the
window) and head held 0.6 (none), with more figures.

**Re-measured (Auto in the creature crowd only).** `PERF_BOSS_CROWD=1` (new: the old top-up by archetype) with
`PERF_ONLY=boss PERF_GRAPHICS=high,medium,low,auto`: the three boss scenes before Auto are only there to grow the crowd
as before; only Auto is read. Base is `wave/2026-12-01` at `2b60c3aa` (the branch's merge base after its rebase).
Runs: `docs/playtest/runs/perf-bench/issue-170-crowd-{base-1,head-1,head-2}/`.

| Auto, creature crowd | figures | fps avg | fps p5 | ft p95 | ft p99 | GPU busy % | GPU ms (world / entities / frame) | scale | steps in the window |
| --- | --: | --: | --: | --: | --: | --: | --- | --: | --: |
| base | 573 | 59.8 | 59 | 17.4 | 19.96 | 83.4 | 1.82 / 12.66 / 15.69 | 0.45 | 4 |
| head, the 1.5 % rule, held step at 130 % of a frame | 610 | 55.1 | 48 | 22.53 | 30.03 | 92.8 | 4.1 / 13.09 / 18.54 | 0.7 | 0 |
| head, held step at 105 % of a frame | 611 | 56.3 | 49 | 21.8 | 29.35 | 92.1 | 3.39 / 14.26 / 18.9 | 0.6 | 0 |

Auto settles while the crowd is smaller (about 460 figures when the scene starts) and holds as it grows. At 130 % the
held step never fired (18.5 ms is under 21.7); at 105 % one step came (0.7 → 0.6) before the window, and the next was
judged not to pay (under 1.5 % off) while the crowd kept growing, which marked 0.6 as the zone's floor. Base, which
steps mid-fight with no such judgement, reached 0.45. **Head is still 3.5 fps under base here** (single runs; the other
three settings matched base within 0.2 fps). Not changed further: the issue asks for no scale change mid-fight, and
the fixed boss fight, town and field hold 60 at every setting. A next step would be to not take a floor from a held
step's judgement while the load is still rising. The first
base and head runs (drops not cleared, [compare](playtest/runs/perf-bench/issue-170-base-vs-head.md)) went the same
way: Low crowd 49.3 → 59.7 fps, Auto crowd 43.2 → 53.2; their High rows differ by a world pass 1.5 ms dearer in every
head scene, code that did not change (the GPU's clock between runs).

**Auto without a GPU timer** (the Mac's path, forced here with `PERF_NO_GPU_TIMER=1`,
[run](playtest/runs/perf-bench/issue-170-auto-no-timer/bench.md)): settled by fence probes at 0.58 (town, field) and
0.45 (boss fight), 60 fps, p5 60, GPU 71 %, no step in any window. The probe reads higher than the timer query (it
waits for the previous frame too), so Auto sits lower than the budget asks: cooler, not hotter.

### First visit (shader bench, cold profile)

| Figure loops | ready to draw | first frame drawn | every program linked | context lost | creature warm-ups (41) |
| --- | --- | --- | --- | --- | --- |
| one loop for every figure (base) | 3.9 s | 10.1 s | 19.8 s | no | 29.5 s in all, 0.43–0.74 s each |
| one loop for large figures only (head) | 3.9 s | 10.3 s | 23.6 s | no | 36.3 s in all, 0.52–1.14 s each |

A creature's warm-up (its first draw into the figure target, built again on the GPU process) costs 0.1–0.5 s more
without the one loop; the story's two and the humanoid are unchanged (1.7–1.9 s). On a cold first visit the loading
screen warms only the start zone's dozen (decisions.md, issue 168), so it waits about 2 s longer; no single warm-up
is over 1.2 s and none came near the GPU watchdog. The AMD driver's own cache (outside the profile) may favour the
run that went second (`all`). Outputs: `docs/playtest/runs/shader-bench/issue-170/`.

**#276 (skill effects, rebased onto):** the fx program grew from 31.8 to 40.6 KB; from its compile call to linked it
took 7.9 and 8.4 s before (two runs, queued behind the figures' compiles in ANGLE's threads) and 12.9 and 13.0 s after
(`after-276-1.txt`, `-2.txt`). It compiles after the first frame and an effect is left out until it is linked; the
first frame (9.0–9.6 s) and the context did not change.

### High looks the same

Still shots (`shader-bench --shot --creatures=1`, 1600 × 900, High, noon and 22:00: humanoids, the inkwell, colossus,
wisp, sproutling, drop and blot mastiff) with every figure in one loop against large figures only: **0 pixels off by
more than 2 of 255** (largest step 2) at both hours; the same form twice is identical. Shots:
`docs/playtest/runs/shader-bench/issue-170/high-{all,large}-h{12,22}.jpg` (JPEG copies; the diff was of the raw pixels), and each bench scene's JPEG in the run
folders.

**Not measured:** a Mac (the fence probe on ANGLE Metal, its watts and heat, `pnpm e2e power`), battery (the geekom
has none), a discrete GPU, a phone; ratio 2 in the perf bench.

## Drop beams and upgrade glow (issue 192, 2026-11-30)

`pnpm perf:bench` field scene (`PERF_ONLY=field`), `origin/main` 47bbb544 against the branch, one after the other on
the same machine: Windows, AMD Ryzen 9 8945HS with Radeon 780M (ANGLE D3D11), Chromium 158, 1440 x 900 at ratio 1,
mains power, 60 s a scene. The field has no great drop or upgraded weapon in view, so this measures what the new code
costs when it has nothing to draw (a loop over the figures, two shader branches not taken).

| Graphics | fps avg | fps p5 | ft p95 (ms) | ft p99 (ms) | >50 ms | GPU % | CPU % |
| -------- | ------- | ------ | ------------ | ------------ | ------ | ----------- | ----------- |
| Low | 60 → 60 | 60 → 60 | 17.12 → 17.15 | 17.41 → 17.44 | 0 → 0 | 71 → 71.1 | 34.3 → 35.2 |
| Auto | 60 → 60 | 60 → 60 | 17.21 → 17.26 | 17.43 → 17.5 | 0 → 0 | 70.8 → 70.9 | 34.8 → 34.2 |

No regression. A first branch run flagged Auto ft p99 17.43 → 27.25 ms (a handful of frames over one vsync, with
more figures and particles in view than either other run); the second run, above, did not repeat it, so it is
counted as run-to-run noise. The beams and glow themselves were looked at in `pnpm e2e drop-beams`
(`docs/playtest/runs/drop-beams/`), not timed.

## Windows (geekom): smooth play (2026-11-30)

Issue 168: the owner said the game stutters every so often on Windows. Same machine and browsers as "Windows (geekom):
sign-in before the world" below (Radeon 780M, driver 32.0.21030.2001, Chrome 158.0.8127.88, Edge 157.0.4341.46, ANGLE
D3D11, 1600 × 900 at pixel ratio 1). Fix: [decisions.md](decisions.md) "Windows: each zone's figures warmed before it
runs, the start zone's under the loading screen".

### Second version: each zone's own figures (issue 168, re-measured)

The first version (below) warmed every figure under the loading screen: 42–45 s cold. Now the loading screen warms the
start zone's set and each zone's entry its own (`zone-figures.ts`). `main` rebased to `9deef569` (Graphics Low by
default, so Auto made no scale change). The flow now plays a level 30 Tamer through Hearthmere, Larkmeadow (its world
boss, the Inkwell, once) and Kitefield, fighting each zone's own monsters (8 types), the Blot Mastiff summoned
(100–170 summons a session); each zone change is timed from the transfer to the new zone ticking, and its frames are
counted apart from play. Runs: `docs/playtest/runs/smooth-play/after/` (`before/` is `main` at `d45c0294`, below).

| Run | Sign-in card usable (s): `main` / first version / **now** | First zone entry, click to zone (s) | First change into a new zone (s), later ones | Play, 5 min: frames over 50 / 100 ms (worst ms) |
| --- | --- | --- | --- | --- |
| Chrome, cold | 1.14 / 45.02 / **18.70** | 3.3 | Larkmeadow 3.3, Kitefield 3.0; 0.64 | **1 / 1 (117)** |
| Chrome, warm | 0.33 / 2.93 / **2.80** | 0.6 | 0.6–0.8; 0.64 | 0 / 0 (33) |
| Edge, cold | 1.08 / 42.42 / **19.90** | 2.8 | 1.3, 1.3; 0.64 | **0 / 0 (33)** |
| Edge, warm | 0.84 / 2.63 / **3.51** | 0.6 | 0.5–0.7; 0.64 | 0 / 0 (17) |

- **No figure is drawn for the first time in play** in any session: the hitch log's in-play first draws are only the
  minimap, the held frame's paper and the post composite (single-output programs). Keys in the card: p95 32 ms, the
  realm card's click answered in 38–51 ms.
- **Where the cold 19–20 s go** (Chrome): the first frame at 4.5 s, then the start zone's 11 figures linking in ANGLE's
  background threads until about 12 s, then their first draws one by one (0.5–0.7 s each) to about 16 s, then 100 %.
  Starting their compiles beside the first frame was tried: the first frame came at 6.0 s and the screen at 19.6 s,
  no gain, so they start after it as before.
- **Zone changes, cold:** the first change into a zone builds its new figures (the Inkwell, the scrawlhorn, the
  companions on the first entry) behind the paper: 1.3–3.3 s, against 0.6 s for every later change. Each first change
  also had one 0.6 s main-thread frame at the zone's start (JS, the zone's first frame), and Edge's first entry one of
  2.0 s with the minimap's first draw: counted as the zone change, not play (for issue 169).
- **Left in play:** Chrome cold had two 117–167 ms main-thread frames with no script named (as in the first version).
- Some transfers to Kitefield did not complete within 120 s (the flow then skips that zone's fight); the client was not
  waiting on a warm-up then (the zone's figures were warmed). Found later: the hero had died, and the debug `zone` op
  was refused while it lay dead; the flow's own wait, not the game ([decisions.md](decisions.md) "The Kitefield
  transfer stall was the debug kit").

### First version: every figure under the loading screen

**Method.** `pnpm e2e smooth-play` (new), the production bundle with the debug kit on the local stack: each browser
headed on the GPU with a new profile (cold: Chrome's shader cache empty; the AMD driver's own cache is not cleared),
then again on the same profile after a restart (warm). Each visit: the loading screen, the sign-in card usable (its
field the topmost element), a username account typed in the card (Event Timing, key to paint), the realm card clicked
the moment it shows, then 5 minutes as a level 30 Tamer: 10 rounds of the town and the field (20 zone changes), 15
monster types spawned in turn, the Blot Mastiff summoned (about 200 summons a session), skills cast every 0.4 s. Frames
over 50 and 100 ms come from an init script's rAF (any build); the branch's hitch log names them. `main` at `d45c0294`
ran the same flow file. Runs, shots and JSON: `docs/playtest/runs/smooth-play/{before,after}/`.

| Run (main / branch) | Sign-in card usable (s) | Keys p50 / p95 / worst (ms) | Realm card click to the next card (ms) | Play, 5 min: frames over 50 / over 100 ms (worst ms) |
| --- | --- | --- | --- | --- |
| Chrome, cold | 1.14 / **45.02** | 24 / 32 / 32 both | 88 / 42 | 20 / 19 (7283) / **1 / 1 (133)** |
| Chrome, warm | 0.33 / **2.93** | 24 / 32 / 32 both | 33 / 42 | 0 / 0 (17) / 0 / 0 (50) |
| Edge, cold | 1.08 / **42.42** | 24 / 32 / 32 and 24 / 32 / 32 | 55 / 45 | 11 / 10 (4717) / **0 / 0 (50)** |
| Edge, warm | 0.84 / **2.63** | 24 / 32 / 56 and 24 / 32 / 40 | 35 / 46 | 1 / 0 (50) / 1 / 0 (67) |

- **The stutters were figure first draws.** On `main` every cold session hitched 0.5–7.3 s at a time (Chrome 20 frames
  over 50 ms, Edge 11) while the main thread was free; the same session on a warm cache had none, because the programs
  it drew are cached by then. A warm player still meets one the first time a monster, pet or gear type shows that the
  cache has not seen. On the branch no figure program is drawn for the first time in play (the hitch log's
  `firstDraws`: only the minimap, the held frame's paper and the post composite, single-output programs that came
  with no hitch, except one 67 ms frame in Edge warm). An earlier `main` run (stopped for a flow fix) had the realm
  card's click wait **12.3 s** in Chrome cold: the title's first frame starting there (#167's known gap).
- **The cost is the cold first visit.** The loading screen now holds the warm-ups: 42–45 s cold (the first frame at
  about 4 s, then about 50 programs at about 0.8 s each, one per frame with the % moving after each), 2.6–2.9 s warm
  (all of them in 0.3–1.8 s: the browser cached them, 8 a frame). `main`'s card came at 1.1 s cold and 0.3–0.8 s
  warm, with the stutters later. Typing in the card is as smooth as #167's (p95 32–40 ms).
- **What is left** (issue 169): Chrome cold had two 133–154 ms main-thread frames with no script named by Long
  Animation Frames; Edge warm one 67 ms frame with the held frame's first draw (`final:paper`, `composite`, a 72 ms
  frame callback). **Auto's scale** changed 7–12 times a session (between 0.45 and 0.60 here, the world targets made
  again each time); none came with a hitch (the nearest was 0.9 s after one, Auto reacting to it), and the canvas was
  never resized at pixel ratio 1. Pixel ratio 2 was not measured.
- **Other platforms.** The non-D3D11 path is unchanged in code. Chrome on ANGLE's OpenGL back end on the same machine
  (`SMOOTH_ARGS=--use-angle=gl`, standing in for a Mac or a phone; one run each, `main` / branch): sign-in card usable
  3.32 / 1.41 s cold, 1.07 / 1.00 s warm. A real Mac and phone were not measured.

## Frame spikes on the main thread (issue 169, 2026-11-30)

Where the in-game frame spikes left after the shader cache could come from on the page's main thread (script, style,
layout, paint, GC, frame pacing), measured on the Mac; [decisions.md](decisions.md) "Frame spikes" has the changes.

**Machine and method:** the [Perf bench](#perf-bench-2026-11-30) machine and flow (Mac mini M4, 60 Hz display,
Chromium 158 headed, 1440 × 900 at ratio 2). Two new switches on `pnpm perf:bench`: `PERF_PROFILE=1` records a V8
CPU profile of each window (`<graphics>-<scene>.cpuprofile`, self time per function in `profile.md`,
`scripts/e2e/lib/profile.mjs`) and `PERF_TRACE=1` a Chrome trace (`<graphics>-<scene>.trace.json`: the main thread's
self time per event, its tasks over 50 ms and GC; `PERF_TRACE_EXTRA=disabled-by-default-devtools.timeline.invalidationTracking`
adds what restyled). `E2E_MINIFY=0` keeps function names. Both slow the page, so profiled runs are compared only with
each other. The worker (sim, netcode) is another thread and is in neither.

### Where the main thread goes (Low, before)

[CPU profiles](playtest/runs/perf-bench/issue-169-trace/cpu-profile.md) (30 s a scene) and
[traces](playtest/runs/perf-bench/issue-169-trace/trace-before.md) (20 s):

| Scene (Low) | main thread busy | GC | tasks over 50 ms | top costs |
| --- | --: | --: | --: | --- |
| town | 1.2 % | 11 ms / 30 s | 0 | `onFrame`, the renderer's figure build and culling, plates, WebGL calls |
| field | 1.8 % | 8 ms / 30 s | 0 | native work (1.1 %), `onFrame`, plates |
| boss | 6.2 % | 39 ms / 30 s | 0 | style recalculation 484 ms / 20 s (one a frame), compositor update 209 ms, script 508 ms |

- **No long task and no GC pause at Low** in any scene: the largest GC total is 39 ms in 30 s, in many small
  scavenges. Audio is synthesised (nothing is decoded in play); the chat and HUD re-renders are each under 0.1 % of the
  window.
- **The boss fight restyles every frame**: the invalidation trace puts it on the rising damage numbers (transform and
  opacity, they move every frame), the name plates over the moving foes and the hotbar's `fired` background
  transition. Every shown plate built a transform string and wrote it each frame, moved or not.
- About 9 000 forced style and layout updates per 20 s in the boss scene are the bench's own driver (`__debug.target`
  reads `getBoundingClientRect`), not the game.
- Auto's long tasks (2–6 a minute, 60–130 ms) fall on its scale steps, the canvas resizing (#170, not changed here).

### Changes and after

- Plates, damage numbers, speech bubbles and quest plates write their transform only when it moves by 0.1 px
  (`features/world/place.ts`); a damage number writes its opacity only when it changes. Boss trace
  ([after](playtest/runs/perf-bench/issue-169-trace/trace-after.md), one 20 s run each, so a rough figure): style
  recalculation 484 → 344 ms, script 508 → 386 ms, compositor update 209 → 151 ms. In town Chrome already skipped the
  restyle of an unchanged value; what is saved there is the strings.
- The frame cap counts display ticks when the cap is a whole number of them (`FramePacer`, client.md §8.6). The Mac's
  display is exactly 60 Hz, so the bench cannot show it; a simulation of the pacer (1 minute, ±0.5 ms rAF jitter, after
  the first second):

| Display | Cap | Before | After |
| --- | --- | --- | --- |
| 60.05 Hz | 60 | 3 frames of 33 ms a minute | none (max 17.6 ms) |
| 61 Hz | 60 | 59 frames of 33 ms a minute, 59 fps | none, every tick (61 fps) |
| 59.94, 60.05, 61 Hz | 30 | longest frame 50 ms | 34 ms |
| 60, 75, 120, 144 Hz | 60, 30 | | unchanged |

**`pnpm perf:compare` main against the branch** (main `9deef569` clean, then the branch; 60 s a scene;
[main](playtest/runs/perf-bench/issue-169-main/report.md), [branch](playtest/runs/perf-bench/issue-169-head/report.md),
[compare](playtest/runs/perf-bench/issue-169-main-vs-head.md)): **no regression**, exit 0.

| Graphics | Scene | fps p5 | ft p95 | ft p99 | >50 ms | long tasks | GPU W | Chrome CPU % |
| --- | --- | --: | --: | --: | --: | --: | --: | --: |
| Low | town | 60 → 60 | 18.49 → 17.6 | 18.69 → 18.49 | 0 → 0 | 0 → 0 | 1.72 → 1.77 | 16.4 → 17 |
| Low | field | 60 → 60 | 17.33 → 17.6 | 18.48 → 18.49 | 0 → 0 | 0 → 0 | 1.88 → 1.89 | 15.4 → 16 |
| Low | boss | 60 → 60 | 17.72 → 18.37 | 18.54 → 18.73 | 0 → 0 | 0 → 0 | 2.58 → 2.8 | 34.4 → 34.3 |
| Auto | town | 54 → 56 | 18.77 → 18.44 | 20.18 → 19.76 | 6 → 4 | 5 → 3 | 12.41 → 8.55 | 14.8 → 15 |
| Auto | field | 54.9 → 57 | 18.82 → 18.71 | 21.68 → 20.88 | 6 → 5 | 6 → 4 | 16.53 → 13.96 | 17.2 → 16.7 |
| Auto | boss | 53 → 52 | 18.96 → 18.69 | 26.78 → 26.66 | 4 → 3 | 4 → 3 | 11.63 → 10.94 | 39.3 → 35.9 |

On this Mac every change is within the run-to-run noise measured for the bench (Auto moves by up to 3.7 W and
3 frames over 50 ms between two runs of main): the main thread was never what limited it. The changes matter where
the main thread is slower and the display is not exactly at the cap, which is the Windows case. **Not measured here:**
the geekom (Windows) and a phone. The Windows numbers are to be taken with `PERF_TRACE=1` on the geekom after #168,
like the [Windows baseline](#windows).

## Perf bench (2026-11-30)

`pnpm perf:bench` and `pnpm perf:compare` (issue 173, [decisions.md](decisions.md) "Perf bench"): fixed scenes in
headed Chrome on the machine's GPU, so a renderer, frame loop, HUD or netcode change has a before and after on one
machine ([worker-rules.md](worker-rules.md)). Never in GitHub Actions.

**Machine:** Mac mini Mac16,10, Apple M4 (10 cores, 16 GB), macOS (Darwin 25.1.0), one 60 Hz display;
Chromium 158.0.8127.38 (the e2e harness's) headed, `ANGLE Metal Renderer: Apple M4`; window 1440 × 900 at device ratio 2.

**Method:** `pnpm perf:bench` = `pnpm e2e perf-bench --headed` (`scripts/e2e/flows/perf-bench.mjs`): the e2e
throwaway stack (its own containers and ports) with the **production web bundle** under `vite preview` (debug kit
on), one level 30 Glossator in gear (`lvl30-geared`, god mode). Three scenes, each 10 s to settle and **60 s
measured**, at Graphics **Low** then **Auto**:

- **town**: Hearthmere's market with 20 extra figures (`__debug.crowd(20)`) and a say line every 1.5 s (the chat
  limit is 1 a second).
- **field**: Larkmeadow, W held while a right-drag turns the camera back and forth (the hero walks circles).
- **boss**: the Spill Basin with the inkwell (rank 2, level 32), 4 inkblot elites and 4 wisps kept up, every skill
  cast on the nearest foe each 250 ms.

A frame is a draw into the screen (`scripts/e2e/lib/frames.mjs`); fps p5 is the 5th percentile of the frames drawn
in each second; ft is the time between frames; long tasks from `PerformanceObserver`. GPU busy % and watts from
IOReport and `ioreg` (macOS, lib/power.mjs) or `typeperf` (Windows, busy % only); Chrome CPU % from CDP (100 = one
core). Output: `bench.json` and `bench.md` in `docs/playtest/runs/perf-bench/` (or `--out`); `PERF_SHOTS=1` adds a
screenshot per scene. `PERF_HEAP=1` records the main thread's JS heap after a forced collection at both ends of each
window (`heapStartMB`, `heapGrowthMB`); `PERF_ALLOC=1` samples allocations over the window (`allocMB`, `allocTop`,
`<graphics>-<scene>.heap.json`; take it in a run of its own). `PERF_PIN=0.7:1.5` holds Graphics Auto at one scale and
canvas ratio, as two builds must be compared. One run takes about 8 minutes.

### Baseline, main at `d45c0294`, two runs in a row

[Run 1](playtest/runs/perf-bench/main-1/report.md) / [run 2](playtest/runs/perf-bench/main-2/report.md) (one
number where both agree):

| Graphics | Scene | fps avg | fps p5 | ft p95 | ft p99 | >50 ms | >100 ms | long tasks | GPU busy % | GPU W | Chrome CPU % | scale |
| --- | --- | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: |
| Low | town | 60 | 60 | 18.44 / 18.04 | 18.79 / 18.6 | 0 | 0 | 0 | 75.5 / 70.2 | 2.25 / 1.66 | 16.9 / 19.4 | 0.55 |
| Low | field | 60 | 60 | 18.4 / 18.24 | 18.64 / 18.55 | 0 | 0 | 0 | 74.6 / 77.6 | 1.83 / 1.73 | 17.4 / 17.5 | 0.55 |
| Low | boss | 60 | 60 | 18.31 / 18.24 | 18.73 / 18.69 | 0 | 0 | 0 | 83.4 / 81.2 | 2.84 / 2.31 | 45.8 / 38.3 | 0.55 |
| Auto | town | 59.4 / 59.2 | 54 | 18.43 / 18.61 | 19.54 / 19.95 | 4 | 1 / 0 | 3 | 88.9 / 88.3 | 8.69 / 7.87 | 18.9 / 24.4 | 1.08 / 0.83 |
| Auto | field | 58.6 / 59.4 | 53 / 55 | 18.91 / 18.39 | 22.05 / 20.81 | 7 / 5 | 1 / 0 | 6 / 4 | 96.1 / 97.9 | 13.19 / 16.84 | 28.6 / 19.5 | 0.9 / 0.91 |
| Auto | boss | 57.8 / 58.3 | 51 / 49 | 19.63 / 19.69 | 31.81 / 26.92 | 5 / 4 | 1 / 4 | 5 / 4 | 93.4 / 89.8 | 14.44 / 11.92 | 35.6 / 36.2 | 0.53 / 0.56 |

- **Low holds the 60 Hz cap everywhere** with no frame over 50 ms and no long task, at about 2 W of GPU. Frame times
  sit at the display's 16.7 ms with p95 near 18.4 ms: on this Mac a change shows first in **GPU watts** and
  **Chrome CPU**, then in frame times once the frame no longer fits.
- **Auto runs the GPU near full** (88–98 % busy, 8–17 W) and pays for it: fps p5 49–55, 4–7 frames over 50 ms a
  minute, and a few long tasks (64–109 ms) in every Auto scene, at the moments its scale steps (the canvas resizes).
  In the boss fight it settles at scale 0.53–0.56 and ratio 1, Low's size with high quality.
- **Run-to-run noise:** Low moves by under 0.6 W and 8 points of CPU; Auto by up to 3.7 W, 9 points of CPU, 5 ms of
  p99 and 3 frames over 100 ms, because its adaptive scale lands differently each run. `perf:compare`'s thresholds
  sit above every change seen between the two runs in either direction: run 1 against run 2 and run 2 against run 1
  report **no regression** ([compare](playtest/runs/perf-bench/main-1-vs-main-2.md)).

### A deliberate slowdown: Graphics forced to High

`setGraphics` patched for one run to apply `GRAPHICS.high` whatever the mode (never committed),
[run](playtest/runs/perf-bench/forced-high/report.md), then `pnpm perf:compare main-1/bench.json
forced-high/bench.json` ([table](playtest/runs/perf-bench/main-1-vs-forced-high.md)): **15 regressions, exit 1**,
all at Low, where the scale went 0.55 → 1 and the ratio 1 → 2:

| Scene (Low) | fps avg | fps p5 | ft p95 | ft p99 | GPU busy % | GPU W |
| --- | --: | --: | --: | --: | --: | --: |
| town | 60 → 58.1 ✗ | 60 → 51 ✗ | 18.44 → 19.87 | 18.79 → 21.01 | 75.5 → 97.9 ✗ | 2.25 → 17.5 ✗ |
| field | 60 → 53 ✗ | 60 → 50 ✗ | 18.4 → 21.81 ✗ | 18.64 → 22.27 | 74.6 → 98.3 ✗ | 1.83 → 16.46 ✗ |
| boss | 60 → 42.3 ✗ | 60 → 30 ✗ | 18.31 → 33.29 ✗ | 18.73 → 40.56 ✗ | 83.4 → 100 ✗ | 2.84 → 16.13 ✗ |

Auto already starts at high quality and adapts its scale down, so the patch left it within noise there (no flag):
the compare tells a real change from run-to-run noise.

### Windows

The geekom's numbers are in "Windows (geekom): boss, crowd and Graphics Auto" above (issue 170). **The boss rows of
this section are not a boss fight:** the top-up never counted the inkblots (drawn as puffcaps) and kept spawning them,
so the scene grew to hundreds of creatures through each run (fixed in issue 170). The flow runs on Windows as on the Mac; GPU busy % there comes from `typeperf` (no watts), and its ratio is 1
(`PERF_DPR`).

## Windows (geekom): sign-in before the world (2026-11-30)

Players on Windows said the game lags and that signing up "is stuck" (Mac players did not). Measured on the GEEKOM A8
MAX of the sections below: Ryzen 9 8945HS, Radeon 780M (driver 32.0.21030.2001), Windows 11 Pro 26200, one 1920 × 1080
display at 100 % (pixel ratio 1), Chrome 158.0.8127.88 and Edge 157.0.4341.46 on ANGLE D3D11 (`chrome://gpu`:
`ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11-32.0.21030.2001)`, display type
`ANGLE_D3D11`, GPU compositing on). Fix: [decisions.md](decisions.md) "Windows: the sign-in card before the world".

**Method.** `node apps/web/tools/load-bench.mjs` (new): the installed browser, headed on the real GPU, a new profile
each run (cold HTTP and shader caches; the AMD driver's own shader cache is not cleared), 1600 × 900. An init script
records when the HUD, the sign-in card and the card **usable** (its first field enabled and the topmost element: no
loading screen over it) appear, the first draw call, the loading screen leaving and the world shown, plus long tasks,
long animation frames, main-thread stalls, every program's status wait and rAF frames per second. As soon as the card
is usable the bench clicks its first field and types a key every 250 ms for 20 s (`--pause=6000`: a 6 s pause after
every 6th key); **typing** is Chrome's Event Timing for each keydown, from the key to the next paint (entries over
16 ms). Phone: `--phone --net=4g`, 915 × 412 held sideways at pixel ratio 2.625 with touch, an Android user agent, CPU
4× slower and Lighthouse's slow 4G (150 ms RTT, 1.6 Mbit/s down, 750 kbit/s up); it is the same Windows GPU, so its
graphics are D3D11's, not a phone's. "Local" is `vite preview` of the production bundle: `main` at `202ff873` (with
the first-load screen, #165) and this branch. Live is https://unfinishedhand.birchapps.com/play/?lang=vi. All runs,
shots and a short report: `docs/playtest/runs/windows-signin/`.

**What was wrong.** On D3D11 a program's first draw into a target with more than one output builds its pixel shader
again for that output layout, on the GPU process' main thread, which also paints the page. The title then "warmed"
the ~40 figure programs one draw every 400 ms (#119), each holding the GPU process 0.5–3 s: for 35–40 s after the
world appeared the page drew **1–6 frames a second**, and a key typed in the sign-in card showed **1–5 s late**. The
main thread was free all along (2 ms in program status reads); the waits were all in the GPU process. Experiments on
the local bundle: without the warm-up typing was p95 32 ms; the ~40 later programs compiling (ANGLE's worker threads)
starve only the canvas, not the page. The title's own first frame holds the GPU process 3–14 s (it builds the world
and hero programs for their outputs), which the loading screen used to cover.

| Run | HUD (s) | Sign-in usable (s) | World shown (s) | Typing, key to paint p50 / p95 / worst (ms) | Keys over 200 ms |
| --- | --- | --- | --- | --- | --- |
| Live `main`, Chrome | 0.9 | 10.7 | 10.7 | 976 / 4432 / 4960 | 70 of 76 |
| Live `main`, phone, slow 4G | 4.5 | 10.5 | 10.5 | 1216 / 2336 / 2856 | 50 of 57 |
| Live before #165, Chrome (2 runs) | 11.8–12.6 | 18.8–19.7 | – | 1512 / 3624 / 4416 | 65 of 73 |
| Live before #165, Edge | 97.1 | 108.3 | – | 960 / 4456 / 5232 | 74 of 77 |
| Local `main`, Chrome (2 runs) | 0.9 | 11.1–12.3 | 11.1–12.3 | 1016–1576 / 4000–4064 / 4504–4792 | 66 of 74, 71 of 76 |
| Local `main`, Edge | 0.6 | 6.8 | 6.8 | 992 / 3568 / 4360 | 71 of 77 |
| Local `main`, phone, slow 4G | 4.2 | 10.8 | 10.8 | 1376 / 4680 / 5208 | 52 of 54 |
| **Branch, Chrome (2 runs)** | 0.8–0.9 | **1.1–1.2** | 36.3 (15 s after the last key) | **24 / 32 / 32** | 0 of 77 |
| **Branch, Edge** | 0.5 | **0.9** | 36.1 | **24 / 32 / 32** | 0 of 77 |
| **Branch, Chrome, 6 s pauses** | 0.9 | 1.2 | 76.4 | **24 / 32 / 32** | 0 of 54 |
| **Branch, phone, slow 4G** | 4.1 | **4.4** | 39.1 | **24 / 32 / 48** | 0 of 57 |
| Nobody types: local `main` / branch | 0.5 / 0.5 | 6.0 / 0.8 | 6.0 / 4.0 | – | – |
| Rejected: a 5 s quiet in a field, 6 s pauses | 0.8 | 1.2 | 7.5 | 32 / 14120 / 14648 | 19 of 49 |

The 5 s rule let the first frame start in a 6 s pause; the next keys then waited up to 14.6 s, so a focused field waits
15 s. Live before #165 the HTML and the code came over this machine's link slowly (first byte 3.6–8.3 s, a 36 KB file
up to 8 s from Cloudflare, one Edge run with the scripts not loaded after 180 s and another painting at 97 s); the same
day later the first byte was 0.23 s. That link, not the game, made those loads long; it varies by the hour.

**The bytes (phone, slow 4G).** 525 KB over the wire (brotli). The game text of the page's language now loads beside
the boot chunk (start.ts) instead of after it: on the latency-bound live link that is one round trip (0.3 s in the
waterfall); on slow 4G, where the bandwidth is the limit, the HUD came at the same time (4.1–4.3 s against 4.2–4.5 s).
After the files the phone profile spent about 1.1–1.4 s in long tasks (the boot, `view.fill`), 4× slower CPU.

**In the game** (unchanged by this; `pnpm e2e render-perf` on the branch, headless Chrome on the 780M, 1440 × 900 at
pixel ratio 2, report `docs/playtest/runs/render-perf/windows-signin/`): Graphics **Auto holds 60 fps in every scene**,
the field, the market, the crowded market and both boss fights (scale 0.63–0.8); untimed at scale 1.0 (High) the market
holds 60, the crowded market 42–43 fps, the Glossator boss fight 43.5 and the Tamer's 33.5. GPU ms at scale 1.0: field
10.3, market standing 11.9, walking 17.2, crowded market 22.2–23.0, boss 22.7, Tamer boss 26.6. The heavy scenes are
GPU bound at High and pixel ratio 2 and Auto lowers the scale to hold 60; on the live site at pixel ratio 1 the earlier
table ("Windows (geekom), the live site") holds 60 fps in town, field and fights. No Windows quality tier was added:
Auto already holds 60 on this machine.

**Not measured:** other Windows GPUs (Intel, NVIDIA), Firefox, a real phone, the branch on the live site (not deployed),
the realm card when the first frame starts there (a player who signed in without a 15 s pause gets the title's first
frame 2 s after the card changes: its clicks paint up to the frame's 3–14 s late, as `main`'s loading screen made them
wait before).

## First load (2026-11-30)

The first-load screen of `/play/` ([client.md](specs/client.md) §12.3, [decisions.md](decisions.md) "A first-load
screen in the page itself"). Apple M4 (10 cores, 16 GB), headless Chrome (Playwright), the production web bundle with
the debug kit on the local e2e stack, `pnpm e2e loader` (report and shots: `docs/playtest/runs/loader/`). Slow 4G is
Chrome DevTools' preset through CDP (562.5 ms latency, 1.44 Mbit/s down, 675 kbit/s up) with the cache off.

| | Number |
|---|---|
| `play/index.html` with the screen (markup, CSS with the two font faces, script, the lines of both languages) | 19.3 KB raw |
| Files the bar counts (the entry, the boot chunk and their static imports, raw) | 1.34 MB, the text of a language 191 KB (en) / 224 KB (vi) |
| Slow 4G, cold (vi, 1280 × 720): first byte → first paint, the screen in it | 571 → 655 ms (budget: on screen within 500 ms of the first byte: **met**, 84 ms) |
| Slow 4G: 100 %, the screen gone, sign-in | 6.28 s, 6.60 s; 71 steps of the %, never back, the biggest step 7 points |
| Slow 4G: where the wait goes | the code 4.15 s, the text 5.08 s, the first frame 5.22 s: about 94 % downloading |
| Return visit (en, warm cache, 3 reloads) | the screen left 161–167 ms after the page drew it, the card (it fades in from 200 ms) never visible |
| A stall (the boot chunk never answered) | the stall card at 21.5 s, the bar held at 55 % |
| Windows Chrome and Edge user agents (en, 1920 × 1080, slow 4G) | 100 % at 6.04 s and 6.01 s, 68 and 71 steps, never back |
| Reduced motion (the boot chunk held 1.5 s) | no fade, the screen gone 174 ms after 100 % |

**The weights.** The bar gives the two downloads 70 % (shared by their bytes in the build), the graphics 25 % and the
account 5 %. Over slow 4G the downloads are about 94 % of the wait; on Windows (ANGLE D3D11, "Windows (geekom): the
shader compile" below) the files come in a fraction of a second and the first frame is drawn at about 9.6 s. Both
are inside what the bar absorbs without a long crawl: a step done early lets the bar run ahead at once, and the eased
step keeps moving (at most to 85 % of what is left of it) while nothing is reported.

**Not measured:** a real Windows, iPhone or Android device (the Windows runs above are a user agent on this Mac, the
phone sizes an emulated viewport with touch), Safari and Firefox, a real 4G network.

## Wasm size after the arena removal (2026-11-29)

Apple M4 (10 cores, 16 GB), `pnpm --filter rust-api build:wasm` (`wasm-release` + `wasm-opt -O3`), the size step of
`scripts/bench-gate.mjs` (brotli quality 11). The wasm now holds only the zone client (`ZoneSim`, `ZoneChunks`), the
contract exports and the rules parity exports.

| | Raw | Brotli | Budget |
|---|---|---|---|
| `rb_bin_wasm` | 242 156 B (236.5 KB) | 74 050 B (72.3 KB) | 300 KB brotli: **met** |

`bench-gate.json` had a stale size baseline of 36 727 B from before the zone sim (it was 93.2 KB brotli with the arena
and zone sims together, "Zone client" below). The baseline is now 74 050 B, `max` 150 000 B (about 2×).

## Reference run (2026-11-27)

Apple M4 (10 cores, 16 GB), macOS 15.5, rustc 1.99.1, Node 24, criterion 0.8.2. The machine was a shared
developer machine (load average about 2). Code: this PR on `main` at `47c005e` (M5). Ranges span the runs made
for this ticket.

- **Native:** criterion medians, cargo profile `game-release`.
- **Wasm:** `scripts/bench-wasm.mjs`: the shipped build (`wasm-release` + `wasm-opt -O3`, simd128) under Node (V8),
  600 warm-up ticks, then 3 000 timed ticks. It is **not** a browser worker.
- **Load:** "50k" is 8 bot players, 256 projectile slots and 50 000 decorations at 60 Hz. "arena8" is the online world:
  8 players all firing, no decorations.

## Budgets

| Budget | Limit | Measured (median) | Result |
|---|---|---|---|
| `World::tick` native, 8p + 50k | ≤ 1.5 ms | 0.055 ms | **met** |
| `World::tick` in wasm, desktop (timed as `Sim::step`: merge, apply, tick, copy events) | ≤ 3 ms | 0.059 ms (p99 0.065) | **met** (Node) |
| `Sim::write_snapshot` in wasm, all 50k visible | ≤ 1 ms | 0.057 ms (p99 0.061) | **met** (Node) |
| `Sim::write_snapshot` in wasm, 48 × 28 u camera | ≤ 1 ms | 0.074 ms (p99 0.082) | **met** (Node) |
| `state_hash`, 50k, native | ≤ 1 ms | 0.51–0.54 ms | **met** |
| `Pcg32` draw | < 2 ns | 0.93–1.00 ns | **met** |
| `copy_from`, arena8 (rollback ring) | ≤ 10 µs | 0.093 µs | **met** |
| Predicted step, arena8: `apply` + `tick` + `copy_from` (sim part only, no netcode) | ≤ 0.25 ms | 0.00068–0.00073 ms | **met** |
| Allocations after `new`: `apply`, `tick`, `state_hash`, `save_into`, `load`, `copy_from`, `InputMerger` | 0 | 0 | **met** |
| Allocations after `new`: `Sim::step` + `write_snapshot` (native build, 600 frames) | 0 | 0 | **met** |
| wasm size, brotli | < 300 KB (hard cap 1 MB) | 35.9 KB (110.5 KB raw) | **met** |

No budget in the list above was missed.

**Not measured:** the mobile budgets (tick ≤ 8 ms, snapshot ≤ 2.5 ms: no device), the TypeScript unit budgets (client.md §14 T6;
browser budgets are in the last section), and the room step and 16-tick reconcile
budgets of server.md (they need `rb_game_room` and `rb_sim_netcode`, outside this ticket).

The wasm includes M5's online sim (`NetSim`, feature `net`), which this ticket does not test or time. Before M5 it
was 22.6 KB brotli.

## Baselines without a budget

| Bench (native) | Median |
|---|---|
| `save_into_50k` | 0.28 ms |
| `load_50k` (validate, then store) | 0.34 ms |
| `copy_from_50k` | 28 µs |
| `snapshot_write_50k_all_visible` | 54 µs |
| `snapshot_write_50k_culled` | 108–128 µs between runs |

In both builds the culled snapshot is slower than the all-visible one, although it marks fewer slots visible
(about 7 000 against 50 000). The cause was not profiled. It is far inside the budget.

## Bench gate

`scripts/bench-gate.mjs`, the last step of `pnpm gates:game`, runs the native benches left (`rng_next_u32_x1000`; the
sim and snapshot benches above went with the arena world) and the wasm brotli size, and fails when one is over its
`max` in `apps/rust-api/bench-gate.json`, when a bench has no limit, or when a limit has no bench. `max` is about 2× the recorded baseline and never above the budget: most budgets are more than 10× above today's
numbers, so a gate at the budget would miss a large regression. `state_hash_50k` is the exception: its `max` is the
1 ms budget, a little under 2× its baseline.

The limits are absolute times from the reference machine. A slower machine or a heavily loaded one can fail the gate
without a code change.

## Rerun

```sh
pnpm gates:game                       # tests, quest fuzz, wasm build, rules parity, bench gate
pnpm --filter rust-api build:wasm
node scripts/check-rules-parity.mjs   # native ↔ wasm zone rules
node scripts/bench-gate.mjs           # benches + limits
```

`pnpm gates:game` needs `pnpm install`, the `wasm32-unknown-unknown` target and the pinned `wasm-bindgen-cli`
(`build-wasm.mjs` prints the install line).

## Browser: client budgets (T7, T8)

Browser measurements of the client against the desktop budgets of `docs/specs/client.md` §0.2 (tickets T7 and
T8 of §14), taken 2026-11-27 on `main` at `b099b26` plus the renderer upload and allocation follow-up, at 50,000
decorative entities, 60 Hz ticks, offline (`?online` was not tested). "Before" means `main` before the follow-up. The frame tables are from the run before the branch was rebased onto
`cda019e` (#15–#18); the smoke tests, the full perf suite and the headless uncapped runs passed again after the
rebase, and the ranges in the budget table and under "Allocations" cover that run too.

### Machine

| | |
|---|---|
| Machine | Mac mini (Mac16,10), Apple M4: 10-core CPU (4P + 6E), 10-core GPU (Metal 4), 16 GB |
| Display | 4K panel at "looks like 1920×1080", 60 Hz |
| OS | macOS 26.1 (25B78) |
| Browser | Google Chrome 158.0.8127.38, ANGLE Metal |
| Toolchain | Node 24.14.1, pnpm 10.34.8, `@playwright/test` 1.65 |

One fast desktop machine. Mobile budgets, other GPUs, other browsers and GPU time are **not measured**.

### How to rerun

```sh
pnpm install && pnpm generate && pnpm --filter web build
pnpm --filter web test:e2e    # smoke: tiers × renderers, hidden tab (about 2 min)
pnpm --filter web test:perf   # frames, heap, wasm, mobile viewports, start-up (about 20 min); keep the machine idle
```

Both use the installed Google Chrome and start `preview` (:4173, isolated: tiers A, D) and
`preview:noisolation` (:4174: tier B). `hidden.spec.ts` opens a headed Chrome window (`CHROME_PATH` if it is not
in the default place). Frame runs write `apps/web/test-results-perf/*.json`. Their variants:
`HEADED=1`, `DPR=2`, `UNCAPPED=1` (no vsync), e.g. `HEADED=1 DPR=2 pnpm --filter web test:perf perf.spec`.
`heap.spec.ts` fails a renderer that allocates more per frame than its ceiling ⁵. `ALLOC_TOP=30` prints more allocators; run `pnpm --filter web exec vite build --minify false` and then
`pnpm --filter web exec playwright test --project=perf heap` for readable names.

### Budgets

| Budget (desktop) | Limit | Result | Verdict |
|---|---|---|---|
| FPS | ≥ 60 | 59.9–60.1 at vsync, all tiers and renderers ⁶ | **met** |
| Main thread per frame, p95 | ≤ 6 ms | worst 3.50 ms (D, 3D WebGPU); worst single frame 26.9 ms, once ⁷ | **met** |
| No tearing | 0 | `torn` 0 and `tornDraws` 0 in every run | **met** |
| `World::tick` in wasm | ≤ 3 ms | p95 0.080 ms (max 0.93) ¹ | **met** |
| `write_snapshot` | ≤ 1 ms | p95 0.115 ms (max 0.41) ¹ | **met** |
| Worker JS per tick | ≤ 0.6 ms | not separable: the engine times the whole tick | **not measured** |
| Worker total per tick | ≤ 5 ms | tier A avg 0.17–1.45 ms, max 6.0 ms (7.0 ms in one headed uncapped run); tier B max 10.0 ms in one run after the rebase | **met** on average; single ticks over in some runs |
| Main: acquire, p95 | ≤ 0.05 ms | A ≤ 0.02 ms; B mean 0.03–0.05 ms (p95 reads 0.1, one timer step) ² | **met** (A); B at the limit |
| Main: instance upload, p95, 3D | ≤ 1 ms | 0.05–0.83 ms ³ | **met** |
| Main: instance upload, p95, 2D | ≤ 1 ms | 0.05–0.64 ms; longest single upload 1.34 ms before the rebase (before: p95 0.14–1.44 ms) ⁴ | **met** |
| Main: render submit, p95, three.js | ≤ 4 ms | ≤ 3.27 ms, vsync and uncapped (before: uncapped WebGL2 4.8–5.2 ms) | **met** |
| Main: render submit, p95, PixiJS | ≤ 3 ms | ≤ 0.95 ms | **met** |
| Main: input + camera + HUD | ≤ 0.3 ms (HUD frame ≤ 1 ms) | p95 ≤ 0.2 ms; single frames up to 2.5 ms | **met** at p95 |
| Draw calls, three.js | ≤ 12 (plan 8) | 8 (before: 9) | **met** |
| Draw calls, PixiJS | ≤ 8 | 4 | **met** |
| Allocations per frame, tiers A and D | 0 | 435–835 B in 3D (before 3.6–4.1 KB), 1.3–1.4 KB in 2D (unchanged) ⁵ | **missed** |
| Heap after GC, 60 s (T8) | no growth trend | +59 to +84 KB per run, flattening; slope 54–79 KB/min | **met** |
| First frame (T7) | < 3 s, no console errors | 62–97 ms, all tiers × renderers | **met** |
| wasm size, brotli | < 300 KB (cap 1 MB) | 41.7 KB (128.0 KB raw; includes the online sim) | **met** |

The engine's own share (§8.6) has no separate mark; its steps are inside "acquire" and the total.

1. `wasm.spec.ts`: the built module stepped 3,000 times in a hot loop on the page's thread, seed 1, 7 bots, no
   player input, cull rect at ±30 and whole-arena. In the real worker, which sleeps between ticks, a whole tick
   (wasm, slot copy, events) takes longer than these two calls add up to: see "worker total".
2. A page without cross-origin isolation gets a 100 µs timer, so tier B times are coarse. In tier D "acquire"
   includes the sim tick (p95 1.4–1.7 ms) and is not comparable with this budget.
3. three.js uploads to the GPU inside `render`, so its upload number is the copy into the attribute arrays and
   the GL/WebGPU transfer is part of render submit. The transfer fell from about 3.15 MB and 30 calls per frame to
   about 1.6 MB and 19 calls (counted at `bufferSubData` / `writeBuffer`, 50k): three re-uploads
   `DynamicDrawUsage` attributes on every render, and the instance attributes now use `StreamDrawUsage`.
4. PixiJS uploads synchronously, so its number includes `bufferSubData` of about 1.6 MB per tick. It was not
   buffer re-creation, resizing or a texture upload: a steady frame calls no `bufferData` or `texImage2D`. Two
   things were found. The 1.6 MB was copied twice on the main thread (into Pixi's array, then into GL); the second
   renderer change removes the first copy. And identical runs differ about threefold: in slow runs a fixed
   100,000-step loop also took 0.28–0.30 ms instead of 0.1 ms, so the mostly idle main thread itself ran slower
   (core placement or clock speed is the likely reason, not verified; the match was not exact). The fix does not
   remove that spread; it keeps the slow case well under the budget. The 0.05–0.64 ms range includes both kinds
   of run.
5. See "Allocations" below.
6. Vsync, headless and headed. A temporary counter showed that neither renderer skipped a draw at vsync
   (12 runs of 10 s: 3 renderers × 2 zooms, headless and headed).
7. One A 3D WebGL2 arena run had one 26.9 ms `draw`. Apart from it the worst frame was 10.3 ms (B, WebGL2),
   11.5 ms in the uncapped runs. Headless WebGL2 also sometimes misses one 60 Hz frame in a 20 s run while the
   main thread's longest frame is under 3 ms: arena runs, 3 of 11 with the GPU queue bound and 3 of 11 without
   it; 0 of 3 on `main` before the follow-up, too few to compare. Not diagnosed.

### Allocations

CDP `HeapProfiler`, 20 s after 80 s of warm-up, collected objects included, 1 KB sampling. `heap.spec.ts` fails a
run above the ceiling. The numbers, what was removed and what is left are in
"Front-end performance pass" below. The T8 follow-up on 2026-11-27 had brought 3D from 8.6–9.0 KB to 3.7–4.0 KB
(`docs/decisions.md`, "Renderer upload and allocation").

### Frames

Headless Chrome, 1920×1080, DPR 1, vsync, 5 s warm-up then 20 s walking and firing. "play" is the game camera
(`zoom=28`, about 10–16k entities visible); "arena" shows all 50k (`zoom=220`). Times in ms; "total" is the
engine's whole rAF callback, "busy" is Chrome's main-thread task time per frame.

| Run | FPS | total p50 / p95 | busy | upload p95 | submit p95 | calls |
|---|---|---|---|---|---|---|
| A 3D WebGPU play | 59.9 | 0.95 / 1.82 | 1.19 | 0.21 | 1.77 | 8 |
| A 3D WebGPU arena | 60.1 | 0.62 / 1.15 | 0.93 | 0.11 | 1.10 | 8 |
| A 3D WebGL2 play | 60.0 | 0.30 / 0.40 | 0.44 | 0.11 | 0.37 | 8 |
| A 3D WebGL2 arena | 59.9 | 0.27 / 0.41 | 0.54 | 0.09 | 0.37 | 8 |
| A 2D play | 60.1 | 0.60 / 0.95 | 1.06 | 0.56 | 0.87 | 4 |
| A 2D arena | 60.0 | 0.63 / 0.97 | 1.13 | 0.57 | 0.89 | 4 |
| B 3D WebGPU play | 60.0 | 1.80 / 2.80 | 2.04 | 0.30 | 2.60 | 8 |
| B 3D WebGL2 play | 59.9 | 1.60 / 2.10 | 1.98 | 0.70 | 1.90 | 8 |
| B 2D play | 59.9 | 0.20 / 0.80 | 0.71 | 0.30 | 0.60 | 4 |
| D 3D WebGPU play | 60.0 | 1.08 / 3.50 | 1.48 | 0.13 | 1.95 | 8 |
| D 3D WebGL2 play | 60.0 | 0.91 / 2.19 | 1.34 | 0.22 | 0.89 | 8 |
| D 2D play | 60.0 | 1.39 / 2.19 | 1.79 | 0.30 | 0.58 | 4 |

Triangles: 745,698 in 3D, 100,528 in 2D. Dropped ticks, skipped snapshots and stale frames: 0 in every run of this
table (one B 2D run after the rebase had 3 stale frames). Times on this machine differ a lot between identical runs ⁴: another full run the same day, before the 3D
queue bound, had A-tier totals of 0.16–0.64 ms p95 and 2D upload p95 of 0.10 ms. Do not read small differences
between rows or against older results as effects of a change.

#### Headed and uncapped (tier A)

Total p50 / p95 in ms. "Uncapped" turns vsync and the frame rate limit off.

| View | headed DPR 1 | headed DPR 2 | headless uncapped: rAF/s, total | headed uncapped: rAF/s, total |
|---|---|---|---|---|
| 3D WebGPU play | 1.23 / 1.80 | 1.19 / 2.38 | 177, 0.07 / 1.82 | 169, 0.11 / 1.20 |
| 3D WebGPU arena | 1.81 / 2.32 | 1.09 / 1.99 | 170, 0.08 / 2.15 | 173, 0.10 / 1.17 |
| 3D WebGL2 play | 0.55 / 1.10 | 0.26 / 0.52 | 171, 0.10 / 1.36 | 174, 0.13 / 0.64 |
| 3D WebGL2 arena | 0.49 / 0.64 | 0.37 / 0.82 | 172, 0.11 / 1.46 | 172, 0.09 / 0.45 |
| 2D play | 0.18 / 0.30 | 0.25 / 0.47 | 179, 0.07 / 0.66 | 182, 0.03 / 0.20 |
| 2D arena | 0.23 / 0.35 | 0.22 / 0.38 | 188, 0.02 / 0.32 | 184, 0.07 / 0.25 |

Headed runs held 60 FPS with a longest frame gap of 18.7 ms.

**Uncapped stalls.** Without vsync nothing limited how far the page ran ahead of the GPU, and a GL or WebGPU call
then blocked the main thread while the queue drained: up to about 1 s in 2D (`bufferSubData`; reading a pixel back
every frame or dropping the uploads also removed the stalls, orphaning the buffer did not). 3D did not stall
before the follow-up (longest gap 14–18 ms), because its heavier frame throttled itself; with that cost removed it
blocked for 0.22–0.82 s until it got the same bound. Now both renderers skip a draw while the GPU is more than two
draws behind (`gpu-queue.ts`). In 30 uncapped runs with the bound (headless and headed) the longest frame gap was
25.1 ms; in the 24 of them that time the main thread, its longest frame was 4.6 ms, apart from two of about 11 ms.

The price: uncapped rAF/s is no longer a measure of rendering headroom. It counts callbacks whose draw was
skipped (about a quarter), and it is lower than before in 3D (WebGPU 676–749 and WebGL2 296–309 before; 169–189
for all renderers now). The 99th percentile gap is about 24 ms; why headless and headed Chrome wait that long
after some frames was not established.

### Tiers and hidden tab (T7)

- Tiers A (worker + `SharedArrayBuffer`), B (page without COOP/COEP, transferred buffers) and D (`?tier=D`) run
  with 3D WebGPU, 3D WebGL2 and 2D: they tick at 60 Hz, take keyboard input and report no console errors.
- Hidden tab, really hidden by Chrome (tier A, 30 Hz): no tick during 6 s hidden, about one second of ticks in
  the first second back (no catch-up), RESYNC frames seen, no new dropped ticks, `torn` 0.
- Tiers B and D have the hidden-tab check only with `document.hidden` overridden (rAF keeps running).

## Browser: front-end performance pass (2026-11-28)

Before = `main` at `a3cb13d`; after = this change. Both were measured in one session on one machine: Mac mini
M4 (16 GB), macOS 15.5, Google Chrome 157.0.8103.81 (headless, ANGLE Metal), Node 24.22.1, shared developer machine
(load average 1.5–4.5). These are not comparable with the T7/T8 tables above (another Chrome and OS version).

### 3D allocations (`heap.spec.ts`, 50k)

| Bytes per frame | Before | After | Ceiling now |
|---|---|---|---|
| A / D 3D WebGL2 | 3,955 / 4,057 | **437 / 534** | 700 |
| A / D 3D WebGPU | 3,893 / 3,623 | **715 / 835** | 1,000 |
| A / D 2D (not changed) | 1,337 / 1,376 | 1,302 / 1,426 | 1,750 |

A second run of the same renderer code read 435 / 551 (WebGL2) and 690 / 808 (WebGPU). Heap after a forced GC over
60 s: a slope of +38 to +71 KB per minute, before and after (limit 1 MB).

**Garbage collections** on the page's main thread, tier A, 120 s of play after 40 s (Chrome trace, `MinorGC` and
`MajorGC` events):

| 3D | Minor GCs before → after | Major GCs before → after | All GC time in the 120 s | Longest pause |
|---|---|---|---|---|
| WebGL2 | 28 → 3 | 1 → 1 | 17.7 → 5.0 ms | 1.4 → 2.2 ms |
| WebGPU | 26 → 5 | **26 → 4** | 61.3 → 11.5 ms | 2.5 → 1.7 ms |

So GC still runs in steady state, far less often. Zero is not reached. (One run each; the one major GC on WebGL2
was the longest pause both times.)

**What was removed** is in `patches/three@0.187.0.patch`, found with `heap.spec.ts` on an unminified build,
`ALLOC_STACK`, and `--js-flags="--no-turbo-inlining --no-maglev-inlining"` (which charges each allocation to the
function that makes it):

| In three r187, B/frame (unminified, 40 s warm-up, WebGL2) | Cause |
|---|---|
| `Attributes.update` ≈ 1,300 | the dispose closure of its first-time branch captured the parameter, so V8 made a context on **every** call |
| `bindBufferBase` ≈ 500 | a `` `${target}-${index}` `` string per uniform buffer per draw |
| frustum ≈ 250 | rebuilt every render, with every mesh `frustumCulled = false` |
| cache keys ≈ 200 | the same five numbers hashed again into a new boxed number; a list emptied with `length = 0` |
| uniform update ranges ≈ 270 | `Set.clear()` and `length = 0` free storage that the next frame allocates again |
| render contexts, timestamp ids ≈ 270 | strings built per pass, timestamps off |
| render lists, node lookups, fog and background closures, WebGPU pass state | the same patterns, tens of bytes each (WebGPU's per-pass state object and its draws: about 200) |
| per-object loops ≈ 1,400 online, 20 s after start | `for…of` iterator objects; now indexed |

**Pixels:** patched and unpatched three, built from the same app code, drew **identical** canvases (0 differing
pixels) in 16 comparisons: WebGL2 and WebGPU, `zoom` 28 and 220, tier D stepped to the same tick (90 single ticks
with a draw between, a 301-tick jump, 31 more, then a resize).

**What is left**, tier A, B/frame (sums of the profile's functions; "after" run above):

| What | WebGL2 | WebGPU | Why it stays |
|---|---|---|---|
| GPU fence (`gpu-queue.ts`) | no measurable cost | ≈ 215 (`draw` + `then`) | one `onSubmittedWorkDone` promise and its reaction per frame. Without it the uncapped page stalled up to 0.8 s. A build without the fence (80 s warm-up) went from 683 to 517 B on WebGPU, so about 170 of the row is the fence itself; WebGL2 did not change (418 → 435) |
| WebGPU per-frame objects | — | ≈ 150 | `beginRender`, the pass descriptor, `finishRender`: the API hands out new texture, view, encoder, pass and command-buffer objects every frame |
| our frame loop | ≈ 210 | ≈ 205 | engine `frame` and the app's `onFrame` (75–95 each), input sample, `acquire`, frame stats. The source makes no object, array, string or closure per frame there. Most likely numbers V8 boxes; **not verified** (the profile has no object types) |
| `ThreeRenderer.draw` itself | ≈ 80 | (in the fence row) | as above: timers and numbers |
| three r187 | ≈ 115 | ≈ 110 | `_getFrameBufferTarget`, the GL clear, `writeBuffer`'s caller, the node frame's clock, background update, `_renderScene`: 10–35 each |
| no script frame | 30 | 38 | the browser's own, charged to no function |
| **total** | **437** | **715** | |

A 240 s warm-up did not lower the totals (WebGL2 459, WebGPU 746), so what is left is not only code V8 has not
optimized yet.

### Online play path (`netheap.spec.ts`, one page against a real `bins/game` node, 1 player, 20 s warm-up)

Unminified builds. Tier D runs the socket and `NetSim` on the page, so it shows the receive path; tier A shows what
the page itself does (the worker's heap is not profiled).

| Run | B/frame before → after | Main-thread ms/frame before → after |
|---|---|---|
| A 3D WebGL2 | 4,243 → **672** | 0.23 → 0.11 |
| D 3D WebGL2 | 4,767 → **972** | 0.36 → 0.28 |
| A 2D | 1,644 → 1,486 | 0.21 → 0.14 |
| D 2D | 2,086 → 1,831 | 0.14 → 0.19 |

Busy time at this size is noisy (a second run: 0.11, 0.21, 0.32, 0.25). DOM writes: only the net panel's text, 39–40 in
10 s (its 4 Hz update), before and after; the HUD wrote nothing while nothing changed.

- **Receive path:** the one allocation of ours per message is the `Uint8Array` that copies the socket's
  `ArrayBuffer` into the wasm inbox; there is no other way to copy it. The outbox now reuses one view per message
  position and length (it made a view and a `subarray` per send, about 60–110 B/frame), and the stats `DataView` is
  kept. `ws.onmessage` still shows 140–175 B/frame in tier D; that includes the view and the calls inlined into it.
- **The wasm boundary** passes only numbers (the wasm-bindgen glue returns no array or object from these calls).
- **Net panel:** its graph is redrawn at 1 Hz instead of 4 Hz (`line`: 140–190 → 33–40 B/frame). Its text is
  still built at 4 Hz (`update`, `join`, about 100 B/frame), and `report` copies the stats object for its listener
  at 4 Hz (about 75–95 B/frame).
- **Input:** `pointermove` no longer calls `getBoundingClientRect` (a new rect per event).

### Frames (`perf.spec.ts`, 1920×1080, DPR 1, 50k, 20 s)

Main-thread total per rAF, ms. Every run before and after held 59.9–60 FPS with 8 (3D) or 4 (2D) draw calls.

| Run | p95 / p99 before | p95 / p99 after | busy ms/frame |
|---|---|---|---|
| A 3D WebGPU play | 2.83 / 4.14 | 2.77 / 3.00 | 3.01 → 2.81 |
| A 3D WebGPU arena | 4.33 / 4.63 | 3.99 / 4.63 | 3.60 → 2.98 |
| A 3D WebGL2 play | 2.39 / 2.62 | 1.33 / 1.46 | 2.23 → 1.73 |
| A 3D WebGL2 arena | 1.60 / 1.98 | 1.39 / 1.88 | 1.78 → 1.74 |
| A 2D play | 1.29 / 1.65 | 1.29 / 1.49 | 1.53 → 1.49 |
| A 2D arena | 1.46 / 1.69 | 1.01 / 1.18 | 1.46 → 1.34 |
| B 3D WebGPU play | 3.90 / 4.50 | 4.20 / 4.80 | 3.30 → 3.20 |
| B 3D WebGL2 play | 2.40 / 2.60 | 1.90 / 2.10 | 2.37 → 2.33 |
| B 2D play | 0.80 / 1.00 | 1.20 / 1.30 | 1.36 → 1.66 |
| D 3D WebGPU play | 4.21 / 4.47 | 4.09 / 4.38 | 2.96 → 3.26 |
| D 3D WebGL2 play | 2.81 / 3.03 | 2.94 / 3.13 | 2.99 → 2.87 |
| D 2D play | 2.42 / 2.55 | 2.41 / 2.60 | 2.76 → 2.64 |

No dropped tick, torn read or frame gap p99 over 16.8 ms. The longest single frame after the change was 16.1 ms,
once (D 2D). All p95 and p99 values are inside the 6 ms budget. **No frame-time gain or loss is claimed from this
table**, because of the next point.

#### Two upload speeds

The instance upload has a fast and a slow mode (p95 about 0.4 and about 1.0 ms), and a whole 20 s run stays in one.
It moves the total and busy time with it, in 2D and 3D, before and after. A second full run of the same renderer
code had A 3D WebGL2 arena at 2.29 / 2.44 (upload p95 1.05) where this table has 1.39 / 1.88 (0.39).

Which mode a run gets depends on when the sim's first tick falls relative to the display's frames. Start-up order
sets that, so one build can look steadily better or worse: in `perf.spec`, B 2D stayed in the slow mode after this
change (p50 0.9–1.2 ms in all of 8 alternated or repeated runs; before 0.6–0.9) while A 2D leaned to the fast one.
Check: tier B 2D with the worker's start held back by 0, 3, 6, 9, 12 and 15 ms, twice each. **Both builds reached
both modes.** Total p50 ranged over 0.6–1.0 ms before and 0.7–1.1 ms after, mean 0.81 and 0.85 ms; at 12 ms in one
pass the new build was the fast one (0.7 against 1.0). A real display and network set that offset by chance.

### Mobile viewports (`mobile.spec.ts`: emulated size, DPR and touch on the same desktop GPU)

| Device (CSS size @ DPR) | Canvas before → after | 3D WebGL2 p95 / p99 ms | 2D p95 / p99 ms |
|---|---|---|---|
| Phone 844×390 @3 | 1.32 → 1.32 MP | 0.87 / 0.99 → 0.79 / 0.88 | 0.55 / 0.63 → 0.50 / 0.56 |
| Large phone 932×430 @3 | 1.60 → 1.60 MP | 1.29 / 1.67 → 0.82 / 0.90 | 0.56 / 0.69 → 0.51 / 0.60 |
| Tablet 1366×1024 @2 | **5.60 → 2.07 MP** (DPR 2 → 1.22) | 1.51 / 1.80 → 0.88 / 0.97 | 0.55 / 0.63 → 0.50 / 0.59 |

All at 60 FPS, frame gap p99 16.67 ms. The tablet draws 63 % fewer pixels. The frame times do not show what that
saves: they are main-thread times on an M4, and they move between runs without a canvas change (the large phone's
3D p95 fell as much as the tablet's, at the same 1.60 MP). **Not measured:** any phone or tablet CPU or GPU. Chrome's CPU throttle was not used: it pauses
the thread in slices, so most sub-millisecond measures miss it.

### Start-up (`startup.spec.ts`: cold cache, brotli; median of 5)

"Mobile link" is 80 ms latency and a shared 10 Mbit/s on every response, the worker's included.

| Renderer | First frame, local: before → after | First frame, mobile link: before → after | JS KB raw / brotli |
|---|---|---|---|
| 2D | 104 → 75 ms | **872 → 573 ms** | 547 / 151 → 549 / 151 |
| 3D WebGL2 | 102 → 71 ms | **856 → 607 ms** | 890 / 225 → 894 / 227 |
| 3D WebGPU | 106 → 97 ms | **857 → 578 ms** | 890 / 225 → 894 / 227 |

- The wasm is 129 KB (47 KB brotli at this server's quality), unchanged.
- **Gain:** the renderer's chunk, the sim worker and wasm, and the GPU set-up now start side by side.
- Running only `renderer.init` after the sim was also tried: first frame on the mobile link 677 (2D), 592 (WebGL2)
  and 624 ms (WebGPU), so it was not kept.
- The WebGPU test frame (below) costs time on WebGPU: local first frame 97 ms against 71 ms for WebGL2.
- **Renderer chunks were already lazy:** a 2D page requests no three.js file and a 3D page no PixiJS file
  (request lists in `test-results-perf/startup-*.json`). three is 614 + 192 KB raw, PixiJS 399 + 65 KB.

### 3D on WebKit (the blank 3D view on iPhone)

- Playwright WebKit 27.2 on macOS 15.5 has no `navigator.gpu`, so the iOS failure **was not reproduced** and its
  cause is not known.
- With the new default (WebKit → WebGL2) that WebKit, in an iPhone 14 landscape viewport, drew the full 3D scene
  with HUD and sticks, no console errors; `?backend=webgpu` also ended on WebGL2 there.
- The fallback is covered in Chrome by two smoke tests: WebGPU whose draws do nothing, and WebGPU whose pipelines
  are invalid. Both end on WebGL2 with a console warning.
- **Not checked on an iPhone or in Safari.**

### Rerun

```sh
pnpm install && pnpm generate && pnpm --filter web build
cd apps/web
pnpm exec playwright test --project=perf heap          # allocations, 10 min
pnpm exec playwright test --project=perf perf.spec     # frames, 5 min
pnpm exec playwright test --project=perf mobile.spec startup.spec   # 3 min; DIST=<dir> times another build
pnpm test:e2e                                          # smoke, with the WebGPU fallback

# Names in profiles: build unminified first. ALLOC_TOP=30, ALLOC_STACK=3 (callers).
pnpm exec vite build --minify false

# Online path: a game node in dev-directory mode is enough (net-stack.ts signs the ticket and stands in for the API).
(cd ../rust-api && cargo build --release -p rb_bin_game && \
  GAME_SERVER_ID=perf-node GAME_TICKET_KEYS=250:6kpsY+KcUgq+9VB7Ey7F+ZVHdq6+vnuSQh7qaRRG0iw= GAME_DIRECTORY=dev \
  GAME_BIND=127.0.0.1:47200 GAME_ADMIN_BIND=127.0.0.1:47201 GAME_PUBLIC_URL=ws://localhost:47200/play \
  GAME_ALLOWED_ORIGINS=http://localhost:4173 ./target/release/rb_bin_game)
ONLINE_GAME=ws://localhost:47200/play pnpm exec playwright test --project=online netheap
```

Stop the node before timing anything else: on macOS its shard spins between ticks (about half a core). The ticket
key is a fixed test key (`e2e/net-stack.ts`); never list it on a deployed node.

## Worn gear GPU

The pencil renderer (`/play/`) with many players in view, before item variety and after it
(`node apps/web/tools/gear-bench.mjs`, 2026-11-29).

**Result.** The first version of worn gear (merged in #47) cost **4.5 to 5.4 times the frame** with a geared crowd and
was replaced. Now a fully geared crowd costs **3–4 % more** than before item variety, and a crowd without gear
**4–9 % more** (that includes what main added since, such as the Glossator), both inside the 10 % limit set for it.

**Machine.** Apple M4 (10-core GPU), 16 GB, macOS 15.5, Google Chrome 157.0.8103.81 headless, ANGLE Metal, Node
24.22.1. A shared machine: load average 1.8–2.8 during the runs below.

**Method.** One page draws a fixed scene with the pencil renderer: Hearthmere's plaza at noon, N players in a grid,
half of them walking, a still camera, 1600 × 900, the renderer's resolution adaptation held off. With N = 40 the camera
shows 39 of them, with N = 80 it shows 65. Geared means seven pieces each. Variants are interleaved, five runs each
(three at pixel ratio 2), each run in a fresh browser.

- **Frame ms** is wall time per frame over batches of 12 frames drawn back to back (240 frames), the median batch,
  then the median run. Frames synced one by one let the GPU clock follow the load, and a heavier frame could then read
  as a faster one.
- **GPU timer** is `EXT_disjoint_timer_query_webgl2` over the same batches. Its absolute value is about 2.6 times the
  wall time (passes overlap), so only its change is quoted.
- **Compile** is compile and link of one program, with a random line added to each fragment shader so that no cache
  answers.

"Before" is the pencil renderer of `14c3365` (the last commit without gear), "raymarched" that of `20013b9` (main,
which still has the gear of #47), "now" that of `7d89e3d`. "vs before" compares the medians; "run by run" is the
median of each run's ratio to the "before" of the same run.

| Players | Variant                  | Frame ms (run range)    | vs before | run by run | GPU timer, vs before |
| ------- | ------------------------ | ----------------------- | --------- | ---------- | -------------------- |
| 40      | before                   | 18.52 (17.99–19.23)     |           |            |                      |
| 40      | raymarched, nobody geared | 25.27 (24.97–27.04)     | +36 %     | +39 %      | +37 %                |
| 40      | raymarched, all geared   | 91.95 (89.97–93.73)     | +397 %    | +387 %     | +401 %               |
| 40      | **now, nobody geared**   | **19.90** (18.65–20.04) | **+7 %**  | +4 %       | +7 %                 |
| 40      | **now, all geared**      | **19.00** (18.42–19.72) | **+3 %**  | +2 %       | −1 %                 |
| 80      | before                   | 25.70 (21.25–26.19)     |           |            |                      |
| 80      | raymarched, nobody geared | 37.19 (36.44–38.45)     | +45 %     | +46 %      | +45 %                |
| 80      | raymarched, all geared   | 139.40 (136.36–143.24)  | +442 %    | +437 %     | +446 %               |
| 80      | **now, nobody geared**   | **26.75** (21.83–28.01) | **+4 %**  | +8 %       | +4 %                 |
| 80      | **now, all geared**      | **26.86** (21.31–27.47) | **+4 %**  | +4 %       | +3 %                 |
| 40, 2×  | before (3200 × 1800)     | 48.34 (47.10–51.29)     |           |            |                      |
| 40, 2×  | **now, nobody geared**   | **52.92** (50.40–54.08) | **+9 %**  | +7 %       | +10 %                |
| 40, 2×  | **now, all geared**      | **50.14** (48.07–51.36) | **+4 %**  | +2 %       | +2 %                 |

**Nearest the limit:** the crowd without gear, at pixel ratio 2 (+9 %, GPU timer +10 %) and at 80 players run by run
(+8 %). It costs more than the geared crowd because a geared figure skips its kit's weapons in the march. The
80-player run ranges are wide (the GPU clock moves between two states), so single runs there read well above and below
these medians. As a cross-check,
Chrome performance traces of an earlier build of the same pass (`--trace`, the GPU process's `GPUTask` time) agreed
with the wall times within 1.4 ms a frame.

| Compile ms (40 players)        | before | raymarched | now   |
| ------------------------------ | ------ | ---------- | ----- |
| Humanoid program               | 89.1   | 164.8      | 102.9 |
| Items: `gear_item` / gear pass | –      | 104.6      | 36.4  |

The humanoid's rise over "before" comes with main's Glossator and new looks (#55): before that merge it compiled in
87.7 ms. The gear pass is a new program, 36 ms once, compiled during warm-up. A look's mesh is built the first time it
is seen: 435 looks, at most 864 vertices, about 0.07 ms each in Node.

**Missed, and older than this:** at the bench's fixed resolution scale the pencil renderer takes **19 ms for 40
players and 26 ms for 80** on this M4 without any gear, over a 60 Hz frame (16.7 ms). The game lowers its resolution
to compensate; the bench holds that off to compare like with like. Not addressed here.

**What was changed.** #47 raymarched gear inside the humanoid shader: each march step tested seven pieces and read
their parts from a texture, which also raised the cost of figures wearing nothing (a bigger shader, a larger bound,
more steps). Now:

1. The same part lists are tessellated and drawn as instanced meshes; the humanoid is the reference's again but for
   putting its kit away. (Geared: 82.6 → 25.7 ms in single trial runs.)
2. Depth is set per vertex instead of written by the fragment shader, and back faces are culled. (→ 23.0 ms.)
3. A depth-only pass first, so the pencil shading runs once a pixel. (→ about the baseline.)
4. A geared figure no longer marches the kit weapons it has put away, and gear takes one shadow stroke layer where a
   figure averages two.

**Not measured:** mobile and integrated Intel or AMD GPUs, Windows (ANGLE on D3D11, where compile times differ most),
Firefox and Safari, a large pile of dropped items, and CPU time of the instance upload.

## Pencil renderer frame (2026-11-29)

The game's renderer (`/play/` zones), measured on a real local stack with the debug kit: a quiet field, a crowded market
(about 40 avatars and tamer pets), the same crowd in worn gear, and a boss fight with heavy skill fx (Glossator, then
Tamer with its companion). Before and after the render work in [decisions.md](decisions.md) ("the output pixel ratio
is the main quality knob").

**Result.** In Auto, the crowded market went from **61.6 to 23.0 ms** a frame, the geared market from 54.2 to 21.7,
the Glossator boss fight from 30.8 to **17.0** (60 fps but for some frames) and the Tamer boss fight from 52.3 to
**17.6**. The quiet field stays at 60 fps and is drawn sharper (scale 0.80, pixel ratio 1.5, was 0.45 and 2). At a
pinned full resolution the per-pass GPU time moved little (−5 % in the market): the gain is that Auto now lowers what
costs, the output pixel ratio, and no longer sinks to its floor on a wrong timer. **Missed:** the 40-figure market does
not hold 60 fps on this M2 even on Low (about 23 ms).

**Machine.** Apple M2 (10-core GPU), 16 GB, macOS 15.7.5, Google Chrome 158.0.8127.38 headless (`--use-angle=metal`),
ANGLE Metal, Node 24.22.0. Viewport 1440 × 900 CSS pixels at device pixel ratio 2.

**Method.** `pnpm e2e render-perf` ([debug-kit.md](debug-kit.md)): a throwaway stack (Postgres, Redis, `rb_bin_api`,
`rb_bin_game` with `debug-tools`), headless Chrome through the real UI, a level 30 character placed by the kit. Each
scene is measured three ways, 6 s each after a warm-up:

- **Pinned:** scale 1, pixel ratio 2, High shaders (`__debug.gfx.pinScale(1)`). GPU ms per pass by **fence**
  timing (`pass-timer.js`: a `readPixels` after each pass), so the passes do not overlap and their sum is above the
  frame time; it compares passes, not frames.
- **Auto:** adapt() free, no pass timer. Frame ms is the `requestAnimationFrame` interval (quantized to 16.7 ms
  steps), CPU ms is the time in `PencilView.render`. The scale and pixel ratio are the ones Auto settled on.
- **Auto passes:** the passes at the settled scale, fence timed.

"Before" is merged main (`d2c0e9a`) with only the pass timer and the flow added, run 2026-11-29 00:24 UTC; "after" is
this branch, 00:59 UTC. Reports, `perf.json` and screenshots: `docs/playtest/runs/render-perf/{before,after}/`.
Rerun: `pnpm e2e render-perf --out <dir>`; `PERF_GRAPHICS=medium|low` fixes the setting, `PERF_MS` sets the window.

### Pinned at scale 1, pixel ratio 2 (GPU ms per pass, fence)

| Scene         |        | GPU total | world | entities | gear | fx  | final | frame ms | figures drawn | particles drawn |
| ------------- | ------ | --------- | ----- | -------- | ---- | --- | ----- | -------- | ------------- | --------------- |
| field         | before | 26.4      | 14.8  | 3.3      | 0.4  | 0.2 | 7.2   | 28.1     | 26            | 27              |
|               | after  | 26.9      | 15.0  | 3.1      | 0.5  | 0.3 | 7.3   | 29.3     | 1             | 5               |
| market        | before | 74.8      | 15.3  | 49.7     | 0.4  | 0.2 | 8.5   | 77.0     | 91            | 14              |
|               | after  | 71.3      | 15.6  | 45.5     | 0.5  | 0.4 | 8.6   | 74.0     | 36            | 4               |
| market, gear  | before | 68.9      | 14.7  | 41.2     | 1.0  | 0.3 | 11.0  | 71.2     | 91            | 14              |
|               | after  | 70.1      | 14.9  | 42.3     | 1.0  | 0.3 | 11.0  | 72.3     | 35            | 4               |
| boss          | before | 40.9      | 10.7  | 18.2     | 0.3  | 0.3 | 10.9  | 46.3     | 45            | 41              |
|               | after  | 40.0      | 10.8  | 17.1     | 0.3  | 0.3 | 10.9  | 44.5     | 16            | 20              |
| boss, Tamer   | before | 60.3      | 10.9  | 36.9     | 0.4  | 0.4 | 11.1  | 65.7     | 56            | 32              |
|               | after  | 58.9      | 10.8  | 36.1     | 0.3  | 0.3 | 10.9  | 64.3     | 28            | 24              |

Ink is 0.5–0.8 ms in every row. Culling halves the figures and particles uploaded, but the ones it drops were off
screen and already cheap (the fragment shader discards outside the sphere), so the entity pass gains 1–4 ms. The
octagon billboard is about 1 ms of that. The boss rows move between runs by a few ms with where the boss stands (it
can fill the screen): an earlier after run read 23 ms of entities in the Glossator fight.

### Auto

| Scene         |        | frame ms (p95) | scale | pixel ratio | GPU at that scale (fence) | entities | final | CPU render ms |
| ------------- | ------ | -------------- | ----- | ----------- | ------------------------- | -------- | ----- | ------------- |
| field         | before | 16.7 (16.7)    | 0.45  | 2           | 15.4                      | 3.3      | 7.3   | 0.09          |
|               | after  | 16.7 (16.7)    | 0.80  | 1.5         | 18.1                      | 2.4      | 4.3   | 0.15          |
| market        | before | 61.6 (66.7)    | 0.45  | 2           | 65.1                      | 49.6     | 10.6  | 0.13          |
|               | after  | 23.0 (33.3)    | 0.45  | 1           | 24.8                      | 16.4     | 3.0   | 0.14          |
| market, gear  | before | 54.2 (66.7)    | 0.45  | 2           | 47.3                      | 33.7     | 8.2   | 0.14          |
|               | after  | 21.7 (33.3)    | 0.45  | 1           | 21.6                      | 14.2     | 2.3   | 0.11          |
| boss          | before | 30.8 (33.3)    | 0.45  | 2           | 32.0                      | 17.8     | 10.8  | 0.15          |
|               | after  | 17.0 (16.7)    | 0.68  | 1.25        | 17.8                      | 7.4      | 4.4   | 0.12          |
| boss, Tamer   | before | 52.3 (66.7)    | 0.45  | 2           | 54.1                      | 39.4     | 11.0  | 0.16          |
|               | after  | 17.6 (16.7)    | 0.47  | 1           | 17.3                      | 11.1     | 2.8   | 0.65          |

Before, Auto sat at its floor (0.45) in every scene, the empty field included: ANGLE Metal's `TIME_ELAPSED` query
read about a frame's interval whatever the load (it spans whole command buffers), and that is what adapt() went by.
At the floor the frame was still 30–60 ms, because the entity and final passes ran at the full pixel ratio. CPU time
in `render` is 0.1–0.15 ms (median 0.12 everywhere); the Tamer's mean of 0.65 is resizes while Auto probes a step.

### Graphics presets (after; 4 s a scene, the same flow with the setting fixed; `presets/{medium,low}.json`)

| Scene        | Medium (0.75, ratio 1.5): frame ms (p95) | entities | Low (0.55, ratio 1): frame ms (p95) | world | entities |
| ------------ | ---------------------------------------- | -------- | ----------------------------------- | ----- | -------- |
| field        | 16.7 (16.7)                              | 2.3      | 16.7 (16.7)                         | 11.0  | 2.6      |
| market       | 45.3 (50.0)                              | 29.6     | 23.4 (33.3)                         | 5.2   | 17.2     |
| market, gear | 40.4 (50.0)                              | 22.8     | 21.4 (33.3)                         | 5.1   | 13.7     |
| boss         | 27.4 (33.3)                              | 12.2     | 16.7 (16.7)                         | 5.0   | 10.1     |
| boss, Tamer  | 46.7 (50.0)                              | 24.8     | 19.3 (33.3)                         | 3.8   | 11.5     |

High is the pinned table above. Medium is fixed, so it does not drop to ratio 1 the way Auto does; Auto is the better
choice on this machine and stays the default.

### Where the time goes, and what did not help

- **World pass (field, scale 1, 12.6 ms in that probe view):** the shadow march of near terrain is about 4.7 ms;
  cutting its steps from 28 to 12 saved only about 1 ms (most rays leave early), and the caster loops 0.8–1.4 ms. With
  shadows, clouds and casters off it is 7.0 ms, the march alone 3.4 ms. So fewer march steps at distance and the sky
  exit are exact but small: the measured field moved within noise. Medium and Low lower the steps anyway.
- **Output pixel ratio (same view):** entities 5.9 / 4.0 / 2.4 ms and final 7.4 / 4.3 / 2.2 ms at ratio 2 / 1.5 / 1.
  These two passes cost per device pixel and are most of a crowded frame, which is why the ratio became the knob.
- **Minimap:** 0.08–0.6 ms of the final pass (the flow's on/off difference; noisy at this size). Caching it at a lower
  rate would save at most that, so it stays per frame. (Round 2 below caches it after all, once the entity pass got
  cheap.)
- **Chunk uploads:** `WorldTextures.update` already uploads only missing slots (two a frame at most); nothing redundant.

### Allocations

A sampling heap profile (CDP `HeapProfiler.startSampling`, 256-byte interval, minor and major GC objects kept) of
`?world` for 15 s at 60 fps, same machine, bytes a frame in the renderer's files (`vendor/gfx`, `pencil-view`,
`pencil-fx`, `pencil-env`):

| Renderer allocations           | B/frame |
| ------------------------------ | ------- |
| main (`d2c0e9a`)               | ≈ 7 500 |
| this branch                    | ≈ 3 100 |

Gone: the per-frame arrays of the passes and the camera (in the first commit), Map iterators in the entity pass and
`build`, the paper hold's three closures, the chunk sort's comparator, `for…of` over arrays and `Math.hypot` (V8's
builtin allocates its argument list). **Not zero, missed:** about 1.5 KB is V8 boxing doubles passed to the uniform
setters (`Program.set` with a scalar, through `SETTERS[type]`), about 0.6 KB the minimap's site list, rebuilt each
8 m the player moves, and the rest small boxed numbers in `camera.update`, `adapt` and the fx pass. Outside the renderer,
`?world`'s demo game and its name plates (`features/world/plates.ts`, a transform string per plate per frame) allocate
more than all of that, as on main.

**Not measured:** other GPUs (Intel, AMD, mobile), Windows and ANGLE D3D11 (where the timer query may be right and
adapt() takes its GPU path), Firefox and Safari, a 4K screen, and the frame times after the last allocation commit
(it changes CPU work only).

## Pencil renderer round 2: sprite cache, minimap cache, packed uniforms (2026-11-29)

Figures from a sprite cache with a level of detail and a march budget, a cached minimap, and the per-frame uniforms
packed into preallocated arrays ([decisions.md](decisions.md), "Pencil renderer round 2"). Same machine and flow as
[the section above](#pencil-renderer-frame-2026-11-29).

**Result.** On Medium the 40-figure market went from **47.4 to 19.3 ms** a frame (entities 27.6 → 3.5 ms) and the
geared market from 41.4 to 18.5 ms. In **Auto** (the default) both markets now hold **16.7 ms (p95 16.7)** at scale
0.68, where round 1 sat at its floor (0.45) at 22–23 ms. On Medium the rest of the frame is the world and final
passes, which cost about the same in an empty field (10.6 + 4.7 ms; the field holds 16.7 ms). In a longer window of
the market (15 s after the atlas had grown, the same stack and kit, nothing else on the GPU) Medium held **16.7 ms
(p95 16.7)**. **Missed:** in the e2e runs the Medium market's mean is 19 ms with a p95 of 33.3 ms (some frames miss
60 fps). The boss fights do not reach 60 fps on Medium (Glossator 26.1 → 24.1 ms, Tamer 36.0 → 25.8 ms): the boss is
near and large, so it is drawn live, and the entity pass there is mostly the boss itself.

**Method.** `PERF_GRAPHICS=medium pnpm e2e render-perf` (scale 0.75, pixel ratio 1.5, the Medium shaders fixed).
"Before" is merged main (`366a0b7`); "after" is this branch. Frame ms is the `requestAnimationFrame` interval, the
pass columns are fence-timed at the same setting ("auto passes" in the report). Reports, `perf.json` and screenshots:
`docs/playtest/runs/render-perf/{round2-before-medium,round2-medium,round2-auto}/` (Auto: `pnpm e2e render-perf`). Other agents' e2e runs (headless
Chrome on the same GPU) shared the machine during parts of these runs; the rows below are from a run in which the
ink pass (which this change does not touch) read its normal 0.4–0.6 ms. A contended run read ink at 3–7 ms and every
pass 1.5–6× slower; those were discarded.

### Medium (scale 0.75, pixel ratio 1.5)

| Scene        |        | frame ms (p95) | world | entities | final | CPU render ms |
| ------------ | ------ | -------------- | ----- | -------- | ----- | ------------- |
| field        | before | 16.7 (16.7)    | 9.7   | 2.5      | 4.5   | 0.14          |
|              | after  | 16.7 (16.7)    | 10.6  | 1.0      | 4.7   | 0.10          |
| market       | before | 47.4 (50.0)    | 9.6   | 27.6     | 6.4   | 0.16          |
|              | after  | 19.3 (33.3)    | 10.6  | 3.5      | 6.0   | 0.14          |
| market, gear | before | 41.4 (50.0)    | 9.6   | 28.0     | 5.3   | 0.17          |
|              | after  | 18.5 (33.3)    | 10.5  | 3.3      | 4.9   | 0.12          |
| boss         | before | 26.1 (33.3)    | 6.8   | 12.9     | 6.2   | 0.17          |
|              | after ¹ | 24.1 (33.3)    | 7.2   | 13.1     | 4.1   | 0.33          |
| boss, Tamer  | before | 36.0 (50.0)    | 6.8   | 21.6     | 6.3   | 0.18          |
|              | after ¹ | 25.8 (33.3)    | 7.9   | 14.4     | 4.2   | 0.27          |

¹ From an earlier Medium run of the same build (ink 0.4–0.5 ms); in the kept run (`round2-medium`) another agent's
browser shared the GPU during the two boss scenes (ink 2.3 ms, boss 31.2 and Tamer 40.1 ms). The world pass reads
about 1 ms more in every after row, the field included, and it is not changed here (machine load between the runs). The final pass no longer draws the minimap (it reads its cached texture).

### Auto (the default)

| Scene        |                    | frame ms (p95) | scale | GPU at that scale (fence) | entities | final |
| ------------ | ------------------ | -------------- | ----- | ------------------------- | -------- | ----- |
| field        | round 1 (`366a0b7`) | 16.7 (16.7)    | 0.80  | 18.1                      | 2.4      | 4.3   |
|              | round 2            | 16.9 (16.7)    | 0.78  | 19.5                      | 1.1      | 5.3   |
| market       | round 1            | 23.0 (33.3)    | 0.45  | 24.8                      | 16.4     | 3.0   |
|              | round 2            | **16.7 (16.7)** | 0.68  | 17.9                      | 2.8      | 4.4   |
| market, gear | round 1            | 21.7 (33.3)    | 0.45  | 21.6                      | 14.2     | 2.3   |
|              | round 2            | **16.7 (16.7)** | 0.68  | 17.8                      | 2.6      | 3.9   |
| boss         | round 1            | 17.0 (16.7)    | 0.68  | 17.8                      | 7.4      | 4.4   |
|              | round 2            | 18.7 (33.3)    | 0.68  | 19.3                      | 8.9      | 3.1   |
| boss, Tamer  | round 1            | 17.6 (16.7)    | 0.47  | 17.3                      | 11.1     | 2.8   |
|              | round 2            | 16.7 (16.7)    | 0.56  | 14.6                      | 8.2      | 1.4   |

Round 1 is the "after" of the section above. Auto now settles at a sharper scale in the markets (0.68, was the floor
0.45) and holds 60 fps there. The Glossator fight moves by a few ms between runs with where the boss stands (see the
note above); it is within that.

**The sprite cache in the market** (`__debug.gfx()`, Medium, 40 figures): about 2 figures marched a frame, 33–39
composited from their cells, 0–2 drawn live (near the camera); the marched share of the entity target stays under its
9 % budget. Before the atlas grew to 4096 high on a failed layout, it laid its cells out again about once a second
and each such frame marched every figure (p95 33 ms in a window that otherwise held 16.7).

**Pinned at High (scale 1, ratio 2)**, the same runs: market entities 48.9 → 14.6 ms, geared 38.2 → 12.2 ms. The
sprite cache works at every setting.

**Minimap:** the flow's on/off difference is now within its noise (−0.1 to 0.06 ms in the field and markets); it was
0.2–0.6 ms. Cached and live discs are the same picture (`round2-look/minimap-{cached,live}.jpg`).

**Look:** `round2-look/sprites-{off,on}.jpg` is the market with the cache off (`__debug.sprites(false)`, every figure
marched) and on, same place a few seconds apart (the figures walk). Lines, hatching, shade and the paper grain on a
figure are the same.

### Allocations

`round2-look/heap-world.mjs`: a sampling heap profile (CDP, 256 B interval, minor and major GC objects kept) of
`?world` for 15 s after 20 s of warm-up, 1440 × 900 at ratio 2, grouped by the deepest renderer frame (`vendor/gfx`,
`pencil-view`, `pencil-fx`, `pencil-env`, `sprite-cache`, `gear/`). Main was measured with main's renderer files in
the same dev server.

| Renderer allocations, `?world` | B/frame |
| ------------------------------ | ------- |
| main (`366a0b7`)               | 3 628   |
| this branch                    | 1 655   |

Gone: `renderer.js` `applyFrame` (1 032 B, the scalar uniforms boxed by `Program.set`), the minimap's site list and
blips (634, a string key per site lookup and two doubles per `add`), `gl.js` `set` (282) and the fx pass (123).
**Not zero, missed:** `collectLights` 207, `build` 205, `camera.update` 195, `WorldTextures.update` 178, `gl.js`
`bind` 174, the sprite cache's `staleness` 136, `pencil-fx` `ambient` 114 and `adapt` 101 B a frame are most likely V8
boxing doubles passed between functions that are not inlined (**not verified**: the profile has no object types).
In the 40-figure market the renderer is about 2.2 KB a frame on this branch. Outside the renderer the page allocates
more than all of that (`mmo-zone.ts` per frame, the name plates), as on main.

**Not measured:** other GPUs, Windows, Firefox and Safari; the 4096 atlas's 134 MB of GPU memory on a small GPU.

## Chapter 1 story objects (2026-11-29)

The story objects of [decisions.md](decisions.md) ("Story objects are drawn as figures"), on top of the sprite cache.

**Machine.** Apple M4 (Mac mini, 10-core GPU), 16 GB, macOS 15.5, Google Chrome 157.0 headless, ANGLE Metal.
Viewport 1440 × 900 CSS pixels at device pixel ratio 2. A shared machine: other work ran on it.

**Method.** Same browser session, same scene, render scale pinned at 1.0 (high): the story objects switched off and on
six times alternately, 3 s of `__debug.gfx()` each, mean ± standard deviation. The switch was a temporary, uncommitted
line in `mmo-zone.ts`. A before-and-after pair of whole runs is not used: on this machine the quiet field, where no
story object stands, moved by a third between two runs.

| Scene | Shapes drawn (off → on) | GPU ms, off → on | Entity pass ms, off → on |
| --- | --- | --- | --- |
| Hearthmere market with 40 walking figures | 36 → 47 | 19.2 ±1.3 → 21.0 ±1.7 | 6.0 → 7.6 |
| Plaza by the torn lines, Act I done | 3 → 7 | 15.5 ±0.8 → 16.3 ±1.1 | 2.3 → 3.0 |

**Cost.** About 1.8 ms of GPU in the crowded market and 0.8 ms in the plaza at full resolution; nothing outside
Hearthmere. Auto takes it out of the render scale. A flat mark first cost 2.5 ms in the plaza (before the sprite
cache): each was marched through its whole bounding sphere. `def.span` now marches it through its slab only. Flat
marks are not put in the sprite cache (a moved picture's depth would sink them into the ground); the standing shapes
are.

**`pnpm e2e render-perf`** on the final tree (report in `docs/playtest/runs/render-perf/story-props/`), Auto: field
16.7 ms (scale 1.0), market 18.4 (0.95), geared market 16.7 (1.0), Glossator boss 17.0 (0.9), Tamer boss 19.4 (0.85).

## Heat (2026-11-29)

**Since 2026-11-30 Graphics defaults to Low** on every device ([decisions.md](decisions.md), "Graphics default Low"):
in the table below, the "Graphics Low" rows are what a player gets without touching Settings (GPU 68–70 % in the
world instead of 94–99 % on this machine). Not measured again for the change.

"The game makes machines hot": what the client costs the machine, screen by screen, before and after the frame cap,
the quiet screens, the hidden-tab pause and the Auto step-down ([decisions.md](decisions.md), "Heat").

**Result.** Before, the GPU was 93–100 % busy on every screen, the sign-in card and the hidden tab included. After,
the sign-in card, the hero list, the Esc menu and the map draw at 30 (GPU 75–91 %, Chrome CPU down a quarter to a
third), a hidden tab draws nothing and its audio is suspended (Chrome CPU 19.9 → 1.8 %, energy impact 20.4 → 2.8),
and a fight costs 30 % Chrome CPU instead of 38. In the world at 60 fps the GPU is still nearly flat out: Auto keeps
the look (scale 0.8, ratio 1.5, as before) and fills the frame by design. The cool choices are Frame rate 30 (GPU
about 80 %) and Graphics Low (about 68–70 %). Without the browser's 60 Hz cap (a faster display), the Esc menu went
from 111.9 to 17.9 % Chrome CPU and the map from 116.2 to 22.8.

**Machine.** Apple M2 (MacBook Pro 13-inch, Mac14,7, 8-core CPU, 10-core GPU), 16 GB, macOS 15.7.5, on AC power. Google Chrome for
Testing 158.0 headless, ANGLE Metal, through `pnpm e2e`. 1440 × 900 CSS pixels at device pixel ratio 2 (the
MacBook's screen). `powermetrics` needs root, which the run did not have.

**Method.** `pnpm e2e power` (`scripts/e2e/flows/power.mjs`, `scripts/e2e/lib/power.mjs`): a level 30 Tamer with
its companion, each scene for 12 s after 3 s to settle (town: 12 s more for Auto first). Frames drawn and rAF
callbacks a second come from a page probe (frames: rAF ticks with a draw to the screen; it also counts draw calls and live WebGL objects). GPU busy is
`ioreg`'s `Device Utilization %` for the AGX GPU. It is relative to the GPU's current clock (a busy GPU at a low clock
reads high), so it is a rough proxy, not power. Chrome CPU % and energy impact come from `top -stats pid,cpu,power`
(the Activity Monitor columns), summed over this run's Chrome processes. Before is `origin/main` `a8fb323` with the
same flow; after is this branch. Headless Chrome never hides a page: the kit's `hide(true)` fires `visibilitychange`
and makes `document.hidden` read true, but rAF keeps coming (a real browser stops it too, so a real hidden tab costs
less than this). Runs in `docs/playtest/runs/power/` (`before-60`, `after-60`, `after-fps30`, `after-low`,
`before-uncapped`, `after-uncapped`, `auto-gpu-budget-60`), each with `power.json` and shots.

### At 60 Hz (Chrome's own frame cap)

| Scene | Run | frames/s | rAF/s | draws/frame | GPU busy % | Chrome CPU % | energy impact | scale / pixel ratio | audio |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| signin | before | 59.4 | 59.4 | 4 | 98.7 | 15.6 | 18.2 | 0.9 / 1.75 | - |
|  | after | 30.1 | 60.1 | 4 | 75.7 | 11 | 12.1 | 0.8 / 1.5 | - |
|  | after, Frame rate 30 | 30.1 | 60.1 | 4 | 72.3 | 10.4 | 11.4 | 0.8 / 1.5 | - |
|  | after, Graphics Low | 30 | 60 | 4 | 75.1 | 11.1 | 12.2 | 0.8 / 1.5 | - |
| heroes | before | 35.6 | 35.6 | 12 | 100 | 24 | 28.8 | 0.8 / 1.5 | running |
|  | after | 30 | 60 | 12 | 90.9 | 20.9 | 21.9 | 0.8 / 1.5 | running |
|  | after, Frame rate 30 | 30.1 | 60.1 | 12 | 90.7 | 24.8 | 25.9 | 0.8 / 1.5 | running |
|  | after, Graphics Low | 30 | 60 | 12 | 91.1 | 24.8 | 25.8 | 0.8 / 1.5 | running |
| town-idle | before | 59.4 | 59.4 | 26.4 | 97.8 | 23.4 | 24.3 | 0.8 / 1.5 | running |
|  | after | 59.6 | 59.6 | 26.5 | 94.5 | 17.4 | 18.5 | 0.8 / 1.5 | running |
|  | after, Frame rate 30 | 30 | 60 | 26.6 | 79 | 16.7 | 17 | 0.8 / 1.75 | running |
|  | after, Graphics Low | 60.1 | 60.1 | 25.3 | 67.8 | 22.2 | 23.1 | 0.6 / 1 | running |
| town-walk | before | 57.1 | 57.1 | 26.8 | 99.9 | 21.5 | 22 | 0.8 / 1.5 | running |
|  | after | 58.3 | 58.3 | 26.7 | 98.9 | 19.9 | 20.9 | 0.8 / 1.5 | running |
|  | after, Frame rate 30 | 30 | 60 | 27.3 | 80.5 | 17.6 | 18 | 0.8 / 1.75 | running |
|  | after, Graphics Low | 59.9 | 59.9 | 25.9 | 68.3 | 22.5 | 23.1 | 0.6 / 1 | running |
| map-open | before | 52.8 | 105.6 | 25.6 | 100 | 24.4 | 25 | 0.8 / 1.5 | running |
|  | after | 30 | 120 | 25.6 | 75 | 19.2 | 20.3 | 0.8 / 1.5 | running |
|  | after, Frame rate 30 | 30 | 120 | 25.6 | 81.7 | 20.9 | 21.7 | 0.8 / 1.75 | running |
|  | after, Graphics Low | 30.1 | 120.1 | 25.6 | 69.2 | 23 | 23.8 | 0.6 / 1 | running |
| menu-open | before | 56.2 | 56.2 | 25.6 | 100 | 19.7 | 20.4 | 0.8 / 1.5 | running |
|  | after | 30 | 59.9 | 25.6 | 75.1 | 13.8 | 14.7 | 0.8 / 1.5 | running |
|  | after, Frame rate 30 | 30 | 60 | 25.6 | 81.3 | 15.7 | 16.2 | 0.8 / 1.75 | running |
|  | after, Graphics Low | 30 | 60 | 25.6 | 67.6 | 18.7 | 19.2 | 0.6 / 1 | running |
| bag-open | before | 54.3 | 54.3 | 25.6 | 100 | 19 | 19.8 | 0.8 / 1.5 | running |
|  | after | 57.9 | 57.9 | 25.6 | 100 | 17.3 | 18.5 | 0.8 / 1.5 | running |
|  | after, Frame rate 30 | 30 | 60 | 25.6 | 81.5 | 15.1 | 15.5 | 0.8 / 1.75 | running |
|  | after, Graphics Low | 60.1 | 60.1 | 25.6 | 70.3 | 21.1 | 21.7 | 0.6 / 1 | running |
| fight | before | 59.4 | 59.4 | 25.9 | 94.6 | 38.2 | 38.8 | 0.8 / 1.5 | running |
|  | after | 59.5 | 59.5 | 25.9 | 99.3 | 30 | 30.5 | 0.8 / 1.75 | running |
|  | after, Frame rate 30 | 30 | 60 | 25.8 | 80.2 | 32 | 32.6 | 0.8 / 1.75 | running |
|  | after, Graphics Low | 60 | 60 | 25.9 | 70 | 30 | 30.9 | 0.6 / 1 | running |
| hidden | before | 59.7 | 59.7 | 26.1 | 92.9 | 19.9 | 20.4 | 0.8 / 1.5 | running |
|  | after | 0 | 60 | 0 | 0.7 | 1.8 | 2.8 | 0.8 / 1.75 | suspended |
|  | after, Frame rate 30 | 0 | 60 | 0 | 0 | 3.5 | 4.2 | 0.8 / 1.75 | suspended |
|  | after, Graphics Low | 0 | 60 | 0 | 0 | 2.7 | 3.2 | 0.6 / 1 | suspended |

Draw calls a frame are the same in every tier (4 on the sign-in card, 12 on the hero list, about 26 in the world): the
pencil look is a few full-screen passes, so its cost is pixels (scale × pixel ratio), not calls. The map's rAF is 120
because the zone map runs its own loop (its marks now redraw at 30). Before, the hero list and the bag dropped frames
at the start scale: the GPU was flat out at 35–56 fps. After, Auto steps down when it drops frames at 60 with no step
up to undo. Graphics Low draws at ratio 1, which is softer; it is the player's choice, not a default.

### Without the browser's 60 Hz cap (a faster display)

`E2E_CHROME_ARGS='--disable-gpu-vsync --disable-frame-rate-limit'`: Chrome then gives rAF as fast as the page can
take it, as a 120 Hz or faster display would (each tick still waits for the last frame).

| Scene | Run | frames/s | rAF/s | draws/frame | GPU busy % | Chrome CPU % | energy impact | scale / pixel ratio | audio |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| signin | before | 43.8 | 43.8 | 4 | 99.9 | 66.1 | 68.8 | 0.9 / 1.75 | - |
|  | after | 30 | 76.2 | 4 | 72.2 | 10.8 | 11.8 | 0.8 / 1.5 | - |
| heroes | before | 29.6 | 29.6 | 11.1 | 100 | 66.6 | 69.2 | 0.8 / 1.5 | running |
|  | after | 30 | 76.5 | 12 | 92.7 | 25.5 | 27.2 | 0.8 / 1.5 | running |
| town-idle | before | 66.8 | 66.8 | 26.4 | 100 | 103.2 | 103.2 | 0.8 / 1.5 | running |
|  | after | 41.3 | 75.8 | 27.4 | 100 | 81.8 | 81.9 | 0.8 / 1.75 | running |
| town-walk | before | 61.2 | 61.2 | 26.5 | 100 | 88.3 | 88.4 | 0.8 / 1.5 | running |
|  | after | 47.7 | 82 | 26.7 | 99.5 | 72.9 | 73.4 | 0.8 / 1.5 | running |
| map-open | before | 54.3 | 108.7 | 25.6 | 100 | 116.2 | 116.2 | 0.7 / 1.5 | running |
|  | after | 30 | 177.1 | 25.6 | 78.8 | 22.8 | 23.5 | 0.8 / 1.5 | running |
| menu-open | before | 52.5 | 52.5 | 25.6 | 100 | 111.9 | 111.9 | 0.7 / 1.5 | running |
|  | after | 30 | 76.7 | 25.6 | 76.1 | 17.9 | 18.8 | 0.8 / 1.5 | running |
| bag-open | before | 45.4 | 45.4 | 25.5 | 100 | 93.3 | 93.4 | 0.7 / 1.25 | running |
|  | after | 53.7 | 100.6 | 25.6 | 100 | 94 | 94.1 | 0.8 / 1.5 | running |
| fight | before | 54.4 | 54.4 | 25.9 | 100 | 129.5 | 129.5 | 0.7 / 1.5 | running |
|  | after | 56.6 | 1185.9 | 25.9 | 99.3 | 218.6 | 218.7 | 0.7 / 1.5 | running |
| hidden | before | 54.3 | 54.3 | 29 | 100 | 110.8 | 110.8 | 0.7 / 1.5 | running |
|  | after | 0 | 6068.7 | 0 | 7.4 | 74.6 | 74.8 | 0.7 / 1.5 | suspended |

Behind the menu and the map, and on the title screens, the quiet 30 takes four fifths of the CPU away. In the world
the GPU is the limit, so the cap is not reached and the CPU stays high. Fight and hidden after are an artifact of the
flags: with vsync off, Chrome answers a rAF that drew nothing at once, so the skipped ticks spin (1186 and 6069 a
second). A real display paces rAF to its refresh, and a real hidden tab gets none.

**The look** is unchanged: Auto settles on the same scale and pixel ratio as before at 60 (0.8 and 1.5 in town), and
the shots in `before-60` and `after-60` match. Under a 30 cap it holds the 1.75 ratio it can afford.

**Not built: a GPU-time budget for Auto** (`auto-gpu-budget-60`). Holding the GPU to about 60 % of a frame sent Auto to
its floor (scale 0.45, ratio 1) on every screen, a visible change, and the GPU still read 69–75 % busy in the world at
60 fps, about 23 % Chrome CPU: the floor alone costs about 11 ms a frame at 1440 × 900 × 2. A cooler 60 needs a
cheaper frame: a world pass at half rate, reprojected in between, or a cached world layer while the camera is still.
That is a redesign, listed in [decisions.md](decisions.md).

**`pnpm e2e render-perf`** on this branch, on the M2 above (`docs/playtest/runs/render-perf/heat/`). Auto holds 60
fps (frame 16.7–17.2 ms) everywhere: field and market at scale 0.68, the Glossator boss 0.59, the Tamer boss 0.47. Pinned
at scale 1.0 the M2 needs 32.8 ms of GPU in the field, 41.8 in the market and 54.2 at the Tamer boss, about 2.5 times
the M4 of "Chapter 1 story objects" (13.0, 19.1, 26.2): the M2 is the slower GPU, not a regression (this branch does
not change what a frame draws, only when one is drawn).

### Soak: 30 minutes, checked for leaks

`pnpm e2e soak` (`scripts/e2e/flows/soak.mjs`): a level 30 Tamer with its companion, 1440 × 900 at ratio 2, plays
30 minutes in rounds of about a minute: the town, a walk, every panel opened and closed, a zone transfer to the spill
basin and a fight with eight monsters, a network drop and its reconnect, and every third round back to the hero list
and into the game again. After each round, with the garbage collected (CDP `HeapProfiler.collectGarbage`): the JS
heap, DOM nodes, JS event listeners and audio nodes (CDP `Performance.getMetrics`), the AudioContexts and live WebGL objects (the page probe), the worker's memory
(`performance.measureUserAgentSpecificMemory`) and the RSS of each Chrome process (`ps`). "Warm" is after round 2
(caches, sprite atlases, shaders); "an hour" is the least-squares slope over the rounds after it. The same machine as
above. Runs: `docs/playtest/runs/soak-before-fix/` (29 rounds) and `docs/playtest/runs/soak/` (30 rounds), each with
`soak.json` (every sample).

| Series | before the fix: start / warm / end | an hour | after the fix: start / warm / end | an hour |
| --- | --- | --- | --- | --- |
| JS heap (MB) | 8.2 / 10 / 11.8 (max 11.9) | 3.2 | 8.1 / 10 / 11.6 (max 11.7) | 3 |
| DOM nodes (CDP) | 342 / 572 / 4372 (max 4372) | 8342.1 | 309 / 322 / 344 (max 365) | 48.8 |
| JS event listeners | 111 / 107 / 111 (max 124) | -1.4 | 113 / 113 / 111 (max 126) | -1.8 |
| audio nodes | 79 / 59 / 72 (max 113) | 2.8 | 85 / 85 / 71 (max 538) | 40.4 |
| AudioContexts | 1 / 1 / 1 (max 1) | 0 | 1 / 1 / 1 (max 1) | 0 |
| live WebGL objects | 108 / 108 / 108 (max 108) | 0 | 108 / 108 / 108 (max 108) | 0 |
| worker memory (MB) | 3.1 / 3.1 / 3.1 (max 3.1) | 0 | 3.1 / 3.1 / 3.1 (max 3.1) | 0 |
| renderer process RSS (MB) | 330 / 407.7 / 402.5 (max 407.7) | 98.2 | 407.8 / 399.6 / 435.3 (max 435.3) | 63.3 |
| GPU process RSS (MB) | 105.1 / 127.3 / 121.8 (max 128.3) | 35 | 137.5 / 132.2 / 153.1 (max 153.1) | 37.6 |

**The leak found and fixed: zone entry left 32 divs behind.** The DOM grew by about 130 nodes a round, without end.
`pnpm e2e leak-dom` (`scripts/e2e/flows/leak-dom.mjs`) runs each soak action three times on its own and diffs the
document's elements by class: only the transfer grew, by 192 class-less `div`s for six zone entries
(`docs/playtest/runs/leak-dom/` is the run after the fix: transfer ×3, CDP nodes 308 → 310, elements 227 → 227). Each zone makes its own `Plates`
(`features/world/plates.ts`), whose constructor appends a pool of 32 floater divs (damage numbers) to `#floaters`;
the zone start cleared the old plates' root but not the floaters. It now clears both (`mmo-boot.tsx`). After the
fix the node count stays between 321 and 365 for the whole half hour.

**Flat:** event listeners, the one AudioContext (suspended and resumed, never made again), live WebGL objects (108:
re-entry and zone transfers dispose what they made), and the worker's memory. Audio nodes rise and fall with the
sounds playing (the 538 is one round with a burst of sounds, back to 83 the next).

**Not traced, small:** the JS heap rises about 3 MB an hour in both runs, slowing (11.3 → 11.6 MB over the last ten
rounds), and the renderer and GPU processes' RSS by 40–60 MB an hour. Neither the DOM, the WebGL objects nor the
worker grow with them. A longer soak with heap snapshots would tell a slow leak from caches still filling.

## Held frames: a cooler 60 (2026-11-29)

Issue 100: a cooler 60 fps without changing the look. While the camera stands still, the world, ink and final
passes redraw only the tiles that changed and a rolling band, over a cached world picture
([decisions.md](decisions.md), "A cooler 60").

**Result.** Standing still at default settings (Auto) the GPU draws its 60 fps at **1.3–1.6 W instead of 8.2 W in
town** and **0.8 W instead of 7.2 W in the field**, at about half the clock (520–770 MHz instead of 1,396), and Auto
holds scale **0.8** there from a fresh start (it sat at 0.68 in town and 0.73 in the field, at 58–60 fps; see the partial miss below). GPU busy reads 59–71 %
instead of 85–93 %: the M2 lowers its clock until it is about 70 % busy at any load, so the watts and the clock are
the gain, not the busy share. At a pinned full resolution (High, scale 1, ratio 2) a still town went from **34 to 60
fps** (GPU 30.8 → 18.9 ms fenced) and the field from 43 to 60 (24.3 → 13.6 ms). The bag open over the town: 8.7 →
1.2 W; the map and the Esc menu (drawn at 30): 4.0–4.5 → 0.6–0.7 W. Every Graphics setting holds 60 fps standing
still, High included (it drew 33 before). **Missed, by design:** walking, fights and crowds draw whole frames and cost
what they cost before (town walk 8.8–9.3 W, the market crowd and the bosses at 99–100 % busy and full clock); the
boss fights' Auto numbers move between runs of the same code (Glossator 56.7–60 fps) and are not a change.

**Machine.** Apple M2 (MacBook Pro 13-inch, Mac14,7, 8-core CPU, 10-core GPU), 16 GB, macOS 15.7.5, on AC power.
Google Chrome for Testing 158.0 headless, ANGLE Metal, through `pnpm e2e`. 1440 × 900 CSS pixels at device pixel
ratio 2. No other e2e run on the machine during these runs.

**Method.** `pnpm e2e render-perf` and `pnpm e2e power` (the "Heat" and "Pencil renderer frame" sections above), with
two additions:

- **GPU watts and clock.** `scripts/e2e/lib/gpu-power.c`, built on first use into the temp folder, reads IOReport
  (no root): the "GPU Energy" channel of "Energy Model" for watts, and the time in each GPU P-state ("GPU Stats",
  `GPUPH`) weighted by its clock from the `pmgr` node of `ioreg` (444–1,398 MHz on this M2) for the mean clock while
  on. `HostSampler` (`scripts/e2e/lib/power.mjs`) samples it with the busy share, Chrome CPU and energy impact. Busy is
  relative to the current clock, so it stays near 70 % at any load once the clock can drop: compare the watts.
- **render-perf scenes.** `town-idle` (the hero still in the hearthmere market), `town-walk` (walking to and fro
  there), and each Graphics setting standing still at noon (`__debug.pinHour(12)`, so the shots compare) with a PNG
  and `__debug.heldCheck(30)`. Each scene's pinned and Auto windows also carry the host numbers ("untimed": no pass
  timer, whose fences would hold the GPU at full clock). `PERF_ONLY` runs some scenes only.

"Before" is `origin/main` `89a8f6d` (the renderer and debug kit files checked out from it, the flow and the tool
from this branch); "after" is this branch. Full runs: `docs/playtest/runs/render-perf/{cool-before,cool-after}/` and
`docs/playtest/runs/power/{cool-before,cool-after}/`; the Graphics settings and boss fights again in
`render-perf/{cool-before-tiers,cool-after-tiers}/` with the shots (`tier-*.jpg`).

### Auto (the default)

Auto free, no pass timer, 6 s; GPU ms is the fenced pass sum at the scale Auto settled on. The boss fights twice (run 2:
`cool-*-tiers`): the same code reads 56.7 or 60 fps there, so their rows are noise, not a change (held frames are
0 % in a fight).

| Scene | Run | fps | scale | GPU ms at that scale | GPU busy % | GPU W | GPU MHz | Chrome CPU % | energy impact | held frames |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| town-idle | before | 58 | 0.68 | 18.6 | 92 | 8.21 | 1396 | 18 | 18 | - |
|  | after | 60 | 0.8 | 14 | 70.6 | 1.57 | 770 | 17 | 17.4 | 100 % |
| town-walk | before | 59 | 0.8 | 18.6 | 99.2 | 8.9 | 1398 | 19 | 19 | - |
|  | after | 57.3 | 0.8 | 19.4 | 99.2 | 8.78 | 1398 | 19.5 | 20.2 | 0 % |
| field | before | 60 | 0.73 | 16.7 | 85.4 | 7.24 | 1394 | 15.7 | 15.7 | - |
|  | after | 60 | 0.8 | 11.9 | 58.6 | 0.8 | 517 | 16.1 | 16.7 | 100 % |
| market | before | 60 | 0.68 | 17.1 | 87.4 | 7.65 | 1395 | 18.1 | 18.1 | - |
|  | after | 60 | 0.68 | 17.4 | 90.3 | 7.77 | 1396 | 17.9 | 17.9 | 0 % |
| market-geared | before | 60 | 0.68 | 17.1 | 87.5 | 7.73 | 1395 | 17.7 | 17.7 | - |
|  | after | 60 | 0.68 | 17.3 | 91.3 | 7.92 | 1396 | 17.6 | 17.6 | 0 % |
| Glossator boss | before | 60 | 0.68 | 18.1 | 94.4 | 9.52 | 1397 | 41.1 | 41.1 | - |
|  | after | 56.7 | 0.59 | 18.7 | 99.4 | 10.63 | 1398 | 37.1 | 37.1 | 0 % |
| | before, run 2 | 56.7 | 0.66 | 19.4 | 99.8 | 10.69 | 1398 | 40.2 | 40.2 | - |
| | after, run 2 | 60 | 0.68 | 17.6 | 98 | 9.74 | 1398 | 41.4 | 41.4 | 0 % |
| Tamer boss | before | 60 | 0.56 | 16.9 | 89.2 | 8.42 | 1396 | 42.1 | 42.1 | - |
|  | after | 60 | 0.56 | 17.7 | 93.8 | 9.32 | 1397 | 40.5 | 40.5 | 0 % |
| | before, run 2 | 60 | 0.56 | 17.6 | 93.4 | 9.18 | 1397 | 40.3 | 40.3 | - |
| | after, run 2 | 60 | 0.56 | 17.8 | 90 | 8.22 | 1396 | 42.6 | 42.6 | 0 % |

### Pinned at scale 1.0, High (like for like)

Scale 1, pixel ratio 2, no pass timer (the fences would hold the clock up); GPU ms is the fenced sum of the passes in
the same window ("Pass by pass"). Held frames: the share of frames held, and the share of the world's tiles a held
frame redrew.

| Scene | Run | fps | GPU ms (fence) | GPU busy % | GPU W | GPU MHz | Chrome CPU % | energy impact | held frames, tiles redrawn |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| town-idle | before | 34.1 | 30.8 | 100 | 9.19 | 1398 | 14.6 | 14.6 | - |
|  | after | 60 | 18.9 | 76.4 | 5.4 | 1379 | 18.2 | 18.5 | 100 %, 17 % |
| town-walk | before | 35.5 | 31.1 | 99.3 | 9.21 | 1398 | 16.1 | 16.1 | - |
|  | after | 34.8 | 31.8 | 99.2 | 9.08 | 1398 | 16 | 16.5 | 0 %, 0 % |
| field | before | 43 | 24.3 | 100 | 9.19 | 1398 | 15.8 | 15.8 | - |
|  | after | 60 | 13.6 | 65.8 | 1.58 | 769 | 17.3 | 17.7 | 100 %, 17 % |
| market | before | 27 | 39 | 100 | 9.57 | 1398 | 13.9 | 13.9 | - |
|  | after | 23.7 | 36.7 | 100 | 9.22 | 1398 | 13 | 13 | 0 %, 0 % |
| market-geared | before | 28.5 | 40 | 100 | 9.72 | 1398 | 14.1 | 14.1 | - |
|  | after | 25.6 | 37.2 | 100 | 9.47 | 1398 | 13.2 | 13.2 | 0 %, 0 % |
| Glossator boss | before | 30.2 | 35.5 | 100 | 10.89 | 1398 | 28.4 | 28.4 | - |
|  | after | 25 | 41.3 | 100 | 11.09 | 1398 | 27.3 | 27.3 | 0 %, 0 % |
| Tamer boss | before | 21.5 | 50.4 | 100 | 11.02 | 1398 | 28.9 | 28.9 | - |
|  | after | 19.6 | 52.2 | 100 | 11.17 | 1398 | 26.3 | 26.4 | 0 %, 0 % |

### Pass by pass at scale 1.0 (GPU ms, fence)

A held frame's world and ink passes draw about 17 % of the tiles (the band is 1/6; in a still scene the casters add
little), and its final pass is the paper's tiles plus the composite (a texel fetch and the figures). The
entity pass is the same code; its fenced time moves between runs (6.4 and 9.1 ms here, about 1.5 ms elsewhere).

| Scene | Run | world | ink | entities | gear | fx | final | total |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| town-idle | before | 14.7 | 0.69 | 6.44 | 0.45 | 0.28 | 8.26 | 30.81 |
|  | after | 4.76 | 0.38 | 9.08 | 0.49 | 0.3 | 3.92 | 18.94 |
| town-walk | before | 14.3 | 0.68 | 5.58 | 0.44 | 0.29 | 9.83 | 31.12 |
|  | after | 14.85 | 0.73 | 5.48 | 0.47 | 0.32 | 9.94 | 31.79 |
| field | before | 13.85 | 0.67 | 1.44 | 0.41 | 0.27 | 7.69 | 24.33 |
|  | after | 6.33 | 0.38 | 1.56 | 0.51 | 0.3 | 4.54 | 13.62 |
| market | before | 14.48 | 0.71 | 12.77 | 0.46 | 0.31 | 10.3 | 39.02 |
|  | after | 15.67 | 0.71 | 9.39 | 0.45 | 0.3 | 10.17 | 36.69 |
| market-geared | before | 14.38 | 0.71 | 13.03 | 1.17 | 0.32 | 10.35 | 39.96 |
|  | after | 15.82 | 0.7 | 9.08 | 1.09 | 0.32 | 10.21 | 37.21 |
| Glossator boss | before | 10.28 | 0.59 | 15.36 | 0.39 | 0.34 | 8.51 | 35.47 |
|  | after | 10.95 | 0.59 | 21.73 | 0.35 | 0.35 | 7.34 | 41.31 |
| Tamer boss | before | 10.25 | 0.59 | 34.06 | 0.39 | 0.38 | 4.72 | 50.38 |
|  | after | 11.14 | 0.61 | 33.21 | 0.41 | 0.4 | 6.47 | 52.25 |

### Graphics settings, standing still in the market (noon)

From `cool-*-tiers`. Each setting 3 s after it is set (Auto 12 s), then 6 s measured. The after run's Auto sat at 0.68
/ 1.25 because the boss fights ran before it in that run and a held frame does not step the scale (decisions.md); in
the full run, from a fresh start, it held 0.8 / 1.5 (69.6 %, 1.48 W). The last column is `__debug.heldCheck(30)`:
the same frame drawn held and then whole, read back and compared (0–255 a channel).

| Setting | Run | fps | scale / ratio | GPU busy % | GPU W | GPU MHz | Chrome CPU % | energy impact | held vs whole: mean, pixels over 8, max |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| auto | before | 60 | 0.78 / 1.5 | 97.2 | 8.45 | 1396 | 17.9 | 17.9 | - |
|  | after | 60 | 0.68 / 1.25 | 59.8 | 1.01 | 660 | 22.3 | 22.4 | 0.092, 0.276 %, 178 (30 frames) |
| high | before | 32.3 | 1 / 2 | 100 | 9.69 | 1398 | 14.5 | 14.5 | - |
|  | after | 60 | 1 / 2 | 82.6 | 5.3 | 1304 | 22.2 | 22.2 | 0.08, 0.208 %, 178 (30 frames) |
| medium | before | 58.5 | 0.75 / 1.5 | 100 | 9.37 | 1398 | 16.2 | 16.2 | - |
|  | after | 60 | 0.75 / 1.5 | 75.6 | 1.43 | 681 | 21.7 | 21.8 | 0.075, 0.226 %, 184 (30 frames) |
| low | before | 60 | 0.55 / 1 | 72.2 | 3.35 | 1111 | 17.7 | 17.7 | - |
|  | after | 60 | 0.55 / 1 | 53.8 | 0.57 | 465 | 19.1 | 19.1 | 0.061, 0.168 %, 178 (30 frames) |

**The shots.** `tier-{auto,high,medium,low}.jpg` in `cool-before-tiers` and `cool-after-tiers` show the same picture.
Compared pixel by pixel across the two runs they differ by a mean of 18–27 everywhere on the screen: the world's clock
(`uTime`) moves the cloud shadows and the paper's grain between two runs, the hour pinned or not. That is why
`heldCheck` compares within one frame. Its pixels over 8 (0.15–0.29 %) are props the world pass sways with time
(reeds, trees), caught at another phase by a band that has not reached them yet; its max (178–217) is one such edge
pixel.

### `pnpm e2e power` (Tamer, Auto, 12 s a scene)

| Scene | Run | frames/s | GPU busy % | GPU W | GPU MHz | Chrome CPU % | energy impact | scale / ratio | held frames |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| signin | before | 30.1 | 74.9 | 2.43 | 938 | 7.4 | 7.4 | 0.8 / 1.5 | - |
|  | after | 30 | 67.8 | 2.68 | 1095 | 7.3 | 7.3 | 0.8 / 1.5 | 0 % |
| heroes | before | 30 | 91 | 7.48 | 1395 | 19.6 | 19.6 | 0.8 / 1.5 | - |
|  | after | 30 | 69.2 | 3 | 1157 | 18.9 | 18.9 | 0.8 / 1.5 | 100 % |
| town-idle | before | 59.7 | 92.9 | 8.22 | 1396 | 23.1 | 23.2 | 0.78 / 1.5 | - |
|  | after | 60 | 69.7 | 1.27 | 676 | 21.1 | 21.1 | 0.8 / 1.5 | 100 % |
| town-walk | before | 59.1 | 98 | 9.33 | 1398 | 24.2 | 24.2 | 0.78 / 1.5 | - |
|  | after | 58.5 | 99.1 | 9.31 | 1398 | 19.6 | 19.6 | 0.73 / 1.5 | 0 % |
| map-open | before | 30 | 69.5 | 4.48 | 1367 | 25.8 | 25.8 | 0.78 / 1.5 | - |
|  | after | 30 | 49.8 | 0.67 | 627 | 20.1 | 20.1 | 0.73 / 1.5 | 100 % |
| menu-open | before | 30.1 | 68.3 | 4.05 | 1341 | 17.7 | 17.7 | 0.78 / 1.5 | - |
|  | after | 30.1 | 45.1 | 0.62 | 657 | 14.9 | 14.9 | 0.73 / 1.5 | 100 % |
| bag-open | before | 59.6 | 98.9 | 8.72 | 1398 | 22.4 | 22.4 | 0.78 / 1.5 | - |
|  | after | 60 | 69.1 | 1.24 | 675 | 17.7 | 17.7 | 0.73 / 1.5 | 100 % |
| fight | before | 60.1 | 89.4 | 8.56 | 1396 | 36 | 36 | 0.81 / 1.5 | - |
|  | after | 57 | 99.9 | 10.06 | 1398 | 33 | 33 | 0.76 / 1.5 | 0 % |
| hidden | before | 0 | 0 | 0 | 444 | 3 | 3.1 | 0.81 / 1.5 | - |
|  | after | 0 | 0 | 0 | 444 | 2.5 | 2.5 | 0.76 / 1.5 | 0 % |

### Where it helps and where it does not

- **Helps:** anything with a still camera: standing in town or the field, a panel or the bag open over the world, the
  map and the Esc menu (at 30), the hero list's preview. Every Graphics setting.
- **Does not:** walking (the camera follows the hero), fights (the camera follows the hero, and many casters, lights and effects move),
  crowds (over 60 % of tiles dirty). These draw whole frames through the old code and cost what they did.
- **Auto:** it holds its scale while frames are held (0.8 from a fresh start, against 0.68–0.73 before), but it does
  not climb back during them once something lowered it (a fight, or slow frames while a zone loads): only whole frames
  step it. **A partial miss:** in the rebased power run below, Auto stepped down to 0.68 / 1.25 while the town loaded
  and stood there; the next walk raised it (the fight in that run drew at 0.83 / 1.75).
- **Rebased on Dark nights (#109).** `docs/playtest/runs/power/cool-after-rebased` is `pnpm e2e power` on this branch
  rebased on `0baa3dc`, Dark nights Off (the new default): town idle 60 fps at 1.0 W, 616 MHz, 66.9 % busy (scale 0.68);
  the bag open 1.1 W; the map and the Esc menu 0.5–0.6 W; walking 7.5 W and the fight 9.4 W (whole frames). A Dark
  nights toggle changes the drawn night at once, a jump: that frame is drawn whole.
- **Memory:** about 20 MB more GPU memory for the paper target at 2880 × 1800, made on the first held frame.
- **Allocations:** none a frame (the held frame's arrays are made once; the debug kit's `read()` allocates).

## Windows (geekom), the live site (2026-11-30)

The first Windows measurement: the live game (`/play/`, the build with held frames, #111) on a Windows mini PC, in
a real headed browser on its GPU. Report and the shot of the white screen: `docs/playtest/runs/windows-geekom/`.

**Fixed since (issue 119): "Windows (geekom): the shader compile" below.** **Result. On a first visit the game does not
start: it is not lag, the GPU process hangs.** Chrome and Edge on ANGLE
D3D11 compile the world shader (`world:high`, a 67 KB fragment shader) in **65–87 s**, during which the page is
frozen; the next compile hangs the GPU process (about 45–50 s), Chrome's GPU watchdog kills it (`chrome://gpu`: "GPU
process crashed! Exit code: RESULT_CODE_HUNG"), the WebGL context is lost and the client keeps failing to compile
every entity shader (thousands of `Shader "…" failed to compile` errors with an empty log). The screen stays white
behind the realm card; a reload does the same, on Auto and on Low. Once the shaders are in Chrome's cache (reached here
only with the watchdog off, a diagnostic) the game loads in about 2 s and holds **60 fps** everywhere measured.

**Machine.** GEEKOM A8 MAX: AMD Ryzen 9 8945HS (8 cores, 16 threads), AMD Radeon 780M (integrated, driver
32.0.21030.2001), 32 GB DDR5-5600, Windows 11 Pro 26200. One display 1920 × 1080 at 60 Hz, scale 100 % (device pixel
ratio 1; the page is 1920 × 945). Google Chrome 158.0.8127.88 and Microsoft Edge 157.0.4341.46. The game draws with
**WebGL2** (ANGLE D3D11: `ANGLE (AMD, AMD Radeon 780M Graphics Direct3D11 vs_5_0 ps_5_0)`); WebGPU is available but not
used. Graphics Auto's internal scale is not readable in a production build; its output pixel ratio was 1.

**Method.** The installed browser, started by hand with a fresh profile and a remote-debugging port, driven over CDP
(Playwright `connectOverCDP`) through the real UI: a new username account and a level 1 Warden. An init script timed
`getShaderParameter`/`getProgramParameter` (the client reads `COMPILE_STATUS` and `LINK_STATUS` right after compiling,
so they block until the driver is done), main-thread stalls (a 50 ms `setInterval`), `requestAnimationFrame`
intervals per scene, long animation frames, and the zone's own RTT (`rttUs`, from the sim worker's `net` messages).
CPU and GPU load: Windows performance counters every 2 s (`Processor(_Total)`, the sum of `GPU Engine(*engtype_3D)`, and
the CPU time of this run's Chrome processes). The play scenes were measured in Chrome with `--disable-gpu-watchdog`
(only so that the shaders compile once; it does not change a drawn frame), then 3 minutes again in plain Chrome on the
warm cache. Larkmeadow needs level 10, so "field" is Hearthmere's hunting ground (Bờ Giậu Bãi Chung, levels 1–3).

### Loading

| Run | To the title (sign-in card) | Main thread frozen | Result |
| --- | --- | --- | --- |
| Chrome, fresh profile | 76.7 s | 76 s (world link 65.0 s, entity link 8.6 s) | GPU process hung after it: context lost, white screen |
| Chrome, same profile, reload | 127.4 s | 76 + 51 s | the same |
| Chrome, Graphics Low | 67.9 s | 66 + 43 s (`world:low` 66.2 s) | the same |
| Edge 157, fresh profile | 100.9 s | 100 + 52 s (world 86.9 s, entity 10.7 s) | the same (`RESULT_CODE_HUNG`) |
| Chrome `--use-angle=gl` (diagnostic), fresh profile | 9.0 s | world 4.7 s, every program in about 27 s | no hang, context alive |
| Chrome `--disable-gpu-watchdog` (diagnostic), first run | 100.9 s, all compiled at 143 s | one 84 s stall, then about 40 entity programs at 0.5–0.9 s | no hang |
| Plain Chrome, warm cache | 2.3 s; into the world 1.5 s | 0.4 s | plays |

The OpenGL back end compiles the same shader 14 times faster: the cost is the D3D11 path (HLSL), not the GPU. The
page files are 471 KB and loaded in 1.2 s; the network is not part of it. Entering a zone the first time also froze
the page 19.6 s (its programs were not cached yet).

### Frames (Graphics Auto and High, Frame rate 60, all after the shaders were cached)

| Scene | Setting | fps | p50 / p95 / p99 ms | worst ms | frames > 50 ms | GPU 3D % | CPU % (machine) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Hearthmere, standing | Auto | 60.0 | 16.7 / 17.0 / 17.2 | 18.2 | 0 | 45 | 6.5 |
| Hearthmere, walking | Auto | 57.2 | 16.7 / 16.8 / 17.0 | 716.7 | 1 | 60 | 4.7 |
| Hearthmere, standing | High | 60.0 | 16.7 / 17.0 / 17.3 | 17.7 | 0 | 57 | 6.6 |
| Hearthmere, walking | High | 60.0 | 16.7 / 16.8 / 17.0 | 18.0 | 0 | 72 | 6.7 |
| Market street (NPCs, few players) | High | 60.0 | 16.7 / 16.8 / 17.1 | 17.6 | 0 | 63 | 4.5 |
| Field, walking | High | 60.0 | 16.7 / 16.8 / 16.8 | 17.6 | 0 | 72 | 6.5 |
| Field with monsters, standing | High | 60.0 | 16.7 / 16.8 / 16.9 | 17.1 | 0 | 73 | 3.9 |
| Fight, first | High | 54.9 | 16.7 / 16.8 / 33.3 | 1066.7 | 5 | 81 | 11.8 |
| Fight, again | High | 59.6 | 16.7 / 16.7 / 16.8 | 33.3 | 0 | 80 | 11.5 |
| Field, standing | Auto | 60.0 | 16.7 / 16.8 / 16.8 | 16.9 | 0 | 36 | 15.4 |
| Field, walking | Auto | 60.0 | 16.7 / 16.7 / 16.7 | 16.8 | 0 | 66 | 10.8 |
| Fight | Auto | 57.7 | 16.7 / 16.7 / 16.8 | 950.0 | 1 | 67 | 13.7 |
| 4 min of play (walk, fight, potions) | Auto | 59.7 | 16.7 / 16.7 / 16.8 | 749.9 | 2 | 71 | 12.8 |
| 3 min of play, plain Chrome, warm cache | Auto | 60.0 | 16.7 / 16.8 / 16.9 | 17.8 | 0 | 71 | 5.7 |

Frame ms is the rAF interval; with held frames (#111) a still camera skips draws, which the GPU column shows (36–45 %
standing on Auto, 60–72 % walking). This run's Chrome used about 0.3–0.5 of a CPU core; the machine's CPU column
includes the measuring tools. The 0.7–1.1 s hitches came the first time something was done (the first walk, the first
fight, the first fight after a setting change) with the main thread free and no new program linked, and did not come
back on repeating it: most likely ANGLE building D3D shader variants in the GPU process on first draw (**not verified**).

**Against the M2 ("Heat", above):** the M2 ran the same scenes at 59–60 fps with its GPU 94–99 % busy at 2880 × 1800
device pixels; the 780M holds 60 fps at 36–81 % at 1920 × 945 (a third of the pixels). Rendering is not the limit on
this machine once it starts.

### Network

The zone's RTT (`rttUs`): **3.5–3.7 ms** median, 4.0 ms worst over 16 minutes, jitter 0.3 ms, no resync, no
reconnect. ICMP to the API and game hosts 3.7 and 4.4 ms (10 hops, the same country). API calls from the page 9–20 ms
(sign-up 290 ms). Prediction corrections during fights were 1 cm (one 0.22 m): no rubber-banding.

**Not measured:** fan and temperature (the machine was used remotely), Larkmeadow and other zones (level 10), zone
changes, many players (the live world had few), Firefox, other Windows GPUs (Intel, NVIDIA).

## Windows (geekom): the shader compile (issue 119)

The fix for the first visit above ([decisions.md](decisions.md) "Windows: the world shader in two stages"). Same
machine (GEEKOM A8 MAX, Ryzen 9 8945HS, Radeon 780M, driver 32.0.21030.2001, Windows 11 Pro 26200), Chrome
158.0.8127.88 and Edge 157.0.4341.46 on ANGLE D3D11, 2026-11-30.

**Method.** Three tools. (1) `node apps/web/tools/shader-bench.mjs`: the renderer in a headed browser with a new
profile (a cold shader cache) and `KHR_parallel_shader_compile`; it times each program from its compile call to the
moment its status is known, the main thread's wait in status reads, the first frame's draws one by one (a 1-pixel read
after each), then 900 frames of Hearthmere's plaza (12 figures, Graphics High, 1600 × 900, pixel ratio 1) with the GPU
time per pass over 120 walking frames (the renderer's fence timer). `origin/main` (2cb350e) ran in the same harness.
(2) ANGLE's translated HLSL (`--dump`, `WEBGL_debug_shaders`) compiled with `d3dcompiler_47.dll` (FXC) from Python,
timed alone: this is how the causes were found. (3) `pnpm e2e first-visit`: the real `/play/` on the local stack (vite
dev server, debug build), signed in, new profiles, headed.

### FXC alone, per program

| Program | Before: bytecode, compile | After: bytecode, compile |
| --- | --- | --- |
| world (High) | 667 KB, 85.3 s | trace 74 KB, 1.4 s; shading 204 KB, 3.3–3.6 s (one pass with the one loop: 273 KB, 10.4 s) |
| `entity:humanoid` | 205 KB, 9.2 s | 113 KB, 2.7 s |
| `entity:story_object` | 262 KB, 9.3 s | 100 KB, 1.9 s |
| `entity:story_mark` | 286 KB, 9.0 s | 110 KB, 1.6 s |
| `entity:drop` (a typical creature) | 83 KB, 0.9 s | 61 KB, 0.6 s |

Bisecting the world shader: without the march 5 s, without any prop SDF 4 s (1.3 s without the prop materials too);
`[loop]` on its loops changed nothing (FXC was not unrolling them); the time grows with about the square of the
bytecode (133 KB 2.7 s, 266 KB 12 s, 379 KB 31 s, 667 KB 85 s).

### In the browser, cold cache (shader bench)

| | Chrome before | Edge before | Chrome after | Edge after |
| --- | --- | --- | --- | --- |
| world: link (page blocked meanwhile, before) | 72.7 s | 70.3 s | trace 2.0 s, shading 0.4 s, not blocking | 2.1 s, 0.4 s |
| `entity:humanoid` link | 7.7 s | 8.8 s | 3.4 s | 3.4 s |
| `story_object`, `story_mark` link | 9.2, 9.2 s | 9.5, 8.1 s | 7.9, 7.6 s (in the background, after the first frame) | 8.2, 7.9 s |
| main thread blocked in all | 128 s | 128 s | longest single wait 3 ms | 20 ms |
| ready to draw (what a frame needs linked) | 128 s | 128 s | 3.6 s | 3.7 s |
| first frame (ANGLE builds world shading 3.2 s and humanoid 2.7 s for their outputs) | GPU process hung, context lost, no frame | the same | 6.0 s, drawn at 9.6 s | 6.0 s, drawn at 9.6 s |
| every program linked | – | – | 17.7 s | 18.1 s |
| worst frame after the first | – | – | 61 ms | 62 ms |

Before, the first draw built the world shader for its four outputs on the GPU process' main thread (84 s with the
watchdog off), and the watchdog killed the process: the context was lost and the next compile failed with an empty log.

### First visit, end to end (`pnpm e2e first-visit`)

| Run | Browser (UI) | Loading screen up | World drawn | In the zone (20 s on the title, then the click) | Frame gaps over 250 ms, 20 s walking |
| --- | --- | --- | --- | --- | --- |
| 1 | Chrome (en), first | 1.4 s | 8.1 s | 32.5 s (4.4 s after the click) | none |
| 1 | Edge (en), second | 1.1 s | 4.2 s | 25.9 s (1.7 s) | none |
| 2 | Edge (en), first | 1.5 s | 8.2 s | 31.6 s (3.5 s) | none |
| 2 | Chrome (vi), second | 1.2 s | 7.3 s | 29.1 s (1.8 s) | none |

Times from the address bar; the page is served by vite's dev server (unbundled modules, a debug build). The production
bundle (`pnpm --filter web build`, `vite preview`, the title without an API) drew the world at **7.5 s in Edge and 7.6 s
in Chrome** from a new profile. 20 s on the title stand for a first visit's sign-up, during which the figures' programs
are built for their first draw one at a time (`warmNext`); with it there was no frame gap over 250 ms and no main-thread
stall in 20 s of walking in the zone. Without it (the click at once, an earlier run) the zone stalled 0.7–4 s on its first
figures. The browser that ran second was faster to the world in each run; the AMD driver's own shader cache (outside
the profile, kept between runs) may explain part of it. The shots of the loading screen (en and vi), the world, the zone
and the lost-context notice are in `docs/playtest/runs/first-visit/`.

### GPU time and picture

| GPU ms per pass, 120 walking frames (Chrome) | world | entities | final | total |
| --- | --- | --- | --- | --- |
| before (one pass) | 6.62 | 1.22 | 0.96 | 8.83 |
| after, two stages (D3D11 only) | 7.52 | 1.05 | 0.96 | 9.65 |

The two stages cost about 0.9 ms more a whole frame at 1600 × 900 on the 780M (the trace target's write and read, and
the one loop); held frames draw a band of it. The one loop in a single pass cost 7.35 ms, so the one-pass form (every
other platform) keeps the reference's march.

A still scene (fixed time, seeded `Math.random`, `--shot`) compared pixel by pixel: on `--use-angle=gl` (the one-pass
form, as on the Mac) before and after are **identical** at noon and at night; on D3D11 the two stages differ from the
old one pass by at most 1 of 255 (0 pixels off by more than 2). GL and D3D11 differ from each other by the same 1.8 %
before and after.

**Not measured:** other Windows GPUs, Firefox, a production build on the live site; the Windows numbers above were
taken before `ENT_ONE_LOOP` (below), whose D3D11 form is the same shader code.

### Windows re-check after ENT_ONE_LOOP

The same machine, browsers and driver, 2026-11-30, the branch at `19342c7` against `main` at `1de515d` (`main` got the
shader bench and the e2e stack's Windows fixes copied in, nothing else). Shots and a short report:
`docs/playtest/runs/first-visit/windows-recheck/`.

**ENT_ONE_LOOP on D3D11.** `--dump` shows `#define ENT_ONE_LOOP 1` in the figure shaders and no `0` form; the bench made
53 programs, each of the 43 figures once (`world:high:trace` and `world:high:shade` for the world).

**First visit, `pnpm e2e first-visit`, 3 runs** (run 3 also emptied `D3DSCache` and the AMD `DxCache`/`DxcCache`; files
the driver held open stayed):

| Run | First browser: world drawn | Second browser: world drawn | In the zone after the click | Frame gaps over 250 ms in the zone |
| --- | --- | --- | --- | --- |
| 1 | Chrome (en) 8.3 s | Edge (vi) 7.4 s | 3.6 s, 1.0 s | none |
| 2 | Edge (en) 7.6 s | Chrome (vi) 7.5 s | 2.8 s, 1.1 s | none |
| 3 | Chrome (en) 8.2 s | Edge (vi) 4.3 s | 3.9 s, 2.8 s | Edge one of 583 ms |

The loading screen was up at 1.2–1.6 s each time, and no page logged a console error. `main` in the shader bench (new
profile): the world link blocked the page 79.3 s in Chrome and 73.4 s in Edge (134 and 129 s blocked in all), then the
GPU process was killed and the context lost (`Shader "sprite composite (vertex)" failed to compile`). With the watchdog
off, `main` drew its first frame at 227–229 s. The branch in the bench: ready to draw at 3.7–5.1 s, the first frame at
10.0–12.2 s, every program linked at 20–22 s, the longest status read about 1 ms.

**GPU time, shader bench, Chrome, 900 frames** (the window is frames 330 to 450, after the deferred programs are linked):
world 6.81 ms on `main`, 7.70 on the branch; whole frame 9.02 and 9.96 ms (Edge, branch: 9.03 and 12.03). With 240
frames the window is the first 120 frames after the first frame, while about 40 deferred programs still compile in the
background: there every pass on the branch, `ink` and `final` too, read about 3× dearer (world 23.6–24.1 ms, whole frame
32.5–33.1 ms, frame p50 27 ms against `main`'s 15 ms). That, not a slower GPU, is the "every pass about 3× slower"
sanity run above: the first 10 s or so after the world appears run below 60 fps on D3D11.

**`pnpm e2e render-perf`**, headless Chrome on the GPU, 1440 × 900 at pixel ratio 2. `main` needed `--disable-gpu-watchdog`
and a 400 s `enterGame` timeout to get past its compile; that run of `main` logged no console error either. GPU ms at a
pinned scale of 1.0 (High), `main` / branch, one sample from the Auto run and one from the High run:

| Scene | GPU whole frame | world | entities | final |
| --- | --- | --- | --- | --- |
| field | 8.63 / 9.35, 8.67 / 10.10 | 4.52 / 5.44, 4.82 / 5.85 | 0.49 / 0.48, 0.44 / 0.45 | 3.02 / 2.88, 2.93 / 3.34 |
| town-idle | 10.35 / 9.90, 10.61 / 10.07 | 1.88 / 2.60, 2.14 / 2.67 | 6.31 / 5.20, 6.04 / 5.09 | 1.92 / 1.92, 2.08 / 2.05 |
| town-walk | 12.93 / 16.53, 14.08 / 16.58 | 6.05 / 9.57, 6.92 / 9.53 | 2.61 / 2.51, 2.59 / 2.53 | 4.11 / 4.30, 4.41 / 4.35 |
| market (+40 figures) | 17.53 / 21.44, 21.15 / 21.67 | 6.14 / 9.51, 8.14 / 9.82 | 6.99 / 7.30, 7.77 / 7.08 | 4.11 / 4.21, 4.60 / 4.27 |
| market-geared | 17.94 / 20.45, 20.65 / 23.10 | 6.36 / 9.42, 8.32 / 9.86 | 6.61 / 6.42, 7.09 / 7.93 | 4.05 / 3.94, 4.32 / 4.24 |
| boss | 17.07 / 20.44, 20.56 / 22.90 | 5.17 / 7.74, 6.62 / 7.98 | 7.29 / 8.17, 9.46 / 10.78 | 3.96 / 3.81, 3.79 / 3.45 |
| boss-tamer | 20.29 / 27.05, 25.71 / 32.16 | 5.34 / 8.05, 6.65 / 8.23 | 10.51 / 14.84, 14.79 / 20.21 | 3.72 / 3.44, 3.51 / 2.90 |

- The world pass costs 1.0–3.5 ms more at 5.2 million pixels, about the bench's 0.6 ms a million pixels (the trace
  target). Because the game's world pass is cheaper per pixel than the bench's plaza, that is +20 to +60 % of it.
- The entity pass: humanoids are cheaper (`town-idle` −1.0 ms in both samples), creatures dearer: `boss` +0.9 and
  +1.3 ms, `boss-tamer` (the inkwell, 4 inkblots, 4 wisps, the Tamer's blot mastiff) +4.3 and +5.4 ms (+37 to +41 %).
  It is the one loop on D3D11, the same direction as on Metal before the fix; it was kept there for the compile time.
- Frame rate: Auto holds 60 fps on both in every scene (scale 0.65–0.8) and every Graphics setting matches `main`
  (Auto 60, High 60, Medium 59, Low 59 fps standing in the market). At **High** in the heavy scenes the branch is slower:
  market-geared 51.8 → 39.9 fps, boss 45.1 → 40.6, boss-tamer 36.7 → 31.3; the plain market 41.7 and 41.6.

### macOS: the merged loops

Mac mini (Apple M4), macOS 15.5, headless Chrome 157 on ANGLE Metal, 2026-11-30. The `--use-angle=gl` shots above did
not show what Metal does: with the figures' march and normal taps in one loop **on every platform** (this change before
`ENT_ONE_LOOP`, against `main` at `666d163`), 140 of 304 still shots differed by more than 1/255 (up to 172/255, at
most 0.009 % of a shot's pixels: nicks and gaps in ink lines), and 33 of 43 figure shaders were over 2 % dearer in the
entity pass in all 3 paired runs (median of those 5.8 %; `lantern_mother` +11.3 %, `colossus` +7.8 %). With `main`'s
shader text put back, High matched again (74 of 76 identical, 2 at 1/255). So the one loop is now D3D11 only. Below:
that fix (`9bcfd8c`'s code) against `main` at `1de515d`.

**Method** (temporary local harnesses, not in the repository). Still shots: one fresh page per scene and tier, 1440 × 900
at pixel ratio 2, a fixed time and hour, seeded `Math.random`, every program linked first, shots at about frames 4 and
64: the plaza at three hours, twelve geared heroes, skill effects, every figure shader, 13 biome spots at noon and
night. GPU: `main`'s pencil renderer and the branch's in one browser run, in alternating order, every figure marched
live and every frame whole (sprite cache and held frames off), scale 1.0, the renderer's fence timer over 240 frames.

| Still shots against `main` | Shots | Identical | Differ by 1/255 | Over 1/255 |
| --- | --- | --- | --- | --- |
| High | 76 | 74 | 2 (one pixel each) | 0 |
| Low | 76 | 76 | 0 | 0 |

`main` against itself and the branch against itself: 152 of 152 identical. A second pair of runs gave the same table.

| Entity pass, GPU ms, 5 paired runs (High; Medium and Low within 0.1 %) | `main` | Branch | Paired ratio (min to max) |
| --- | --- | --- | --- |
| every figure shader twice (76 figures) | 19.77 | 19.78 | 1.000 to 1.001 |
| 40 humanoids | 32.13 | 32.13 | 1.000 to 1.000 |

Each figure shader alone (12 on screen, 3 paired runs): **none of 43 was more than 1 % dearer in all 3 runs**; the
median change is 0.02 %. Single runs swing about ±25 % either way when the GPU changes clock (the unchanged `final` pass
moves with them), which put `arrow` and `blot_grandmother` 24 to 27 % up at the median and `drop` 23 % down; at the same
clock they match (`arrow` 1.24 and 1.24 ms, `blot_grandmother` 5.67 to 5.70 and 5.67 ms). In the two steady mixed
scenes the world pass was about 1 % (0.05 ms) dearer in every run (ratios 1.003 to 1.014) and the whole frame 0.1 to
0.3 %. The town and wild scenes, one figure each, swung too much to read (ratios 0.65 to 1.58).

Chrome (headed, a new profile; measured before `ENT_ONE_LOOP`): the loading screen was up for 29 ms (the system shader cache was not cleared), the world drew,
and the console held what `main`'s does.

## Server: netcode, room, shard and load (server.md §8, §10)

Same machine as the reference run (Apple M4, macOS 15.5, shared, load average about 2), cargo profile `release`
for `bins/game` and the loadbot, `game-release` for the tests and criterion. Run on 2026-11-27 for this ticket. The
numbers are single runs unless a range is shown.

### macOS timer caveat

macOS coalesces the shard's sleep timers: with the default `GAME_SPIN_US` (250 µs) the 40-room relay run had
lateness p99 984 µs (spec: ≤ 100 µs) while step and publish stayed far under budget. The shard thread now asks for
the top QoS class on macOS (commit a63e193), which was not enough on its own. All load numbers below therefore run
with `GAME_SPIN_US=6000` (the shard spins the last 6 ms before a deadline, which is about one core per shard). Linux
with the default spin is the reference platform for lateness and was not run here. L4 (`tc netem`) needs Linux and
was not run.

### Budgets (§8)

| Item (8p @ 60 Hz relay unless noted) | Limit | Measured | Result |
|---|---|---|---|
| Room `step` p99 | ≤ 0.4 ms | 4 µs (L1, 40 rooms); 9 µs (L3, 1 h); 3.6 µs (B2) | **met** |
| Room `publish` p99 | ≤ 40 µs | 7 µs (L1); 22 µs (L3); 2.4 µs (B2) | **met** |
| Tick lateness p99 / p99.9 | ≤ 100 / 500 µs | 7 µs p99 (L1, spin 6000); 1 / 2 µs (L3 last window); 984 µs p99 without spin | **met** with spin, **missed** with the default spin on macOS |
| Rooms per core (stop rule) | 30–60, rated 40 | 280 stable (broke at 300 on lateness p99 672 µs) | **met** |
| Bandwidth down per client | ≤ 8 KB/s | 1.3 KB/s (L1); 1.11 KB/s (L3, from `game_bytes_out_total`) | **met** |
| Bandwidth up per client | ≤ 3 KB/s | 1.2 KB/s (L1) | **met** |
| Room out total | ≤ 64 KB/s | about 10 KB/s (8 × 1.3) | **met** |
| Steady-state RSS growth | 0 | 1 h, 40 rooms: RSS swings 38–101 MB with matches starting and ending, no trend (first 10 min 38–101 MB, last 10 min 42–98 MB) | **met** |
| Ticks dropped | 0 (stop rule) | 0 in every run at or under the stable room count | **met** |
| Client predict step / full-window rollback | ≤ 0.25 ms / ≤ 4 ms | `Predictor::reconcile` 12 µs native for 16 ticks, 40 µs for 48 (the window cap, B1); in the browser the worst rollback was 7 ticks with no long frame | **met** (native) |
| arena8-sync (8p @ 30 Hz) at most the relay costs | ≤ relay | publish p99 32 vs 7 µs, 220 vs 280 stable rooms, down 2.8 vs 1.3 KB/s | **missed** (see below) |
| 100p @ 20 Hz encode (B3, synthetic crowd) | 2–5 ms, ≤ 50 µs/client | 810 µs per tick, 8.1 µs/client | **met** |
| 100p bytes per client per tick | ≤ 600 B budget | 598 B | **met** |
| 100p down per client | ≤ 12 KB/s | 598 B × 20 = 12.0 KB/s | **met** (at the limit, by design of the budget) |
| Ticket verify / admission | ≤ 60 / 200 µs | not timed | not measured |
| Server memory per room | ≤ 256 KiB | not isolated (whole node: 38–101 MB for 40 rooms and 320 sockets) | not measured |
| Input → confirmed at client | RTT + ≤ 1 tick | not timed | not measured |

**Sync costs more than relay.** The state-sync path encodes per client (interest, priorities, deltas) where relay
copies the same tick blocks to everyone, so on the same 8-player world it publishes about 4× slower and holds fewer
rooms. The relay-cost rule of §8 is not met. It is still far inside every absolute budget (step + publish p99 40 µs
against 0.5 ms). §8 now states the measured cost instead of the rule (docs/decisions.md).

### Load runs (loadbot, `bins/game` on one shard, dev directory)

| Run | Mode | Rooms (bots) | Time | Stable | step / publish / lateness p99 | Client RTT p50 / p99 | Down / up per client | Errors |
|---|---|---|---|---|---|---|---|---|
| L1 | arena8 relay | 40 (320) | 60 s | 40 | 4 / 7 / 7 µs | 141 / 313 µs | 1.3 / 1.2 KB/s | 0 desyncs, resyncs, disconnects, drops |
| L1 ramp | arena8 relay | to 300 | 150 s | 280 | 9 / 14 / 432 µs at 280; broke at 300 on lateness 672 µs | 2.0 / 50.7 ms | 1.3 / 1.3 KB/s | 196 outbox drops near the break |
| L2 | arena8-sync | 40 (320) | 60 s | 40 | 8 / 32 / 32 µs | 149 / 309 µs | 2.8 / 0.6 KB/s | 0; frame gap p99 33.5 ms (30 Hz) |
| L2 ramp | arena8-sync | to 240 | 120 s | 220 | 5 / 22 / 70 µs at 220; broke at 240 on lateness 535 µs | 3.9 / 11.3 ms | 2.9 / 0.6 KB/s | 0 |
| L3 | arena8 relay | 40 (320) | 10 min | 40 | — | 130 µs / 1.0 ms | 1.2 / 1.2 KB/s | 0 |
| L3 1 h | arena8 relay, `--rematch` | 40 (320 + 4 verify) | 3 630 s | 40 | 9 / 22 / 13 µs | 142 µs / 2.3 ms | 1.11 KB/s down (server count) | 0 desyncs, resyncs, dropped ticks, kicks; 10 bot disconnects, 1 164 outbox drops (below) |

- The verify bots (`--verify-bots 4`) run the real `ClientSession` with prediction and compare the server's hash
  every 30 ticks: 0 desyncs in every run. In the 1 h soak the rooms played about 470 full matches (3 760 bot
  match ends with `--rematch`).
- **L3 1 h disconnects:** 10 of about 3 800 bot sessions closed without a `MatchEnded` the bot had seen. The server
  logged no kick, panic or reject. The likely cause, not verified, is the outbox drops at the shared machine's load
  peaks: a dropped `MatchEvent::Ended` frame makes the bot count the following close as a disconnect.
- The 1 h report's `kbps` was wrong: the loadbot overwrote `joined_us` on each match while it summed the bytes. Fixed
  in this change (and the verify bot's `resyncs`); the downlink above comes from the server's byte counter.
- **L5 (allocator):** jemalloc against the system allocator on the relay ramp. System: 360 rooms stable (broke at 4
  dropped ticks). jemalloc: 200 and 281 in two runs. The spread between runs on this shared machine is larger than
  the difference, so there is no ranking. jemalloc returned memory after the ramp, the system allocator kept it.
  mimalloc is not wired (no feature in `bins/game`), so the spec's jemalloc vs mimalloc comparison was not run.

### Benches (B1–B3, criterion medians, in `bench-gate`)

| Bench | Median | Spec budget | Result |
|---|---|---|---|
| `encode_tick_block` | 37 ns | — | baseline |
| `write_relay_1` | 2.9 ns | — | baseline |
| `relay_decode_3` | 78 ns | ≤ 5 µs per message | **met** |
| `decode_input_3` | 5.6 ns | ≤ 5 µs io CPU per message | **met** |
| `delta_writer_1000` | 7.5 µs (7.5 ns/record) | — | baseline |
| `grid_rebuild_1000` | 2.75 µs | — | baseline |
| `select_top_64_of_1000` | 1.19 µs | — | baseline |
| `predictor_reconcile_16` | 12 µs | ≤ 4 ms | **met** |
| `predictor_reconcile_48` | 40 µs | ≤ 4 ms | **met** |
| `sync_encode_100p_tick` (B3) | 810 µs, 598 B/client | ≤ 5 ms | **met** |
| `room_tick_40_arena8` (B2) | 76 µs per tick for 40 rooms | — | baseline |
| `room_tick_40_sync8` (B2) | 317 µs per tick for 40 rooms | — | baseline |

B2 runs 40 rooms with real clients over the in-memory simulated network and times only the room:

| Mode | Per tick (40 rooms) | step p50 / p99 | publish p50 / p99 | Busy (of one core) | Frame | Outbox drops |
|---|---|---|---|---|---|---|
| arena8 | 76 µs | 750 / 3 583 ns | 1 000 / 2 417 ns | 0.48 % | 83 B | 0 |
| arena8-sync | 317 µs | 750 / 3 459 ns | 6 875 / 10 125 ns | 0.96 % | 130 B | 0 |

The B3 per-client state is about 27 KB (budget ≤ 4 MiB per room).

### Tests (T1–T10)

| Ticket | Where | Result |
|---|---|---|
| T1 netcode codec | `crates/sim/netcode/tests` (round trips, proptest, golden vectors, no-alloc) | pass |
| T2 fuzz | `apps/rust-api/fuzz` (5 targets, run locally; no workflow) | 60 s per target locally, 3–90 M runs each, no crash; coverage 111–541 edges |
| T3 room | `crates/game/room/tests` (jitter buffer, joins, resume, kicks, sim net + replay hashes, the #12 fixes, 100 ms) | pass |
| T4 shard | `crates/game/shard/tests` (order, stagger, catch-up, `catch_unwind`, effects retry, no-alloc after 17 start-up allocations) | pass |
| T5 ticket | `crates/game/ticket/tests` | pass |
| T6 host | `crates/game/app/tests` (two clients over ws, rejects, oversize, slow reader, busy/draining, kicks, rate limit, metrics) | pass |
| T7 matchmaking | `crates/modules/matchmaking/tests/flow.rs` on Postgres (`TEST_DATABASE_URL`) | 4 pass |
| T8 client netcode | `crates/sim/netcode` and `crates/game/room/tests/client_e2e.rs` | pass: lead settles within 2 s for ±200 ppm, 0–40 ms jitter, 20–200 ms RTT |
| T9 native ↔ wasm netcode | `scripts/check-wasm-hash.mjs` over `crates/game/room/tests/fixtures/net-replay.txt` | wasm = native over 358 stepping advances (305 rollbacks, a join mid-run), confirmed tick 357, 0 resyncs |
| T10 browsers | `apps/web/e2e/online.spec.ts` (`pnpm test:online`) | pass, below |

**T10, two Chrome contexts over the real stack** (API, Postgres, Redis directory, `bins/game`) with a TCP proxy that
holds every chunk 50 ms each way:

- Dev duel, page A on tier A and page B on tier B: both Running at 60 Hz in slots 0 and 1, RTT 99.9–100.1 ms, jitter
  0.6–0.7 ms, lead 1.7–2.7 ms against the 2 ms target. Over 6 s of movement: 361 frames per page, 5 rollbacks (29
  ticks, deepest 7), 0 stalls, 0 resyncs, **0 snaps** (frames where the own player jumps over 3× its step). Each page
  sees the other player move.
- Session resume: the proxy cuts page B's socket without a close frame. The page shows "reconnecting (1/4)", then
  Running on the same session; its tick keeps counting and page A never leaves Running. The 50 stalls happen during
  the outage (prediction capped at `max_predict`), none after. The lead reads −83 ms right after the resume (the
  room's window still covers the resent backlog) and 2.8 ms 3.5 s later.
- arena8-sync: two players form an arena after its 10 s wait. Header 30 Hz, 29.7–30.0 ticks/s, 0 resyncs.
- Not covered: the T10 "GC/allocation check over 10 s of play on the net path" (the socket and `NetSim` live in the
  worker, which Playwright's heap metrics do not reach).

### Bring up the online stack and rerun

```sh
# Postgres and Redis (Podman, named volumes)
podman run -d --name gb-test-pg -p 55432:5432 -v gb-test-pg:/var/lib/postgresql/data \
  -e POSTGRES_USER=user -e POSTGRES_PASSWORD=password -e POSTGRES_DB=stack postgres:17
podman run -d --name gb-test-redis -p 56379:6379 -v gb-test-redis:/data redis:7

cd apps/rust-api
# T7
TEST_DATABASE_URL='postgresql://user:password@localhost:55432/mm_test?sslmode=disable' \
  cargo test -p rb_mod_matchmaking --test flow

# API: .env.example plus DATABASE_URL/REDIS_URL above, PORT=47101, SMS_PROVIDER=stub, TRUST_PROXY_HOPS=1,
# CORS_ALLOWED_ORIGINS with http://localhost:4273 and :4274, MATCHMAKING_GAME_SERVERS=web-node and a
# MATCHMAKING_TICKET_KEY/KID pair; then `rb_bin_cli migrate up` and run target/debug/rb_bin_api with RUST_LOG=info
# writing to $API_LOG.
# Game node: the matching public key in GAME_TICKET_KEYS, GAME_SERVER_ID=web-node, GAME_DIRECTORY=redis,
# GAME_BIND=127.0.0.1:47200, GAME_PUBLIC_URL=ws://localhost:47200/play,
# GAME_ALLOWED_ORIGINS=http://localhost:4273,http://localhost:4274 (and GAME_SPIN_US=6000 on macOS).

cd ../web && pnpm build
E2E_ISOLATED_URL=http://localhost:4273 E2E_NOT_ISOLATED_URL=http://localhost:4274 \
  ONLINE_API=http://localhost:47101/v1 ONLINE_API_LOG=$API_LOG pnpm test:online

# Load (a node with GAME_DIRECTORY=dev, GAME_ALLOW_LOADBOT_KEYS=true and the loadbot kid in GAME_TICKET_KEYS)
cd ../rust-api && cargo build --release -p rb_bin_game -p rb_bin_loadbot
./target/release/rb_bin_loadbot --server ws://127.0.0.1:47000/play --admin http://127.0.0.1:47001/metrics \
  --server-id <id> --key <loadbot seed> --rooms 40 --duration 60s --verify-bots 4 --report l1.json
#   --scenario arena8-sync for L2 (node GAME_DEV_MODE to match), --ramp 2 --rooms 300 for the stop-rule ramp,
#   --duration 3630s --rematch for the soak

# Fuzz (nightly, cargo-fuzz)
cd fuzz && cargo +nightly fuzz run relay_reader corpus/relay_reader ../crates/sim/netcode/tests/golden \
  -- -max_total_time=300 -timeout=2
```

### Soak follow-up: disconnects, outbox drops, default spin (2026-11-28)

Follow-up to the L3 1 h soak above (10 bot disconnects, 1 164 outbox drops). Same stack as the load runs above: one
shard, 40 rooms × 8 bots + 4 verify bots, `--rematch`, seed 52. Every run here uses the **default config**: no
`GAME_SPIN_US`, which now defaults to 6000 µs on macOS (`DEFAULT_SPIN_US`, docs/decisions.md).

**Cause, found on the server side.**

- **Drops:** the session writers run on the `game-io` runtime, at the default thread priority. When other
  processes load the machine, the writers fall behind and the 4-frame outboxes fill, while the shard, at the top
  priority, keeps ticking. The original run shared the machine with builds and browser tests. Reproduced with 10
  CPU-bound processes (`yes`) beside the node. Fix: on macOS the `game-io` workers start at the top priority.
- **Disconnects:** the room sent `MatchEvent::Ended` after each tick's relay. With a writer freeing one slot per
  tick, the relay took the slot through the whole Ending phase, so `Ended` never went out before the room closed.
  No kick fired either, because each relay send reset the drop timer. The bot saw a close without `Ended` and
  counted a disconnect. Fix: `Ended` now goes right after the end tick's frame. Covered by test
  `ended_goes_out_through_a_slow_writer` (relay and sync).

| Run | Load beside the node | Build | Time | Outbox drops | Disconnects | Match ends | Lateness p99 | RTT p99 |
|---|---|---|---|---|---|---|---|---|
| S1 | none | before (spin 6000 by env) | 6 min | 0 | 0 | 320 | 3 µs | 0.30 ms |
| S2 | none | before (spin 6000 by env) | 30 min | 0 | 0 | 1 600 | 6 µs | 0.31 ms |
| S3 | 10 × `yes` | before (spin 6000 by env) | 7 min | **2 924** | 0 | 320 | 1 µs | 12.7 ms |
| S4 | 10 × `yes` | io priority, default spin | 7 min | **0** | 0 | 320 | 5 µs | 2.3 ms |
| **S5 soak** | none | final, default config | **25 min** (1 500 s) | **0** | **0** | 1 280 | 4 µs | 2.1 ms |

The `disconnect_reasons` field in each report was empty.

S5 in full:

- Server p99s: step 4 µs, publish 6 µs, lateness 4 µs.
- 0 ticks dropped, kicks, desyncs, resyncs, tick gaps, decode errors and rejects.
- RTT p50 121 µs, down 9.2 kbit/s per bot (1.15 KB/s).
- Node RSS between 33 and 93 MB, sampled every 30 s, with no upward trend: 57 MB at 30 s, 50 MB at the end.

S3 did not show the disconnect: a single 7 min run has 320 match ends, against 10 in 3 760 for the 1 h run. The
unit test reproduces it every time.

**Default spin.** macOS lateness p99 is now 1–5 µs (S4, S5 and three 60–90 s runs) with no env setting, against 984 µs before with the old
250 µs default. The budget is ≤ 100 µs, so it is **met**. Linux keeps 250 µs.

**Not explained: drops at teardown.** The server's raw counter rises by a few dozen in the second when the bots
disconnect after a run (31 after S5; 4, 44, 0 and 8 after four 60–90 s runs). That is after the report's last scrape, so no report counts them.
Drops while bots are connected were 0 in every run with the fix.

### Netcode at real-world RTT: adaptive input delay and window (2026-11-28)

Before: the client predicted at most 16 ticks (267 ms) and stalled from about 150 ms RTT. After: an adaptive input
delay (0–4 ticks) and prediction window (16–48 ticks), a median-based jitter and a lead controller that does not
snap on a TCP retransmit spike (docs/decisions.md). Same machine as above; server path unchanged.

**Latency matrix (in process).** `latency_matrix` in `crates/game/room/tests/client_e2e.rs`: 4 real
`ClientSession`s and the real room on a simulated TCP path (ordered; a "retransmitted" message arrives one RTT + 20 ms
late and holds the ones behind it), 4 s settle, then 120 s measured. Frozen = the predicted tick did not move for
more than 2 ticks (33 ms); a freeze is one stand-still of ≥ 100 ms. Late inputs = inputs the room had to replace.

| RTT / jitter / loss | frozen % before → after | freezes ≥ 100 ms per min | mean / max rollback depth | late inputs/s (4 players) | delay / window after |
|---|---|---|---|---|---|
| 4 ms / 1 / 0 % | 0 → 0 | 0 → 0 | 1.0 / 2 → 1.0 / 2 | 0 → 0 | 0 / 16 |
| 50 ms / 5 / 1 % | 0.54 → **0** | 0 → 0 | 6.4 / 13 → 4.8 / 12 | 1.34 → 2.35 | 0 / 16 |
| 150 ms / 15 / 1 % | 8.28 → **0.22** | 32.5 → **0.4** | 15.5 / 15 → 10.7 / 34 | 5.35 → 4.81 | 2 / 24 |
| 300 ms / 30 / 1 % | 16.74 → **1.67** | 33.5 → **5.5** | 14.4 / 15 → 23.7 / 47 | 58.5 → **8.19** | 4 / 44 |
| 300 ms / 30 / 0 % | 1.58 → **0** | 0 → 0 | 15.9 / 15 → 18.1 / 20 | 60.0 (all late) → **0** | 4 / 42 |

Before, every input of a 300 ms player reached the room late (the 16-tick window held the clock back), so the room
played repeat-last for them. After, with 1 % loss, 58–66 % of the frozen time is the window being full while a
retransmit holds the relay stream; the rest is lead snaps. Rollbacks are 60/s per client in every case (the busy
test input changes every few ticks).

**Real sockets (loadbot).** `--net-rtt/--net-jitter/--net-loss` put the same TCP-like delay line in front of the
verify bots (a real `ClientSession` each) on top of the real WebSocket to `bins/game`. 2 rooms × 8 bots, 16 of them
verify bots, 60 s, seed 52; before = the old node and client with the new loadbot's delay line.

| RTT / jitter / loss | RTT p50 / p99 measured | frozen % before → after | freezes ≥ 100 ms per min | stalls/s | mean rollback / max depth | lead snaps (16 bots) | delay / window after |
|---|---|---|---|---|---|---|---|
| 50 ms / 5 / 1 % | 58 / 128 ms | 0.50 → **0.06** | 0.1 → 0.1 | 0 → 0 | 6.4 / 15 → 4.9 / 12 | 186 → 13 | 1 / 16 |
| 150 ms / 15 / 1 % | 170 / 345 ms | 31.7 → **0.46** | 35.9 → **1.1** | 230 → 0.22 | 14.9 / 15 → 10.6 / 26 | 673 → 52 | 2 / 28 |
| 300 ms / 30 / 1 % | 344 / 745 ms | 53.0 → **2.16** | 35.7 → **5.3** | 240 → 2.9 | 13.8 / 15 → 22.2 / 47 | 734 → 106 | 4 / 48 |

0 disconnects, desyncs and resyncs in every run; server step / publish / lateness p99 at most 6 / 10 / 1 µs.

**Server hot path (L1, 40 rooms × 8 bots + 4 verify bots, 60 s, seed 52).** Already allocation-free per tick (D1,
`the_shard_loop_does_not_allocate_per_tick`), `TCP_NODELAY` on every socket, one frame per client per tick from the
room's frame arena, writers batching up to 9 frames per flush, no lock shared between rooms. The one per-message
allocation left on the io side, the 4 Hz `Pong`, now reuses a per-session buffer.

| L1 | RTT p50 / p99 | frame gap p50 / p99 | step / publish / lateness p99 | node CPU (avg) | tick gaps, drops, disconnects |
|---|---|---|---|---|---|
| before | 92 / 297 µs | 16.77 / 17.28 ms | 5 / 8 / 7 µs | 109 % | 0 |
| after | 105 / 313 µs | 16.77 / 16.90 ms | 5 / 7 / 1 µs | 109 % | 0 |

The node CPU is mostly the macOS spin (`GAME_SPIN_US` 6000 by default, about one core per shard), not the rooms.

**Rerun:**

```sh
cd apps/rust-api
cargo test --release -p rb_game_room --test client_e2e latency_matrix -- --ignored --nocapture
cargo bench -p rb_sim_netcode --features testkit --bench netcode -- predictor_reconcile
# a node as in "Bring up the online stack" (GAME_DIRECTORY=dev, GAME_DEV_MODE=1, loadbot kid), then:
target/release/rb_bin_loadbot --server ws://127.0.0.1:47000/play --admin http://127.0.0.1:47001/metrics \
  --server-id <id> --key <seed> --rooms 2 --verify-bots 16 --duration 60s --seed 52 \
  --net-rtt 150 --net-jitter 15 --net-loss 1      # the report's "client" block
target/release/rb_bin_loadbot ... --rooms 40 --duration 60s --verify-bots 4 --seed 52   # L1
```

## Join latency (Quick match to the first Running tick)

**Not measured yet**, before or after the fill wait, long poll and lobby preload (docs/decisions.md, "Join latency").
The target is under about 1.5 s for a solo `arena8` player. The default fill wait is 1 s of that, which leaves about
0.5 s for the round trips, the engine boot and the join; whether that is enough is not known.

`apps/web/e2e/latency.spec.ts` runs solo Quick matches in headless Chrome with a new browser context each run (cold
HTTP cache) and a random pause before each click, so a click does not lock to the phase of a server timer. Times are
from the click: `queued` (the POST answered), `ticket`, `socket` (first net report: the socket is open) and `running`
(first `Running` net state); `boot` is ticket → socket and `join` is socket → running. It reads only the page's fetches
and the net overlay, so the same file also measures an older web build.

Bring up the stack as in "Bring up the online stack and rerun", with these differences:

- `AUTH_EMAIL_BYPASS=true` on the API (the spec signs in by email).
- The production drivers, `CACHE_DRIVER=redis`, `PUBSUB_DRIVER=redis` and `QUEUE_DRIVER=redis`: the 1 s poll of the
  Redis job queue was part of the old delay, so a run on the memory queue understates "before".
- `LOG_LEVEL=info,rb_mod_matchmaking=debug` (API) and `LOG_LEVEL=info,rb_game_host=debug` (game node) for the
  server-side timings.

```sh
cd apps/web && pnpm build
E2E_ISOLATED_URL=http://localhost:4273 E2E_NOT_ISOLATED_URL=http://localhost:4274 \
  ONLINE_API=http://localhost:47101/v1 RUNS=10 LATENCY_REPORT=latency.json \
  pnpm exec playwright test --project=latency
```

For "before", run the same spec against the API, the game node and the web `dist` built from the old commit.

## MMO P10: zone client in the wasm (2026-11-28)

Machine: Apple M4, macOS 26.1. Method: `pnpm --filter rust-api build:wasm` (wasm-release, wasm-bindgen, `wasm-opt
-O3`), size as the build script prints it. P10 is merged on top of P14, P17 and P20.

| Measure | Budget | Result | Status |
| --- | --- | --- | --- |
| wasm size, brotli (with `ZoneSim`: zone codec, replica, own prediction) | < 300 KB (cap 1 MB) | 93.2 KB (303.4 KB raw) | **met** |
| Allocations in `ZoneSim::advance` + `write_snapshot`, steady state (native, `bins/wasm/tests/zone_sim.rs`) | 0 | 0 | **met** |
| Allocations in the zone server → client loop (encode, apply, predict; `netcode/tests/zone_codec.rs`) | 0 | 0 | **met** |

The room's zone publish times (server.md §8 encode budget with 100 clients) were not measured here; the T2 load
test below measures them.

## MMO T2: zone load test (2026-11-29)

**Machine.** Apple M4, 10 cores, 16 GB, macOS 26.1 (Darwin 25.1.0), on mains, other work closed. The game server,
the API, the bots, Postgres 16 and Redis 7 (Docker Desktop) all run on this one machine, so the bots' CPU (about half a
core) is taken from the server's.

**Method.** `pnpm load:zone` ([debug-kit.md](debug-kit.md#the-zone-load-test-pnpm-loadzone)): a throwaway stack with
the game server in `game-release` and the API in `release`, both with `debug-tools`, `GAME_ZONES=1`,
`GAME_DIRECTORY=redis`, `GAME_SPIN_US=6000` (macOS timer caveat above) and `GAME_DEBUG_ZONE_SOFT_CAP=100`. Then
`rb_bin_loadbot --scenario zone --bots 400 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s`: 400 wardens at
level 10 in god mode, 100 per home zone. 50 % fight the zone's monsters, 10 % travel between their home and 0:-1 about
once a minute (`/v1/mmo/transfer`), 10 % trade at the Hearthmere market clerk (half list an item, half browse and
buy), every bot wanders and says a line about every 30 s. The script samples the node's `/metrics`, `ps` and
`docker stats` every 2 s, and diffs Redis `INFO commandstats` and Postgres `pg_stat_*` over the 120 s window. Server
quantiles are the medians (and worst) of the per-period p50/p99 over the window. The runs are committed in
`docs/playtest/runs/load-zone/` (`t2-400x4` before the fixes, `t2-400x4-fixed` after, `probe-wander` without fights).
Allocations and bytes of one dense instance come from the crowd test: `cargo test -p rb_game_room --release --test
zone_crowd -- --nocapture` (100 avatars and 51 monsters in one view, 200 ticks).

Setup: 400 of 400 ready in 50 s (16 at a time: sign-in, character, enter, presets), 8 instances on 6 shards (one shard
holds 3 rooms, 60 room ticks a second).

### Budgets

| Item | Budget | Before fixes (`t2-400x4`) | After (`t2-400x4-fixed`) | Result |
| --- | --- | --- | --- | --- |
| Zone room step p99 (median of periods, per shard) | sim ≤ 4 ms (mmo.md §0) | 44–124 µs, worst 390 µs | 25–107 µs, worst 286 µs | **met** |
| Zone room publish p99 (busiest shard) | encode ≤ 5 ms for 100 clients (§0, B3) | 931 µs, worst 2177 µs | 843 µs, worst 1753 µs | **met** |
| Zone room per tick, step + publish | ≤ 10 ms (§10) | about 1.1 ms | about 1.0 ms | **met** |
| Encode per client (crowd test, 100 in one view) | ≤ 50 µs (server.md §8) | not recorded | 6.3 µs (p50 631 µs, p99 677 µs; a rerun after rebasing on T1: p50 615, p99 1431 µs, so ≤ 14.3 µs at p99) | **met** |
| Rooms per shard thread | 4 × (≤ 4 + ≤ 5 ms) < 50 ms | 3 rooms on one shard: ≈ 3 ms of 50 | ≈ 2.5 ms of 50 (3 × (76 + 739 µs)) | **met** |
| Tick lateness p99 | ≤ 100 µs (server.md §8) | median 1–3 µs, worst period 6–18 ms | median 1–2 µs, worst period 24 µs | **met** after; the baseline's bad periods were macOS timer noise, not tied to a fix |
| Allocations in zone step and publish | 0 | 0 (crowd test) | 0 (crowd test); `game_arena_grew_total` 0 | **met** |
| Bytes per client per tick, everything sent | ≤ 800 B (§0) | crowd 845 mean, 880 max | crowd 754 mean, 789 max; load 453 B a delta | **met** after, **missed** before |
| Down per client | ≤ 16 KB/s (800 B × 20) | 11.0 KB/s | 9.1 KB/s | **met** |
| Up per client | ≤ 3 KB/s (server.md §8) | 386 B/s | 387 B/s | **met** |
| Frames dropped (outbox full) | 0 | 19.4/s on the busiest shard, 24.6/s in all | 0 | **met** after |
| Ticks dropped, kicks, room panics | 0 | 0 | 0 | **met** |
| Transfer, token to the new zone's welcome | no budget | p50 62, p90 76, max 185 ms; 377 done, 0 failed | p50 47, p90 66, max 88 ms; 372 done, 0 failed | — |
| Client RTT (loopback) | no budget | p50 0.07, p99 0.19, max 334 ms | p50 0.09, p99 0.28, max 811 ms (one outlier) | — |
| Delta gap at the client | 50 ms | p99 52, max 223 ms | p99 50.4, max 228 ms | — |
| Disconnects in the window | 0 | 0 | 0 (2 bots lost a socket during setup and came back) | **met** |

### CPU, RAM, database and Redis

| Process | Before: CPU % median / worst, RSS MB median / worst | After |
| --- | --- | --- |
| game (6 shard threads) | 96.7 / 110, 177 / 322 | 96.1 / 103, 322 / 323 |
| api | 0.4 / 2.7, 36 / 48 | 0.1 / 1.5, 47 / 47 |
| loadbot (400 bots) | 45 / 128, 250 / 464 | 43 / 98, 462 / 462 |
| Postgres | 5.0 / 7.4, 92 / 94 | 2.9 / 3.3, 97 / 99 |
| Redis | 4.5 / 5.9, 17 / 19 | 2.2 / 2.2, 16 / 19 |

- **Game CPU is mostly the spin.** Step plus publish over all rooms is about 70 ms of work a second (7 % of a core for
  400 players); the rest of the 96 % is `GAME_SPIN_US=6000` spinning before each deadline on 6 shards. Linux with the
  default spin is the reference and was not run.
- **RAM.** Both runs end the window at 322 MB for the game server; the baseline was still climbing through its window
  (median 177 MB). That is 8 zone worlds, their terrain and 400 sessions. A trend over hours was not measured (no soak).
- **Postgres:** 13.8 commits/s; rows inserted 31.5/s, updated 56/s, fetched 258/s. Saves are 13.3/s
  (`zone_saves_total`), which is the 30 s cadence of 400 players (mmo.md §0 and §4.4: 100 jobs/s at 3 000). The largest
  writers in 120 s are `character_quests` (2 019 inserts, 3 458 updates), `items` (1 587 updates), `chat_log` (978
  inserts) and `characters` (932 updates).
- **Redis:** 522 → 296 commands/s, in 99 KB/s, out 62 KB/s. Before: `PING` 112/s and `UNWATCH` 112/s (the pool's
  checkout) on top of `PSETEX` 88/s (presence), `DEL` 35/s and `EVALSHA` 29/s. After: `PSETEX` 88, `DEL` 35, `EVALSHA`
  29, `GET` 20, `SET` 15/s.

### Hotspots found and fixed

1. **`OwnerState` went out every tick** (92 B a client a tick, 11 % of the byte budget): a ready cooldown was stamped
   with the current tick, so the bytes changed every tick. Now 0 means ready. Crowd test: `OwnerState` 92 → 0.6 B a
   client a tick, total 845 → 754 B. Load: down 11.0 → 9.1 KB/s per client. Tests:
   `owner_state_of_an_idle_avatar_does_not_change_between_ticks` (`netcode/tests/zone_codec.rs`) and the crowd test's
   `OwnerState` < 8 B and ≤ 800 B max assertions.
2. **Frames dropped on a full outbox:** a zone tick sends a client up to 5 frames steady and 7 while joining (crowd
   test), more than the outbox depth of 4. A zone session's outbox is now 16 (`ZONE_OUTBOX_DEPTH`): 24.6 drops/s → 0,
   with the frame arena never growing. The crowd test asserts a tick's frames fit in 8.
3. **Redis connection-pool round trips:** deadpool-redis sent `UNWATCH` + `PING` before every command (43 % of Redis's
   commands). The cache and the pub/sub publisher now share one multiplexed `ConnectionManager` each: 522 → 296
   commands/s, Redis CPU 4.5 → 2.2 %. Test: `a_call_sends_no_checkout_commands` (runs with `REDIS_URL`).

### Over budget or not fixed

- **Prediction corrections while fighting:** 264 000 in the window, about 5.5 a second per bot. The fighting bots make
  them: `probe-wander` (20 bots, no fights) had 4 in 20 s. The server walks an avatar to its target and the client does
  not predict that walk (`predict.rs`). There is no budget for it and the correction is smoothed, but it is the next
  thing to look at for how a fight feels (docs/decisions.md). Fixed since: [pursuit prediction](#pursuit-prediction-2026-11-29), 5.5 → 0.2 a second.
- **Input late or missing:** about 37/s on the 3-room shard, 10/s on the next (of 8 000 inputs a second in all). The
  bots and the server share the CPU, so a bot's 20 Hz send drifts; not separated from a server cause in this run. Since
  separated: the load bot and the zone client, both fixed ([capacity](#capacity-measured-2026-11-29)).
- **Not measured:** Linux lateness with the default spin, separate machines for the bots and the server, RSS over a
  soak, and the bots' own memory (462 MB for 400 bots, held histograms; not a server number).

## Pursuit prediction (2026-11-29)

The client now predicts the server's walk to a clicked target (docs/decisions.md, "Pursuit prediction").

**Machine and method.** As [the T2 load test](#mmo-t2-zone-load-test-2026-11-29): Apple M4, 10 cores, 16 GB, Darwin
25.1.0, `pnpm load:zone -- --bots 400 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s`. "Before" is
`t2-400x4-fixed` (main at 20013b9), "after" is `pursuit-after`; both are in `docs/playtest/runs/load-zone/`. The
harness numbers come from `cargo test -p rb_sim_netcode --release --test zone_codec a_pursuit_walk` (8 fights against
a bristlehog, server and client in step, 50 ms ticks) and the native-against-wasm trace
`node scripts/check-rules-parity.mjs`.

| Measure | Before | After |
| --- | --- | --- |
| Corrections in the 120 s window, 400 bots | 263 992 | 9 545 |
| Corrections a second per bot | 5.50 | 0.20 |
| Harness: corrections over 8 fights (≈ 420 ticks) | 141 | 8 (one per pursuit start, 0.27 each: one tick of walk) |
| Allocations in a predicted fight (harness) | — | 0 |
| Parity `pursue`: server against predictor, 1 200 ticks | — | bit-equal on every tick, native and wasm |
| Parity `pursue`: a predictor fed deltas 5 ticks late | — | 24 corrections for 12 pursuit starts (each start and each kill) |
| `OwnerState` `PURSUIT` (sent on change only) | — | 12 B when it changes; harness 18 times in 580 ticks |
| Crowd test bytes a client a tick (`zone_crowd`) | 754 mean, 789 max | 754 mean, 789 max; `OwnerState` 0.6 |
| Load: down per client | 9.1 KB/s (453 B a delta) | 9.8 KB/s (492 B a delta) |
| Load: zone room step p99, busiest shard (median / worst) | 107 / 171 µs | 109 / 334 µs |
| Load: zone room publish p99, busiest shard (median / worst) | 843 / 1753 µs | 963 / 1579 µs |

- **Remaining corrections** are the pursuit starts and the deaths of pursued targets, which the client learns of a
  round trip late. Each is one smoothed correction of about one tick of walk.
- **Down per client rose 9 %**, almost all of it on shard 1 (the shard with three rooms: 2.82 → 3.16 MB/s); the others
  moved both ways. It is not the new section: the crowd test's bytes are unchanged and `PURSUIT` costs under 1 B a
  client a tick. The likely source is how the bots fought (actions sent 36 557 → 38 141, and the pursuit no longer
  crawls during a wind-up), but this was not separated from run-to-run spread. Still within budget (16 KB/s).
- **Not measured:** a human playtest of how the start-of-walk correction looks, and a "before" run on the same day
  (the baseline is the merged T2 run on the same machine and configuration).

## Economy (mmo.md §13.8, P22)

Targets per realm and week. **Not measured yet**: there is no player ledger to roll up.

| Measure | Target | Measured |
| ------- | ------ | -------- |
| Sinks / sources, level 60+ | ≥ 85 % | not measured (`economy_daily` has no level) |
| Sinks / sources, whole realm | no target set | not measured |
| Total gold per active character, growth | ≤ 10 % per week | not measured (not in the rollup) |

Net gold of the last 7 full days by realm and reason (the faucet, sink and transfer reasons are listed in mmo.md §13.8):

```sql
SELECT realm, reason, sum(gold_in) AS gold_in, sum(gold_out) AS gold_out, sum(items) AS items
FROM economy_daily
WHERE day >= (now() AT TIME ZONE 'UTC')::date - 7 AND day < (now() AT TIME ZONE 'UTC')::date
GROUP BY realm, reason
ORDER BY realm, reason;
```


## Capacity: measured (2026-11-29)

Replaces the 1000-player estimate extrapolated from T2. Measured on `6f1711e` plus the capacity branch (the load
bot and zone client fixes below, `GAME_ZONES_PER_SHARD`).

**Machine.** The T2 machine: Apple M4 (4 performance + 6 efficiency cores), 16 GB, macOS 26.1 (Darwin 25.1.0).
Game server, API, load bots, Postgres 16 and Redis 7 (podman containers) share it: there was no second machine.

**Method.** `pnpm load:ramp` ([debug-kit.md](debug-kit.md#the-zone-load-test-pnpm-loadzone)), one fresh `pnpm
load:zone` stack per step:

```sh
pnpm load:ramp --prefix cap2 --steps 200,400,600,800,1000,1200,1400,1600,2000 --keep-going --soft-cap 0 \
  -- --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32
```

The bots are the T2 mix (home zones 0:0, 0:-1, 1:0 and −1:0; 50 % fight, 10 % travel, 10 % trade, all chat), set up
32 at a time, then measured together for 120 s after a 15 s warmup. `--soft-cap 0` keeps production placement: a new
channel opens at 80 of 120. The node runs the production defaults (`GAME_SHARDS=0`: 6 shards here,
`GAME_ZONES_PER_SHARD=4`) and the macOS spin (`GAME_SPIN_US=6000`, [timer caveat](#macos-timer-caveat)). The bots run
in one process at nice 0: nice 10 did not lower the server's lateness (below). Each step's `report.md` and the ramp's table
are in `docs/playtest/runs/load-zone/cap2-<bots>/` and `cap2/ramp.md`; the first ramp, before the load bot fixes,
is `cap/`.

### Per step

Server quantiles are the median over the window of the per-second p99, on the worst shard. CPU % is of one core.

| Bots | 200 | 400 | 600 | 800 | 1000 | 1200 | 1400 | 1600 | 2000 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| zone rooms (max on a shard) | 6 (3) | 11 (3) | 13 (3) | 14 (4) | 17 (3) | 19 (4) | 22 (5) | 25 (5) | 25 (5) |
| step p99 µs (budget 4000) | 70 | 100 | 103 | 113 | 132 | 120 | 133 | 134 | 144 |
| publish p99 µs (budget 5000) | 435 | 715 | 650 | 754 | 804 | 784 | 877 | 801 | 1077 |
| tick lateness p99 µs (budget 100) | 2 | 3 | 2 | 3 | **463** | **589** | **698** | 4 | **429** |
| busiest shard busy % (budget 80) | 2.3 | 3.8 | 4.0 | 3.7 | 4.8 | 4.5 | 5.3 | 5.5 | 7.2 |
| shard work, cores | 0.031 | 0.068 | 0.106 | 0.137 | 0.186 | 0.214 | 0.262 | 0.284 | 0.365 |
| game CPU % | 84 | 128 | 153 | 166 | 189 | 210 | 287 | 316 | 329 |
| game RSS MB | 228 | 398 | 395 | 531 | 507 | 526 | 610 | 611 | 621 |
| API CPU %, RSS MB | 0.5, 48 | 0.6, 49 | 0.6, 48 | 0.6, 48 | 0.7, 45 | 0.8, 37 | 1.0, 37 | 1.3, 36 | 1.6, 36 |
| Postgres CPU %, RSS MB | 4.7, 118 | 5.6, 141 | 6.5, 129 | 7.7, 139 | 8.5, 132 | 9.1, 123 | 9.1, 131 | 9.1, 125 | 10.4, 141 |
| Redis CPU %, RSS MB | 2.4, 12 | 3.3, 18 | 4.2, 25 | 5.0, 31 | 5.6, 39 | 6.4, 47 | 6.8, 56 | 7.2, 66 | 8.7, 94 |
| load bots CPU % | 18 | 40 | 62 | 86 | 109 | 129 | 148 | 168 | 199 |
| egress MB/s | 1.44 | 3.12 | 4.92 | 6.58 | 9.32 | 10.35 | 12.50 | 13.26 | 16.52 |
| ingress KB/s | 75 | 150 | 225 | 300 | 375 | 450 | 525 | 600 | 736 |
| down per client KB/s | 7.4 | 8.1 | 8.4 | 8.5 | 9.6 | 8.9 | 9.2 | 8.5 | 8.8 |
| Postgres commits/s, ms active per commit | 13.3, 1.17 | 13.6, 1.23 | 12.7, 1.15 | 12.6, 1.03 | 12.9, 1.08 | 13.8, 1.08 | 15.5, 1.16 | 16.9, 1.29 | 20.5, 1.63 |
| Redis commands/s | 193 | 302 | 399 | 502 | 604 | 702 | 802 | 913 | 1097 |
| Redis µs per command, p99 µs | 18.5, 432 | 15.9, 362 | 14.9, 336 | 15.3, 330 | 14.5, 344 | 15.0, 352 | 15.1, 317 | 15.5, 375 | 17.1, 541 |
| saves/s | 6.8 | 13.3 | 19.9 | 26.8 | 33.4 | 40.2 | 47.0 | 54.1 | 65.6 |
| transfers done/asked (whole run) | 181/181 | 368/368 | 555/555 | 752/752 | 947/947 | 1180/1180 | 1428/1428 | 1683/1684 | 2266/2266 |
| transfer p99 ms | 76 | 79 | 81 | 76 | 79 | 87 | 87 | 105 | 4260 |
| drops/s (ticks, outbox frames) | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 |
| late inputs/s (of 20 a bot) | 3.8 | 2.6 | 6.5 | 14.4 | 36.6 | 108 | 93 | 132 | 549 |
| bots ready, disconnects | 200, 0 | 400, 0 | 600, 0 | 800, 0 | 1000, 0 | 1200, 0 | 1400, 0 | 1600, 0 | **1943, 28** |
| setup s (sign-in to ready) | 16 | 30 | 44 | 56 | 70 | 87 | 115 | 142 | 211 |

Postgres's commit time itself is under 0.1 ms; "ms active per commit" is all statement time over commits. Saves are
the 30 s cadence (about 33 a second per 1000 players) and go out through the Redis queue in batches, so commits grow
slower than saves.

**Verdict for 1000 players: met on this machine.** At 1000 bots every server budget held except tick lateness, and
that is not load: shards 0 and 1 were late (p99 145 and 463 µs) while shards 2–5, with the same rooms, stayed at
1–3 µs, the busiest shard was 4.8 % busy, and 1600 bots with more rooms was back at 4 µs. macOS places six spinning
shard threads, the API, the containers and the bots on 4 performance and 6 efficiency cores as it likes; a shard
moved to an efficiency core wakes late ([timer caveat](#macos-timer-caveat)). Linux with pinned shards
(`GAME_PIN_CORES`) is the reference and was not run.

### The first bottleneck: zone rooms per node

2000 bots is the first step that really fails: 57 bots never got in and 28 were refused while travelling. The
server was not short of CPU (shard work 0.37 cores, the busiest shard 7.2 % busy). The node refused new zone rooms
with `busy`: 1066 refusals. Its cap is `GAME_ZONES_PER_SHARD` × shards = 4 × 6 = 24 zone rooms, and the peak
sample counted 25 at both 1600 and 2000 bots (a room counted as it closes). Placement opens a channel at 80 of 120, and travellers spread over
the neighbouring zones, so 24 rooms hold about 1600–1900 players in this mix, not 24 × 120.

The 4 is mmo.md §0's budget for a worst-case room (4 × (4 ms sim + 5 ms encode) < 50 ms). Measured rooms use about
0.13 + 0.8 ms a tick at p99: 4 rooms are about 4 % of a shard. The cap is now a setting, `GAME_ZONES_PER_SHARD`
(default still 4, docs/deploy.md). With it at 8:

`pnpm load:ramp --prefix cap3 --steps 2000,2500,3000 --keep-going --soft-cap 0 --zones-per-shard 8 -- <same>`
(`cap3/ramp.md`; 3000 was stopped in setup, the machine was saturated at 2500).

| Bots, 8 rooms a shard | 2000 | 2500 |
| --- | ---: | ---: |
| bots ready, disconnects | **2000, 0** | 2492, 7 |
| zone rooms (max on a shard) | 29 (5) | 45 (9) |
| step / publish p99 µs | 272 / 1528 | 310 / 1647 |
| tick lateness p99 µs | **1185** | **1357** |
| busiest shard busy %, shard work cores | 8.1, 0.43 | 12.2, 0.61 |
| game CPU %, RSS MB | 345, 617 | 447, 867 |
| load bots CPU % | 205 | 231 |
| Postgres CPU %, RSS MB, commits/s, ms per commit | 8.9, 159, 19.4, 1.90 | 11.7, 154, 23.6, 2.50 |
| Redis CPU %, RSS MB, commands/s, µs per command | 7.1, 87, 1114, 20.0 | 10.0, 122, 1315, 27.1 |
| egress MB/s, ingress KB/s | 17.4, 761 | 20.0, 987 |
| transfers done/asked, p99 ms | 2205/2205, 153 | 2918/2946, 1237 |
| drops/s, late inputs/s | 0, 1060 | 0, 3039 |
| bot wake late p99 ms | 10.3 | 41.7 |

With the cap raised every bot got in at 2000 and none was dropped. Then **the machine runs out**: game 3.5 cores
plus bots 2 cores plus the containers on 4 performance and 6 efficiency cores. The bots wake 10 ms late (40 ms at
2500), the shards are late at p99 though the busiest is 8–12 % busy, and at 2500 the node hits 6 × 8 rooms again
(`no zone instance available` on 8 entries and 28 transfers). The shards' own work is still well inside budget:
step p99 0.3 ms, publish 1.6 ms, 9 rooms on a shard at 12 % busy. **This co-located Mac holds about 2000 players;
the server alone, about 1 core of work at 2000, is not what stops it.**

**Where the game server's CPU goes** (`ps -M` and `sample` of the node at 2000 bots, `cap3-2000`): the two `game-io`
threads 0.42 cores each, more system time than user, mostly `sendto` (one call per frame: about 86 000 a second);
the six shard threads 0.37–0.51 cores each, of which 0.43 cores in all is work and the rest the macOS spin; `game-side`
0.015. So a player costs about 0.2 shard and 0.45 io cores per 1000 on an M4, without the spin. Writing a tick's
frames to a socket in one call would cut the io half; not done here.

**On a real host the first limit is the same cap, and it comes much earlier.** `GAME_SHARDS=0` makes cores − io (2) −
side (1) − 1 shards, at least one: a 4 vCPU host has **1 shard, so 4 zone rooms: about 320 players** before the node
refuses. Then memory: the prod files cap the game container at `GAME_MEM_LIMIT=256m`, and the game server is at
400 MB with 400 players, so the container is killed long before 1000. Raise the cap, `GAME_MEM_LIMIT` and, past
about 2000 players, `REDIS_MEM_LIMIT` (sizing below).

### Sizing

From the measured steps; 5000 is extrapolated. Per player: 9 KB/s down, 375 B/s up, a save every 30 s, and about 0.65
M4 cores per 1000 in the game server (0.2 shard + 0.45 io, without the spin). Linux was not run: count a cloud vCPU as
half an M4 core until it is. Zone rooms: 17 at 1000, 29 at 2000, 45 at 2500 (travellers spread over more zones, and
channels empty slowly), so set the node's cap (shards × `GAME_ZONES_PER_SHARD`) with half again of headroom. Set
`GAME_SHARDS` by hand on a small host: auto gives 1 shard on 4 vCPU.

| Players | Zone room cap | Game server CPU | Game RSS | Egress | Postgres | Redis |
| --- | --- | --- | --- | --- | --- | --- |
| 1000 | ≥ 26: `GAME_SHARDS=2`, `GAME_ZONES_PER_SHARD=16` | ≈ 0.7 M4 cores: 2 vCPU, a 4 vCPU host with the API, Postgres and Redis | 0.5 GB: `GAME_MEM_LIMIT=1g` | 9.3 MB/s, 75 Mbit/s, 24 TB a month at full load | 13 commits/s, 33 saves/s, 9 % of a core, 0.15 GB | 600 cmd/s, 40 MB, 6 % of a core |
| 2000 | ≥ 45: 3 × 16 | ≈ 1.3 cores: 4 vCPU, an 8 vCPU host | 0.62 GB: `1g` | 17 MB/s, 140 Mbit/s | 20 commits/s, 66 saves/s, 10 %, 0.16 GB | 1100 cmd/s, 90 MB: `REDIS_MEM_LIMIT=256m` |
| 5000 | ≥ 110: 8 × 14 on one node, or 2–3 nodes | ≈ 3.3 cores: 8 vCPU for one node | ≈ 1.8 GB (0.87 GB at 2500): `3g` | 45 MB/s, 360 Mbit/s | ≈ 50 commits/s, 170 saves/s; ms per commit rose 1.1 → 2.5 by 2500 | ≈ 2800 cmd/s, ≈ 250 MB: `512m` |

A shard with 9 rooms was 12 % busy, so 16 rooms a shard is about a quarter of one; the spec's 4 stays the default
until a crowded room (a world boss, 120 in one view) is measured at that density.

The API is idle in play (1–2 % of a core, under 50 MB): it works at sign-in, entry and travel. Setup ran about
14 players a second with 32 at a time, sign-in p99 3–6 s; a 1000-player login storm after a restart takes over a
minute at that rate. Redis memory grows with players (about 45 MB per 1000; 122 MB at 2500, against the prod
`REDIS_MEM_LIMIT=128m`) and was not broken down.

### Late inputs: the load bot and the zone client, fixed

The first ramp (`cap/`, before these fixes) broke at 1400 on lateness and showed 1 100 to 50 000 late inputs a
second, as if the server were behind. Three client bugs made them:

| 800 bots, 60 s | late inputs/s | up per client | transfers failed | run |
| --- | ---: | ---: | ---: | --- |
| before | 28 276 | 1452 B/s | 1 of 735 | `diag-clock-800` |
| terrain preload + clock snap fix | 36.9 | 384 B/s | 392 of 1022 | `diag-fixed-800` |
| + setup waits for its level | 98.3 | 384 B/s | 0 of 697 | `diag-setup-800` |
| same, bots at nice 10 | 32.6 | 384 B/s | 0 of 694 | `diag-nice10-800` |
| ramp step, 120 s | 14.4 | 384 B/s | 0 of 752 | `cap2-800` |

1. **The load bot built a zone's terrain on every welcome** (about 160 ms) on a tokio worker, so every bot on that
   worker missed its ticks. Bots now share one built terrain per zone (`zone_terrain`, `preload_terrain`).
2. **The zone client dropped the rest of a clock snap.** A client more than 4 ticks behind ran 4 and forgot the
   rest, so it stayed behind and every input came late; it then sent 3 to 4 times the inputs (1452 B/s up). The
   snap's ticks are now owed: at most 4 a frame, up to 64 owed, up to 16 held (`netcode/src/zone/client.rs`, server.md
   §5). The web client has the same code. Tests: `a_clock_far_behind_catches_up_within_a_few_snaps`,
   `a_preloaded_terrain_is_kept_by_the_welcome` (`netcode/tests/zone_codec.rs`).
3. **Setup ops sent before the node listened.** The node subscribes a character's debug channel after the welcome,
   so the level preset published right after it could be lost. Those bots travelled at level 1 and the API refused
   them (`the zone needs a higher level`: 354 of 676 at 400 bots, `diag-lvl-400`; the API now logs the refusal). A
   bot now waits until it sees level 10 and sends the setup again after 3 s (`debug_ops.setup_resent`, about 1 bot in
   9). Debug-kit only; the shipping `gm/*` commands use the same channel and were not changed (docs/decisions.md).

With those fixed, late inputs at 1000 bots are 37 a second out of 20 000, and they grow with the bots' own CPU
(`bot wake late p99` 2.4 ms at 1000, 4.4 ms at 2000): the load bots are the clients that fall behind, not the server.
**Niced bots:** at nice 10, late inputs were lower (33/s against 98/s), but one shard's lateness went to 139 µs p99
against 3 µs, as at 1000–1400 bots above. Not a clear win on this Mac, so the ramp keeps one process at nice 0.

### Not measured

Linux (default spin, pinned shards), the server and the bots on separate machines, many nodes, RSS over hours, and
the API under a login storm on its own. Decisions: [docs/decisions.md](decisions.md), "Capacity ramp".

## Wanderers: cost (2026-11-30)

Issue 116, mmo.md §11.7. A wanderer is a real hero in a zone room, so the server's cost is that of one more player;
what is new is the `rb_bin_wanderers` process and its requests.

**Machine and method.** As [MMO T2](#mmo-t2-zone-load-test-2026-11-29): Apple M4, 10 cores, 16 GB, macOS 26.1
(Darwin 25.1.0), everything on one machine. `pnpm load:zone --reuse-build -- --bots 400 --zones 0:0,0:-1,1:0,-1:0
--duration 120s --warmup 15s`, once without wanderers (`wanderers-0`) and twice with `--wanderers 8` (`wanderers-8`,
`wanderers-8b`): the script starts the service (release build) after the bots are in, with `WANDERERS_MAX=8`,
`WANDERERS_PER_ZONE=2`, `WANDERERS_POLL_S=3` and `WANDERERS_CHAT_EVERY_S=20` (nine times the production chat rate),
waits until they are in (7 of 8 both times: each zone wants 1 or 2 this hour), then measures. Reports in
`docs/playtest/runs/load-zone/wanderers-*`.

| Item | Budget | Without (`wanderers-0`) | With 7 (`wanderers-8`) | With 7 (`wanderers-8b`) | Result |
| --- | --- | --- | --- | --- | --- |
| Zone room step p99, busiest shard (median / worst period) | sim ≤ 4 ms | 180 / 369 µs | 151 / 1050 µs | 106 / 181 µs | **met** |
| Zone room publish p99, busiest shard | ≤ 5 ms | 1204 / 1804 µs | 1115 / 1776 µs | 848 / 963 µs | **met** |
| Tick lateness p99 (median / worst period) | ≤ 100 µs | 1–40 / 477 µs | 1–3 / 19 311 µs | 1–2 / 1850 µs | median **met**; worst periods missed in both runs with wanderers, see below |
| Work (step + publish), cores | — | 0.084 | 0.086 | 0.073 | no change |
| Down per client | ≤ 16 KB/s | 9.9 KB/s | 8.1 KB/s | 8.2 KB/s | **met** |
| Frames or ticks dropped, disconnects | 0 | 0 | 0 | 0 | **met** |
| Saves/s, Postgres commits/s | — | 13.1, 13.4 | 13.9, 14.6 | 13.9, 14.8 | +7 heroes' saves |
| Redis commands/s | — | 298 | 323 | 324 | +8 % |
| `rb_bin_wanderers` CPU (window mean), RSS | `WANDERERS_MEM_LIMIT` 96 MB | — | 1.2 %, 17 MB | 0.9 %, 24 MB | **met** |

- **The zone budgets do not change.** Step and publish stay where the run-to-run spread of the baseline puts them (the
  second run with wanderers is below the baseline). Work per second is the same within noise.
- **Lateness.** `wanderers-8` had one bad period on every shard at once (6–19 ms), which is the macOS timer noise
  T2 also saw, not a room cost. The service runs in its own process and touches no shard thread. `wanderers-8b` had
  one 1.85 ms period on one shard. Both runs with wanderers missed the 100 µs budget in their worst period. The
  baseline missed it too (477 µs). In every run the median period is 1–40 µs. Linux with the default spin is the
  reference and was not run.
- **The service.** Under 1.5 % of a core and 17 to 24 MB for 7 wanderers, far under its 96 MB limit. That RSS
  holds the zone terrains it shares between wanderers and one A* finder (about 5 MB, decisions.md); the split was not
  measured. Each
  wanderer thinks 4 times a second and advances its client at the zone's tick rate.
- **Not measured:** a soak of the service over hours (its RSS over a reset), and Linux.

## Hidden tab keepalive (2026-11-30, issue 101)

A hidden tab now keeps its zone socket (mmo.md §9.5): the server's deltas still arrive and are decoded, and once a
second the page sends a still input and a ping. The question was whether that raises the hidden tab's CPU above
the cost of a hidden tab with no socket (#99: Chrome CPU 1.8 % on the M2).

**Machine.** AMD Ryzen 9 8945HS (8 cores), 32 GB, Windows 11 Pro, on AC power. Google Chrome stable, headless,
through `pnpm e2e reconnect`: a debug build of the servers and the web on vite dev (`VITE_DEBUG_TOOLS=1`), tier A.

**Method.** Two heroes in Hearthmere with monsters about. Both tabs are hidden with `__debug.hide(true)`, so neither
draws. Chrome's own per-process CPU time (CDP `SystemInfo.getProcessInfo`, every process of the run's Chrome,
`chromeCpuTimes` in `scripts/e2e/lib/power.mjs`) is read at the start and end of a window, 100 % = one core. The
`top` sampler of the Heat runs is macOS only. Kept alive: hidden 180 s, window 30–150 s. No socket: the same tabs
with a 15 s hold (`__debug.net('hold', 15000)`), so each page closed its socket at 15 s. That is the state of a
hidden tab before this change, 10 s in. Window 25–85 s. One run
(`docs/playtest/runs/reconnect/`, steps 8 and 9).

| Two hidden tabs | Chrome CPU % | renderers | GPU process | browser | network |
| --- | --- | --- | --- | --- | --- |
| kept alive (socket, keepalive) | 7.4 | 5.2 | 1.4 | 0.4 | 0.4 |
| no socket (as before) | 16.6 | 7.1 | 9.4 | 0.1 | 0 |

**Result.** The keepalive does not raise a hidden tab's CPU: both renderers together used 5.2 % of a core while
decoding 20 deltas a second each and sending their keepalives, against 7.1 % with no socket at all. The difference is
within this setup's noise (the GPU process swung from 1.4 to 9.4 % with nothing drawn). Per tab that is about 2.6 %
of a core, near the 1.8 % of #99. That figure is not the same measure: a different machine, `top` on macOS for one
tab, a production-like build. A headless page also keeps getting rAF while hidden (the frame loops return at once),
so a really hidden tab costs less than this. A hidden tab came back after 3 minutes in 0.0 s with no reconnect, and
its hero, hidden while W was held, had not moved.

**Not measured:** a production build, the M2 with `pnpm e2e power` (its hidden scene is about 15 s, so it does not
reach the old idle drop), and Chrome's intensive throttling of a really hidden window (the keepalive does not use
timers, so it should not matter).
