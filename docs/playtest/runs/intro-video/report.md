# e2e flow `intro-video`: passed

The intro video: a Vietnamese tour of the game, recorded from the real UI and cut with captions.

Run 2026-11-29T08:51:04.922Z, 402 s, by `pnpm e2e intro-video` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A visitor (Vietnamese, 1280x720) signs in with an e-mail code and makes an Emberwright | ok | 6 class cards; 550 frames, sound yes; hero Lamovyrw |
| 2 | The title and end cards over hearthmere at midday (HUD hidden, the camera turning) | ok | title and end recorded |
| 3 | Quest: walk to Bram, read his lines, accept, the tracker shows the next step | ok | accepted false; tracker: Cốt truyện chính Mực Còn Ướt Đi đến Bậc Thềm Atelier |
| 4 | Walk: clicks on the ground, then W and D held, at midday | ok | two clicks and two held keys |
| 5 | Map: M opens the drawn map of the zone, M closes it | ok | map shown |
| 6 | Combat: a level 30 geared hero (kit preset), monsters, the skills on keys 1 to 4 | ok | 2 skills put on keys 3 and 4 in the skill tree; 14 skill presses |
| 7 | Camera: right drag turns it, the wheel zooms, a drag up or down tilts it (real mouse) | ok | rotate, zoom, tilt |
| 8 | Party and chat: a friend joins, a party of two, say bubbles over both heroes | ok | party of 2, friend beside the hero |
| 9 | Market: the friend lists gear at the clerk; the hero walks over and opens the market | ok | 5 listings on show |
| 10 | World boss: larkmeadow, the spill basin, the Inkwell rises, a fight | ok | 13 skill presses at inkwell (inkwell) |
| 11 | Cut: the clips to the script, burned captions, mp4 + webm, poster, stills and the raw source | ok | 79.4 s, 14 segments, voice none, 14 burned captions; intro-vi.mp4 6.90 MB (H.264 614 kbps), intro-vi.webm 5.32 MB (VP9), poster 100 KB; stills still-combat.jpg, still-camera-rotate.jpg, still-market.jpg; source /Users/nolan/orca/workspaces/brushwild-online/intro-burn/.local/intro-video-source (739 MB) |

Ports: web 63980, api 63977, game 63978.

