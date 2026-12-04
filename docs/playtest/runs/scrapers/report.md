# e2e flow `scrapers`: passed

Scrapers: they come in, a calm one is left alone, a weaker one warns and hunts, the cost of a fall, Orla’s quests.

Run 2026-12-04T13:22:16.795Z, 514 s, by `pnpm e2e scrapers` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | 1. A level 14 hero in Larkmeadow, the service on: Scrapers come in | ok | 96.3 s | calm plate of Giay Rach: violet, tag "Scrapers", "Scrapers, calm: it fights nobody for now."; no blip; Giay Rach strider 13, Mau Tro warden 12, Net Cho glossator 15, To Giay tamer 12; characters.scraper is set (and its constraint); no plain wanderer ([01](01-aria-scraper-calm.jpg)) |
| 2 | 7 (first half). Sister Orla: the first quest is taken and her lesson heard | ok | 1.9 s | scrapers_first_look at its stage 1 (defeat one) ([04](04-aria-journal-first-look.jpg)) |
| 3 | 2. A calm one beside the hero: no attack for 30 s; Attack, Tab and Cleave leave it | ok | 41.8 s | 30 s beside Mau Tro (level 12): life 380 kept, no hunt event; key 1 ×4 and Tab ×3 never targeted it; 3 Cleaves beside it; its life is still full ([05](05-aria-calm-30s.jpg) [06](06-aria-cleave-beside.jpg) [07](07-aria-calm-unhurt.jpg)) |
| 4 | 3. A weaker one hunts: warning first, 7 s without a blow, then it strikes; the hero wins | ok | 64.2 s | To Giay (tamer 12) warned; chat line and toast "You are being hunted! Pull back or stand and fight. To Giay <Scrapers>, a level 12 Tamer, is closing in."; the warning sound ×1; blip at 4,40 px of a disc of radius 85 (the hunter 25 m away); its plate turned strong with the mark; Tab picked it; no damage for 6.9 s, first blow seen 0.9 s after FIGHT; To Giay down after 14 s of key presses (29); xp 0.06 to 0.09; outline_scrap 0 to 1; quest ready ([1,0,0,0]); PK points 0 ([08](08-aria-warning.jpg) [09](09-aria-strikes.jpg) [10](10-aria-slain.jpg) [11](11-aria-loot-and-quest.jpg)) |
| 5 | 4. The hero clicks a calm one of a higher level: it fights back at once; walking away ends it | ok | 32.4 s | Mau Tro (level 16 (raised from 12 by the kit)) provoked by a left click (picks it, nothing yet) and key 1; first blow 0.0 s later, no warning; ended (ESCAPED) by running away; beside it again its plate is calm and 8 s pass with no damage ([12](12-aria-fights-back.jpg) [13](13-aria-got-away.jpg)) |
| 6 | 5. The hero falls to one: the cost of a monster’s kill, no xp lost | ok | 42.9 s | fell to Mau Tro (level 19 (raised from 16 by the kit), provoked by a left click (picks it, nothing yet) and key 1): 200 of 1000 gold left on the ground, the same as to monsters (200); no xp lost; PK points 0 ([14](14-aria-fallen.jpg)) |
| 7 | 6. In the safe ring of the waystone nobody is hunted (a Vietnamese hero on a phone) | ok | 67.6 s | 60 s with lower Scrapers carried near (15 times) and SCRAPERS_LOOK_S=12: no hunt event. Hearthmere, the safe town, is outside their zones ([15](15-bich-safe-ring.jpg)) |
| 8 | 7. Sister Orla’s two quests: turn in, the daily taken, done, turned in and taken again a day later | ok | 88.6 s | first look turned in; the daily taken, ready after 3 more kills, by their drops; turned in for 2 inkstones; not offered the same day; offered and taken again after a warp of one day ([17](17-aria-first-look-done.jpg) [18](18-aria-daily-done.jpg) [19](19-aria-daily-again.jpg)) |
| 9 | 8. Vietnamese on a phone: the warning, the blip and a Scraper’s name | ok | 16.8 s | To Giay (tamer) warned Bichipvfv; chat line and toast "Bạn đang bị đồ sát! Hãy rút lui hoặc nghênh chiến. To Giay <Vô Danh Hội>, Thuần Thú Sư cấp 12, đang tới gần."; the warning sound ×1; blip at 1,6 px of a disc of radius 35 (the hunter 7 m away); plate "Vô Danh Hội", "Vô Danh Hội, đang đánh bạn." ([20](20-bich-warning-vi-phone.jpg) [21](21-bich-name-vi-phone.jpg)) |
| 10 | 9. Vietnamese on a desktop with the taunts hidden: their lines go, the warning stays | ok | 57.0 s | To Giay (tamer) warned Cucipvfv; chat line and toast "Bạn đang bị đồ sát! Hãy rút lui hoặc nghênh chiến. To Giay <Vô Danh Hội>, Thuần Thú Sư cấp 12, đang tới gần."; the warning sound ×1; blip at -37,14 px of a disc of radius 85 (the hunter 25 m away); plate "Vô Danh Hội", "Vô Danh Hội, đang đánh bạn."; with the setting on, 2 line(s) of the hunter in the log ("Chạy nhanh thế, sợ ta thấy gì bên dưới à?") and none on the page, the warning shown; off again, "Màu sắc của lũ quái này nhạt nhẽo quá." is in the chat ([22](22-cuc-setting-vi.jpg) [23](23-cuc-warning-vi-desktop.jpg) [24](24-cuc-name-vi-desktop.jpg) [25](25-cuc-taunts-hidden.jpg) [26](26-cuc-taunts-shown.jpg)) |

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


Ports: web 54281, api 54278, game 54279.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| check generated files | 0.1 s |  |
| stack start-up | 8.4 s |  |
| &nbsp;&nbsp;- browser start | 0.5 s |  |
| &nbsp;&nbsp;- web dev | 0.4 s |  |
| &nbsp;&nbsp;- cargo build | 0.9 s |  |
| &nbsp;&nbsp;- containers | 1.2 s |  |
| &nbsp;&nbsp;- migrate and seed | 3.7 s |  |
| &nbsp;&nbsp;- api start | 2.8 s |  |
| &nbsp;&nbsp;- game start | 3.6 s |  |
| teardown | 0.6 s |  |
| **total** | **523.1 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| &nbsp;&nbsp;- player setup, summed over players | 9.5 s |  |
| flow | 513.9 s |  |
| **total** | **514.5 s** | |

