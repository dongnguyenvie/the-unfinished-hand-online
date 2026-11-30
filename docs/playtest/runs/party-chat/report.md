# e2e flow `party-chat`: passed

Two accounts chat in say, form a party through an invite (the HUD party frame for one and two, desktop and phone), and chat in the party channel.

Run 2026-11-30T08:26:20.148Z, 62 s, by `pnpm e2e party-chat` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Two accounts, two heroes in hearthmere, seeing each other | ok | Ariadubcj and Bryndubcj see each other ([01](01-aria-together.jpg)) |
| 2 | A says a line in say; B receives it | ok | B has the line ([02](02-bryn-chat.jpg)) |
| 3 | A invites B to a party; B accepts | ok | A alone: "★ Party (1/5)" with the hint, 1280x720 [16,132,346,213], 1150x500 [16,132,346,176]; B's invite badge 844x390 [6,88,190,128]; accepted, party of 2 ([03](03-aria-party-one-1280x720.jpg) [04](04-aria-party-one-1150x500.jpg) [05](05-bryn-invite-badge-844x390.jpg)) |
| 4 | Both frames list the other: desktop open, phone folded to a pill and unfolded | ok | A (desktop) "★ Party (2/5)" 1280x720 [16,132,346,246], 1150x500 [16,132,346,176]; B folded 844x390 [6,88,190,128], 667x290 [6,88,190,126], 667x375 [6,88,190,128]; open 844x390 [6,88,190,171], 667x290 [6,88,190,165], 667x375 [6,88,190,171]; full HUD open 844x390 [10,146,236,229], 667x375 [10,146,236,229], folded 844x390 [10,146,112,186], 667x375 [10,146,112,186] ([06](06-aria-party-two-1280x720.jpg) [07](07-aria-party-two-1150x500.jpg) [08](08-bryn-party-two-folded-844x390.jpg) [09](09-bryn-party-two-folded-667x290.jpg) [10](10-bryn-party-two-folded-667x375.jpg) [11](11-bryn-party-two-open-844x390.jpg) [12](12-bryn-party-two-open-667x290.jpg) [13](13-bryn-party-two-open-667x375.jpg) [14](14-bryn-party-two-full-844x390.jpg) [15](15-bryn-party-two-full-667x375.jpg) [16](16-bryn-party-two-full-folded-844x390.jpg) [17](17-bryn-party-two-full-folded-667x375.jpg)) |
| 5 | A taps B's row: B is the target; a second tap opens B's Details card | ok | A targets Bryndubcj on a tap, then a card with follow, goto, whisper, kick, friend, duel, mute; B targets Ariadubcj, then a sheet with follow, goto, whisper, friend, duel, mute ([18](18-aria-tap-target.jpg) [19](19-aria-tap-card.jpg) [20](20-bryn-tap-target.jpg) [21](21-bryn-tap-card-sheet.jpg)) |
| 6 | Theo sau from the party frame: A (Chi tiết) and B (second tap) follow, then stop | ok | Aria: going, stopped by Dừng; Bryn: going, stopped by Dừng ([22](22-aria-follow-from-party-desktop.jpg) [23](23-bryn-follow-from-party-phone.jpg)) |
| 7 | A speaks in the party channel; B receives it | ok | B has the party line ([24](24-bryn-party-chat.jpg)) |
| 8 | A's 'All' tab shows the say and party lines tagged; its picker sends on Party | ok | 4 lines in All, say then party, tagged; the picker sent on Party and kept it ([25](25-aria-chat-all-desktop.jpg)) |
| 9 | B's phone: party lines show on the chat preview clear of the party frame, folded and open, at 844x390 and 667x290 | ok | folded 844x390: preview [202,229,455,294], party [6,88,190,128]; folded 667x290: preview [202,167,402,194], party [6,88,190,126]; open 844x390: preview [202,229,455,294], party [6,88,190,171]; open 667x290: preview [202,167,402,194], party [6,88,190,165] ([26](26-bryn-chat-preview-party-folded-844x390.jpg) [27](27-bryn-chat-preview-party-folded-667x290.jpg) [28](28-bryn-chat-preview-party-open-844x390.jpg) [29](29-bryn-chat-preview-party-open-667x290.jpg)) |
| 10 | B leaves through the frame's ⋯; A's frame is a party of one again without a reload | ok | B's frame gone; A alone again after 0.2 s ([30](30-bryn-self-sheet.jpg) [31](31-aria-party-one-again.jpg)) |
| 11 | A leaves; B invites A: the phone frame is a party of one (folded, unfolded, full HUD) | ok | B "★ Tổ đội 1/5": folded 844x390 [6,88,190,128], 667x290 [6,88,190,126], 667x375 [6,88,190,128]; open 844x390 [6,88,190,169], 667x290 [6,88,190,167], 667x375 [6,88,190,169]; full HUD 844x390 [10,146,236,227], 667x375 [10,146,236,227]; A has the badge ([32](32-bryn-party-one-folded-844x390.jpg) [33](33-bryn-party-one-folded-667x290.jpg) [34](34-bryn-party-one-folded-667x375.jpg) [35](35-bryn-party-one-open-844x390.jpg) [36](36-bryn-party-one-open-667x290.jpg) [37](37-bryn-party-one-open-667x375.jpg) [38](38-bryn-party-one-full-844x390.jpg) [39](39-bryn-party-one-full-667x375.jpg) [40](40-bryn-invite-list.jpg) [41](41-aria-invite-badge.jpg) [42](42-aria-invite-badge-panel.jpg)) |
| 12 | A tamer's phone in a party of three with its companion out: the chat preview stays clear of the party frame (844x390, 667x290, folded and open), then of the pet card once alone, sideways and upright (390x844, 375x667) | ok | folded 844x390: [202,281,455,346] zone/party/whisper; folded 667x290: [202,181,402,246] zone/party/whisper; open 844x390: [202,281,455,346] zone/party/whisper; open 667x290: [202,181,402,246] zone/party/whisper; pet card 844x390: [202,281,455,346] zone/party/whisper; pet card 667x290: [202,181,402,246] zone/party/whisper; upright 390x844: [238,140,384,205] zone/party/whisper; upright 375x667: [238,140,369,205] zone/party/whisper ([43](43-tamsin-chat-preview-party3-pet-folded-844x390.jpg) [44](44-tamsin-chat-preview-party3-pet-folded-667x290.jpg) [45](45-tamsin-chat-preview-party3-pet-open-844x390.jpg) [46](46-tamsin-chat-preview-party3-pet-open-667x290.jpg) [47](47-tamsin-chat-preview-party3-pet-pet-card-844x390.jpg) [48](48-tamsin-chat-preview-party3-pet-pet-card-667x290.jpg) [49](49-tamsin-chat-preview-party3-pet-upright-390x844.jpg) [50](50-tamsin-chat-preview-party3-pet-upright-375x667.jpg)) |

