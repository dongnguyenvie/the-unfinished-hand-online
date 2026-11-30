# e2e flow `auto-walk`: passed

Auto-walk in Vietnamese: a map pin, the guide trail, the quest arrow, the tracker, a quest walked to, and one two zones away.

Run 2026-11-30T01:05:38.188Z, 390 s, by `pnpm e2e auto-walk` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A Vietnamese hero in hearthmere with a quest mark to go to | ok | zone ow:0:0; first mark "Bram" at (-4.0, -6.0) ([01](01-vy-arrival.jpg)) |
| 2 | A left click on open ground on the map drops a pin and asks what to do with it | ok | pin at (31.5, 6.5); the choice offers "Ghim bản đồ Tự đi tới đó Chỉ đường thôi Bỏ ghim" ([02](02-vy-pin-choice.jpg)) |
| 3 | "Just show the way": the dashed trail on the ground and minimap, the hero stays put | ok | 4 route points; badge "Đang chỉ đường tới điểm ghim Hủy" ([03](03-vy-guide-trail.jpg)) |
| 4 | A click on the pin on the map clears it and ends the guide | ok | pin removed, guide over ([04](04-vy-pin-cleared.jpg)) |
| 5 | "Walk there": the hero walks the route to a new pin and arrival clears it | ok | from (3.5, 6.5) to (33.0, 6.1), pin cleared ([05](05-vy-walk-badge.jpg) [06](06-vy-walk-arrived.jpg)) |
| 6 | The quest arrow is a button: a click walks towards the goal, a movement key takes over | ok | the arrow walked to "Bram"; S ended the walk ([07](07-vy-quest-arrow.jpg) [08](08-vy-arrow-walk.jpg)) |
| 7 | A tracker row walks to its quest; the badge’s cancel stops it | ok | walked from the tracker, cancelled from the badge ([09](09-vy-tracker-cancelled.jpg)) |
| 8 | A quest mark clicked on the map: the map closes and the hero walks there and arrives | ok | walked to "Bram" and stopped 2.4 m from it ([10](10-vy-map-quests.jpg) [11](11-vy-quest-arrived.jpg)) |
| 9 | A quest two zones away with a level gate on the way: the walk stops at once and names the zone and its level | ok | level 1: no step taken, toast "Ngừng tự đi: Larkmeadow: Đồng Cỏ cần cấp 10" ([12](12-vy-level-gate.jpg)) |
| 10 | At level 10 a click on the tracker row walks the hero to the first gate; the badge names the goal zone and the gates left | ok | "Bãi Diều Thếp Vàng" in ow:1:-1: 2 gates, the first into ow:0:-1; badge "Đang tự đi tới Bãi Diều Thếp Vàng Ở Larkmeadow: Cánh Đồng Diều, còn 2 cổng: qua cổng sang Larkmeadow: Đồng Cỏ Hủy" ([13](13-vy-far-badge.jpg)) |
| 11 | Through the first gate the walk goes on by itself in the next zone, towards the second gate | ok | in ow:0:-1 after 95 s, walking on to the gate into ow:1:-1; badge "Đang tự đi tới Bãi Diều Thếp Vàng Qua cổng sang Larkmeadow: Cánh Đồng Diều Hủy" ([14](14-vy-next-zone.jpg)) |
| 12 | Through the second gate it walks on to the quest goal and arrives, no key pressed | ok | arrived in ow:1:-1 at (1096, -1059) (its goal is done: no mark left); legs 95 s, 131 s, 136 s ([15](15-vy-goal-zone.jpg) [16](16-vy-far-arrived.jpg)) |
| 13 | No page errors | ok | none |

## Screenshots

![01-vy-arrival.jpg](01-vy-arrival.jpg)

![02-vy-pin-choice.jpg](02-vy-pin-choice.jpg)

![03-vy-guide-trail.jpg](03-vy-guide-trail.jpg)

![04-vy-pin-cleared.jpg](04-vy-pin-cleared.jpg)

![05-vy-walk-badge.jpg](05-vy-walk-badge.jpg)

![06-vy-walk-arrived.jpg](06-vy-walk-arrived.jpg)

![07-vy-quest-arrow.jpg](07-vy-quest-arrow.jpg)

![08-vy-arrow-walk.jpg](08-vy-arrow-walk.jpg)

![09-vy-tracker-cancelled.jpg](09-vy-tracker-cancelled.jpg)

![10-vy-map-quests.jpg](10-vy-map-quests.jpg)

![11-vy-quest-arrived.jpg](11-vy-quest-arrived.jpg)

![12-vy-level-gate.jpg](12-vy-level-gate.jpg)

![13-vy-far-badge.jpg](13-vy-far-badge.jpg)

![14-vy-next-zone.jpg](14-vy-next-zone.jpg)

![15-vy-goal-zone.jpg](15-vy-goal-zone.jpg)

![16-vy-far-arrived.jpg](16-vy-far-arrived.jpg)


Ports: web 62704, api 62701, game 62702.

