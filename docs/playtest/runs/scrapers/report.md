# e2e flow `scrapers`: passed

Scrapers: they come in, a calm one is left alone, a weaker one warns and hunts, the cost of a fall, Orla’s quests.

Run 2026-12-04T11:57:09.322Z, 628 s, by `pnpm e2e scrapers` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | 1. A level 14 hero in Larkmeadow, the service on: Scrapers come in | ok | 127.2 s | calm plate of Bui Phan: violet, tag "Scrapers", "Scrapers, calm: it fights nobody for now."; no blip; Bui Phan warden 12, Muc Tau warden 11, Nhat Nhoa emberwright 11, Vien Dut glossator 15; characters.scraper is set (and its constraint); no plain wanderer ([01](01-aria-scraper-calm.jpg)) |
| 2 | 7 (first half). Sister Orla: the first quest is taken and her lesson heard | ok | 2.1 s | scrapers_first_look at its stage 1 (defeat one) ([04](04-aria-journal-first-look.jpg)) |
| 3 | 2. A calm one beside the hero: no attack for 30 s; Attack, Tab and Cleave leave it | ok | 47.5 s | 30 s beside Muc Tau (level 11): life 380 kept, no hunt event; key 1 ×4 and Tab ×3 never targeted it; 4 Cleaves beside it; its life is still full ([05](05-aria-calm-30s.jpg) [06](06-aria-cleave-beside.jpg) [07](07-aria-calm-unhurt.jpg)) |
| 4 | 3. A weaker one hunts: warning first, 7 s without a blow, then it strikes; the hero wins | ok | 51.7 s | Bui Phan (warden 12) warned; chat line and toast "You are being hunted! Bui Phan <Scrapers>, a level 12 Warden, is closing in. Pull back or stand and fight."; the warning sound ×1; blip at 0,12 px of a disc of radius 85 (the hunter 7 m away); its plate turned strong with the mark; Tab picked it; no damage for 7.0 s, first blow seen 1.2 s after FIGHT; Bui Phan down after 13 s of key presses (27); xp 0.08 to 0.12; outline_scrap 0 to 2; quest ready ([1,0,0,0]); PK points 0 ([08](08-aria-warning.jpg) [09](09-aria-strikes.jpg) [10](10-aria-slain.jpg) [11](11-aria-loot-and-quest.jpg)) |
| 5 | 4. The hero clicks a calm one of a higher level: it fights back at once; walking away ends it | ok | 56.6 s | Lam Nhoa (level 16 (raised from 13 by the kit)) provoked by a left click (picks it, nothing yet) and key 1; first blow 0.8 s later, no warning; ended (ESCAPED) by the kit (a walk did not shake it off in 12 s); beside it again its plate is calm and 8 s pass with no damage ([12](12-aria-fights-back.jpg) [13](13-aria-got-away.jpg)) |
| 6 | 5. The hero falls to one: the cost of a monster’s kill, no xp lost | ok | 36.5 s | fell to Giay Cu (level 19 (raised from 16 by the kit), provoked by a left click (picks it, nothing yet) and key 1): 200 of 1000 gold left on the ground, the same as to monsters (200); no xp lost; PK points 0 ([14](14-aria-fallen.jpg)) |
| 7 | 6. In the safe ring of the waystone nobody is hunted (a Vietnamese hero on a phone) | ok | 85.7 s | 60 s with lower Scrapers carried near (30 times) and SCRAPERS_LOOK_S=12: no hunt event. Hearthmere, the safe town, is outside their zones ([15](15-bich-safe-ring.jpg)) |
| 8 | 7. Sister Orla’s two quests: turn in, the daily taken, done, turned in and taken again a day later | ok | 123.8 s | first look turned in; the daily taken, ready after 2 more kills, by their drops; turned in for 2 inkstones; not offered the same day; offered and taken again after a warp of one day ([17](17-aria-first-look-done.jpg) [18](18-aria-daily-done.jpg) [19](19-aria-daily-again.jpg)) |
| 9 | 8. Vietnamese on a phone: the warning, the blip and a Scraper’s name | ok | 18.8 s | Bui Phan (warden) warned Bichbcoba; chat line and toast "Bạn đang bị đồ sát! Bui Phan <Vô Danh Hội>, Hộ Vệ cấp 13, đang tới gần. Hãy rút lui hoặc nghênh chiến."; the warning sound ×1; blip at -0,-2 px of a disc of radius 35 (the hunter 2 m away); plate "Vô Danh Hội", "Vô Danh Hội, đang đánh bạn." ([20](20-bich-warning-vi-phone.jpg) [21](21-bich-name-vi-phone.jpg)) |
| 10 | 9. Vietnamese on a desktop with the taunts hidden: their lines go, the warning stays | ok | 77.0 s | Bui Phan (warden) warned Cucbcoba; chat line and toast "Bạn đang bị đồ sát! Bui Phan <Vô Danh Hội>, Hộ Vệ cấp 13, đang tới gần. Hãy rút lui hoặc nghênh chiến."; the warning sound ×1; blip at 14,-4 px of a disc of radius 85 (the hunter 9 m away); plate "Vô Danh Hội", "Vô Danh Hội, đang đánh bạn."; with the setting on, 2 line(s) of the hunter in the log ("Chạy đi, nét của ngươi còn ướt lắm.") and none on the page, the warning shown; off again, "Ta từng có một cái tên đẹp lắm, hình như thế." is in the chat ([22](22-cuc-setting-vi.jpg) [23](23-cuc-warning-vi-desktop.jpg) [24](24-cuc-name-vi-desktop.jpg) [25](25-cuc-taunts-hidden.jpg) [26](26-cuc-taunts-shown.jpg)) |