## Screenshots

![01-aria-together.jpg](01-aria-together.jpg)

![02-bryn-chat.jpg](02-bryn-chat.jpg)

![03-aria-party-one-1280x720.jpg](03-aria-party-one-1280x720.jpg)

![04-aria-party-one-1150x500.jpg](04-aria-party-one-1150x500.jpg)

![05-bryn-invite-badge-844x390.jpg](05-bryn-invite-badge-844x390.jpg)

![06-aria-party-two-1280x720.jpg](06-aria-party-two-1280x720.jpg)

![07-aria-party-two-1150x500.jpg](07-aria-party-two-1150x500.jpg)

![08-bryn-party-two-folded-844x390.jpg](08-bryn-party-two-folded-844x390.jpg)

![09-bryn-party-two-folded-667x290.jpg](09-bryn-party-two-folded-667x290.jpg)

![10-bryn-party-two-folded-667x375.jpg](10-bryn-party-two-folded-667x375.jpg)

![11-bryn-party-two-open-844x390.jpg](11-bryn-party-two-open-844x390.jpg)

![12-bryn-party-two-open-667x290.jpg](12-bryn-party-two-open-667x290.jpg)

![13-bryn-party-two-open-667x375.jpg](13-bryn-party-two-open-667x375.jpg)

![14-bryn-party-two-full-844x390.jpg](14-bryn-party-two-full-844x390.jpg)

