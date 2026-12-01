# e2e flow `release`: passed

A release in progress: the notice with its countdown, the reload, the entry tried again, the loop guard.

Run 2026-12-01T09:19:44.267Z, 28 s, by `pnpm e2e release` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | The node answers its versions, never cached | ok | content 098b7fe423aa1330, zone fingerprint 6b2aaa6db0e2a5a5; web build mx4hk3u9 |
| 2 | Versions match and the socket drops: the usual reconnect, no notice | ok | reconnected by itself, no release notice ([01](01-rel-matched-reconnected.jpg)) |
| 3 | The node is on other content: the notice and its countdown over the hero list | ok | Máy chủ đang phát hành bản mớiTrò chơi sẽ tự tiếp tục. Còn khoảng 4:57, đây chỉ là ước tính. ([02](02-rel-notice.jpg)) |
| 4 | The node switches: the entry is tried again and the notice goes | ok | back in the zone after the next poll ([03](03-rel-retried.jpg)) |
| 5 | The web serves the node version: "Có bản mới", one reload | ok | the page reloaded once ([04](04-rel-reloading.jpg)) |
| 6 | Reloaded, the web still names that build: no second reload, Retry shown | ok | Lâu hơn dự kiếnBản mới chưa sẵn sàng ở cả hai phía.Thử lại ([05](05-rel-held-back.jpg)) |

## Screenshots

![01-rel-matched-reconnected.jpg](01-rel-matched-reconnected.jpg)

![02-rel-notice.jpg](02-rel-notice.jpg)

![03-rel-retried.jpg](03-rel-retried.jpg)

![04-rel-reloading.jpg](04-rel-reloading.jpg)

![05-rel-held-back.jpg](05-rel-held-back.jpg)


Ports: web 59112, api 59109, game 59110.

