# e2e flow `online-panel`: passed

The online list is one line a hero on a desktop (1280x720, 1150x500) and wraps inside its sheet on a phone; the chat tabs are one row; the phone chat has a Send button.

Run 2026-11-30T04:49:55.043Z, 24 s, by `pnpm e2e online-panel` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Three Vietnamese heroes in Hearthmere: A on a desktop, B and K online | ok | Nolanbehwv, KhachQuaDuongbeh, ProTapSubehwv |
| 2 | Desktop 1280x720: every online row is one line, the chat tabs are one row | ok | panel 445,270,1181,450; 2 rows of one line; 6 chat tabs on 1 row, 330 of 330 px (input 330 px) ([01](01-nolan-online-1280x720.jpg)) |
| 3 | Desktop 1150x500: every online row is one line, the chat tabs are one row | ok | panel 380,160,1116,340; 2 rows of one line; 6 chat tabs on 1 row, 330 of 330 px (input 330 px) ([02](02-nolan-online-1150x500.jpg)) |
| 4 | Phone 844x390 and 667x375: the online sheet, rows wrapped inside it | ok | 844x390: 1 line(s), 1 line(s), 1 line(s); 667x375: 1 line(s), 1 line(s), 1 line(s) ([03](03-phone-online-844x390.jpg) [04](04-phone-online-667x375.jpg)) |
| 5 | Phone chat: the Send button sends, empties the field and keeps the focus | ok | sent by the button, the desktop got it; field emptied, focus kept; 844x390: Send 64x40, field 348 px; 667x375: Send 64x40, field 348 px; 844x190: Send 64x40, field 348 px; 667x180: Send 64x40, field 348 px ([05](05-phone-chat-typed.jpg) [06](06-phone-chat-sent.jpg) [07](07-phone-chat-send-844x390.jpg) [08](08-phone-chat-send-667x375.jpg) [09](09-phone-chat-send-844x190.jpg) [10](10-phone-chat-send-667x180.jpg)) |

## Screenshots

![01-nolan-online-1280x720.jpg](01-nolan-online-1280x720.jpg)

![02-nolan-online-1150x500.jpg](02-nolan-online-1150x500.jpg)

![03-phone-online-844x390.jpg](03-phone-online-844x390.jpg)

![04-phone-online-667x375.jpg](04-phone-online-667x375.jpg)

![05-phone-chat-typed.jpg](05-phone-chat-typed.jpg)

![06-phone-chat-sent.jpg](06-phone-chat-sent.jpg)

![07-phone-chat-send-844x390.jpg](07-phone-chat-send-844x390.jpg)

![08-phone-chat-send-667x375.jpg](08-phone-chat-send-667x375.jpg)

![09-phone-chat-send-844x190.jpg](09-phone-chat-send-844x190.jpg)

![10-phone-chat-send-667x180.jpg](10-phone-chat-send-667x180.jpg)


Ports: web 55998, api 55995, game 55996.