![15-bryn-party-two-full-667x375.jpg](15-bryn-party-two-full-667x375.jpg)

![16-bryn-party-two-full-folded-844x390.jpg](16-bryn-party-two-full-folded-844x390.jpg)

![17-bryn-party-two-full-folded-667x375.jpg](17-bryn-party-two-full-folded-667x375.jpg)

![18-aria-tap-target.jpg](18-aria-tap-target.jpg)

![19-aria-tap-card.jpg](19-aria-tap-card.jpg)

![20-bryn-tap-target.jpg](20-bryn-tap-target.jpg)

![21-bryn-tap-card-sheet.jpg](21-bryn-tap-card-sheet.jpg)

![22-aria-follow-from-party-desktop.jpg](22-aria-follow-from-party-desktop.jpg)

![23-bryn-follow-from-party-phone.jpg](23-bryn-follow-from-party-phone.jpg)

![24-bryn-party-chat.jpg](24-bryn-party-chat.jpg)

![25-aria-chat-all-desktop.jpg](25-aria-chat-all-desktop.jpg)

![26-bryn-chat-preview-party-folded-844x390.jpg](26-bryn-chat-preview-party-folded-844x390.jpg)

![27-bryn-chat-preview-party-folded-667x290.jpg](27-bryn-chat-preview-party-folded-667x290.jpg)

![28-bryn-chat-preview-party-open-844x390.jpg](28-bryn-chat-preview-party-open-844x390.jpg)

![29-bryn-chat-preview-party-open-667x290.jpg](29-bryn-chat-preview-party-open-667x290.jpg)

![30-bryn-self-sheet.jpg](30-bryn-self-sheet.jpg)

![31-aria-party-one-again.jpg](31-aria-party-one-again.jpg)

![32-bryn-party-one-folded-844x390.jpg](32-bryn-party-one-folded-844x390.jpg)

![33-bryn-party-one-folded-667x290.jpg](33-bryn-party-one-folded-667x290.jpg)

![34-bryn-party-one-folded-667x375.jpg](34-bryn-party-one-folded-667x375.jpg)

![35-bryn-party-one-open-844x390.jpg](35-bryn-party-one-open-844x390.jpg)

![36-bryn-party-one-open-667x290.jpg](36-bryn-party-one-open-667x290.jpg)

![37-bryn-party-one-open-667x375.jpg](37-bryn-party-one-open-667x375.jpg)

![38-bryn-party-one-full-844x390.jpg](38-bryn-party-one-full-844x390.jpg)

![39-bryn-party-one-full-667x375.jpg](39-bryn-party-one-full-667x375.jpg)

![40-bryn-invite-list.jpg](40-bryn-invite-list.jpg)

![41-aria-invite-badge.jpg](41-aria-invite-badge.jpg)

![42-aria-invite-badge-panel.jpg](42-aria-invite-badge-panel.jpg)

![43-tamsin-chat-preview-party3-pet-folded-844x390.jpg](43-tamsin-chat-preview-party3-pet-folded-844x390.jpg)

![44-tamsin-chat-preview-party3-pet-folded-667x290.jpg](44-tamsin-chat-preview-party3-pet-folded-667x290.jpg)

![45-tamsin-chat-preview-party3-pet-open-844x390.jpg](45-tamsin-chat-preview-party3-pet-open-844x390.jpg)

![46-tamsin-chat-preview-party3-pet-open-667x290.jpg](46-tamsin-chat-preview-party3-pet-open-667x290.jpg)

![47-tamsin-chat-preview-party3-pet-pet-card-844x390.jpg](47-tamsin-chat-preview-party3-pet-pet-card-844x390.jpg)

![48-tamsin-chat-preview-party3-pet-pet-card-667x290.jpg](48-tamsin-chat-preview-party3-pet-pet-card-667x290.jpg)

![49-tamsin-chat-preview-party3-pet-upright-390x844.jpg](49-tamsin-chat-preview-party3-pet-upright-390x844.jpg)

![50-tamsin-chat-preview-party3-pet-upright-375x667.jpg](50-tamsin-chat-preview-party3-pet-upright-375x667.jpg)


Ports: web 60077, api 60074, game 60075.