## Screenshots

![01-aria-scraper-calm.jpg](01-aria-scraper-calm.jpg)

![04-aria-journal-first-look.jpg](04-aria-journal-first-look.jpg)

![05-aria-calm-30s.jpg](05-aria-calm-30s.jpg)

![06-aria-cleave-beside.jpg](06-aria-cleave-beside.jpg)

![07-aria-calm-unhurt.jpg](07-aria-calm-unhurt.jpg)

![08-aria-warning.jpg](08-aria-warning.jpg)

![09-aria-strikes.jpg](09-aria-strikes.jpg)

![10-aria-slain.jpg](10-aria-slain.jpg)

![11-aria-loot-and-quest.jpg](11-aria-loot-and-quest.jpg)

![12-aria-fights-back.jpg](12-aria-fights-back.jpg)

![13-aria-got-away.jpg](13-aria-got-away.jpg)

![14-aria-fallen.jpg](14-aria-fallen.jpg)

![15-bich-safe-ring.jpg](15-bich-safe-ring.jpg)

![17-aria-first-look-done.jpg](17-aria-first-look-done.jpg)

![18-aria-daily-done.jpg](18-aria-daily-done.jpg)

![19-aria-daily-again.jpg](19-aria-daily-again.jpg)

![20-bich-warning-vi-phone.jpg](20-bich-warning-vi-phone.jpg)

![21-bich-name-vi-phone.jpg](21-bich-name-vi-phone.jpg)

![22-cuc-setting-vi.jpg](22-cuc-setting-vi.jpg)

![23-cuc-warning-vi-desktop.jpg](23-cuc-warning-vi-desktop.jpg)

![24-cuc-name-vi-desktop.jpg](24-cuc-name-vi-desktop.jpg)

![25-cuc-taunts-hidden.jpg](25-cuc-taunts-hidden.jpg)

![26-cuc-taunts-shown.jpg](26-cuc-taunts-shown.jpg)


Ports: web 64621, api 64618, game 64619.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| stack start-up | 7.5 s |  |
| &nbsp;&nbsp;- browser start | 0.4 s |  |
| &nbsp;&nbsp;- web dev | 1.1 s |  |
| &nbsp;&nbsp;- containers | 3.7 s |  |
| &nbsp;&nbsp;- migrate and seed | 3.4 s |  |
| &nbsp;&nbsp;- game start | 0.1 s |  |
| &nbsp;&nbsp;- api start | 0.3 s |  |
| teardown | 2.2 s |  |
| **total** | **637.5 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| &nbsp;&nbsp;- player setup, summed over players | 57.4 s |  |
| flow | 627.6 s |  |
| **total** | **629.8 s** | |

