# e2e flow `scrapers`: passed

Scrapers: they come in, a calm one is left alone, a weaker one warns and hunts, the cost of a fall, Orla’s quests.

Run 2026-12-04T13:10:31.589Z, 663 s, by `pnpm e2e scrapers` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | 1. A level 14 hero in Larkmeadow, the service on: Scrapers come in | ok | 115.3 s | calm plate of Bot Phan: violet, tag "Scrapers", "Scrapers, calm: it fights nobody for now."; no blip; Bot Phan emberwright 11, Bui Phan strider 13, Khung Xam strider 12, To Giay emberwright 15; characters.scraper is set (and its constraint); no plain wanderer ([01](01-aria-scraper-calm.jpg)) |
| 2 | 7 (first half). Sister Orla: the first quest is taken and her lesson heard | ok | 2.4 s | scrapers_first_look at its stage 1 (defeat one) ([04](04-aria-journal-first-look.jpg)) |
| 3 | 2. A calm one beside the hero: no attack for 30 s; Attack, Tab and Cleave leave it | ok | 40.6 s | 30 s beside Bot Phan (level 11): life 380 kept, no hunt event; key 1 ×4 and Tab ×3 never targeted it; 3 Cleaves beside it; its life is still full ([05](05-aria-calm-30s.jpg) [06](06-aria-cleave-beside.jpg) [07](07-aria-calm-unhurt.jpg)) |
| 4 | 3. A weaker one hunts: warning first, 7 s without a blow, then it strikes; the hero wins | ok | 71.9 s | Bui Phan (strider 13) warned; chat line and toast "You are being hunted! Pull back or stand and fight. Bui Phan <Scrapers>, a level 13 Strider, is closing in."; the warning sound ×1; blip at 23,-35 px of a disc of radius 85 (the hunter 26 m away); its plate turned strong with the mark; Tab picked it; no damage for 7.0 s, first blow seen 0.8 s after FIGHT; Bui Phan down after 15 s of key presses (32); xp 0.08 to 0.12; outline_scrap 0 to 1; quest ready ([1,0,0,0]); PK points 0 ([08](08-aria-warning.jpg) [09](09-aria-strikes.jpg) [10](10-aria-slain.jpg) [11](11-aria-loot-and-quest.jpg)) |
| 5 | 4. The hero clicks a calm one of a higher level: it fights back at once; walking away ends it | ok | 111.5 s | Muc Tau (level 16 (raised from 15 by the kit)) provoked by a left click (picks it, nothing yet) and key 1; first blow 0.0 s later, no warning; ended (ESCAPED) by running away; beside it again its plate is calm and 8 s pass with no damage ([12](12-aria-fights-back.jpg) [13](13-aria-got-away.jpg)) |
| 6 | 5. The hero falls to one: the cost of a monster’s kill, no xp lost | ok | 66.5 s | fell to Muc Tau (level 19 (raised from 16 by the kit), provoked by a left click (picks it, nothing yet) and key 1): 200 of 1000 gold left on the ground, the same as to monsters (200); no xp lost; PK points 0 ([14](14-aria-fallen.jpg)) |
| 7 | 6. In the safe ring of the waystone nobody is hunted (a Vietnamese hero on a phone) | ok | 67.5 s | 60 s with lower Scrapers carried near (30 times) and SCRAPERS_LOOK_S=12: no hunt event. Hearthmere, the safe town, is outside their zones ([15](15-bich-safe-ring.jpg)) |
| 8 | 7. Sister Orla’s two quests: turn in, the daily taken, done, turned in and taken again a day later | ok | 85.6 s | first look turned in; the daily taken, ready after 3 more kills, by their drops; turned in for 2 inkstones; not offered the same day; offered and taken again after a warp of one day ([17](17-aria-first-look-done.jpg) [18](18-aria-daily-done.jpg) [19](19-aria-daily-again.jpg)) |
| 9 | 8. Vietnamese on a phone: the warning, the blip and a Scraper’s name | ok | 24.1 s | Bui Phan (strider) warned Bichrijny; chat line and toast "Bạn đang bị đồ sát! Hãy rút lui hoặc nghênh chiến. Bui Phan <Vô Danh Hội>, Du Hiệp cấp 13, đang tới gần."; the warning sound ×1; blip at 1,6 px of a disc of radius 35 (the hunter 7 m away); plate "Vô Danh Hội", "Vô Danh Hội, đang đánh bạn." ([20](20-bich-warning-vi-phone.jpg) [21](21-bich-name-vi-phone.jpg)) |
| 10 | 9. Vietnamese on a desktop with the taunts hidden: their lines go, the warning stays | ok | 72.7 s | Khung Xam (strider) warned Cucrijny; chat line and toast "Bạn đang bị đồ sát! Hãy rút lui hoặc nghênh chiến. Khung Xam <Vô Danh Hội>, Du Hiệp cấp 12, đang tới gần."; the warning sound ×1; blip at 6,10 px of a disc of radius 85 (the hunter 7 m away); plate "Vô Danh Hội", "Vô Danh Hội, đang đánh bạn."; with the setting on, 1 line(s) of the hunter in the log ("Đứng yên, ta chỉ lật mép viền lên một chút thôi.") and none on the page, the warning shown; off again, "Hôm nay trời xám, hợp với màu của ta." is in the chat ([22](22-cuc-setting-vi.jpg) [23](23-cuc-warning-vi-desktop.jpg) [24](24-cuc-name-vi-desktop.jpg) [25](25-cuc-taunts-hidden.jpg) [26](26-cuc-taunts-shown.jpg)) |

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


Ports: web 49708, api 49705, game 49706.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| check generated files | 0.1 s |  |
| stack start-up | 8.5 s |  |
| &nbsp;&nbsp;- browser start | 0.5 s |  |
| &nbsp;&nbsp;- web dev | 0.4 s |  |
| &nbsp;&nbsp;- cargo build | 0.9 s |  |
| &nbsp;&nbsp;- containers | 1.1 s |  |
| &nbsp;&nbsp;- migrate and seed | 3.8 s |  |
| &nbsp;&nbsp;- api start | 2.6 s |  |
| &nbsp;&nbsp;- game start | 3.6 s |  |
| teardown | 0.5 s |  |
| **total** | **671.9 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| &nbsp;&nbsp;- player setup, summed over players | 9.5 s |  |
| flow | 662.6 s |  |
| **total** | **663.2 s** | |

