# Vietnamese glossary

One name per thing, in `content/text/vi.json` and `apps/web/src/shared/i18n/locales/vi.ts` alike. Add a term here
when you add it to the game. When a line in either file disagrees with this page, one of them is a bug.

## Voice

- Game terms lean on the vocabulary of Vietnamese online wuxia games (Võ Lâm Truyền Kỳ): short Hán-Việt names for
  classes, ranks, PK states and item grades (Hộ Vệ, Hỏa Sư, Cừu sát, hồng danh, môn phái, lão đại).
- Story prose and dialogue are plain, spoken Vietnamese. Do not force Hán-Việt into them, and do not translate word
  for word: write the sentence a Vietnamese speaker would say.
- Interface text is short. A button is a verb (Trang bị, Tháo, Phân giải); a refusal says what is wrong, then what
  to do.
- Address the player as "bạn". Story characters keep the forms of address the dialogue already uses for each one.

## Spelling

- Text is Unicode NFC.
- In an open syllable ending in oa, oe or uy, the tone mark goes on the first vowel: hóa, khóa, xóa, họa, hủy,
  tùy (not hoá, khoá, xoá, hoạ, huỷ, tuỳ).
- "tỉ lệ", not "tỷ lệ".
- Item names put the noun first: Áo Choàng Studio Chalk, Nón Thợ Đồ Nét. `affix.*.adj` and `rare.*` are name parts
  that follow the noun.

## Proper names

Names of people and places in the story stay as designed, surnames included: Hearthmere, Larkmeadow, Hoarwood,
Odette, Ysolde, Corvin, Grisaille, Mother Rasp (Mẹ Rasp), Eskil Deckle, Hobb Wick, Juniper Sail, Maud Wash,
Perpetua Stipple, Fenwick Burnisher, Isolde Vellum, Mags Ferrule, Ottilie Gesso. The Atelier and the Studios
(Studio Chalk, Studio Graphite, Studio Sepia) stay too. Region names before the colon in a zone name stay in English
(`Roseheath: Đồi Tầm Xuân`).

Translate titles, jobs and epithets around a name: Hiệp Sĩ Brannoc (Sir), Thầy / Cô (Master, by the character's gender: Whiting, Wenna Coale
are Cô), Sứ Giả Corvin, Chủ Quán Marl, Hiền Giả Alder, Cai Ngục Mottram, Thư Lại Mottram, Pim Lem Nhem.
Names of places that are ordinary words are translated (see the world table).

## Classes and resources

| English   | Vietnamese    | Resource          |
| --------- | ------------- | ----------------- |
| Warden    | Hộ Vệ         | Resolve: Ý Chí    |
| Emberwright | Hỏa Sư      | Heat: Nhiệt Lượng |
| Strider   | Du Hiệp       | Breath: Hơi Sức   |
| Tamer     | Thuần Thú Sư  | Rapport: Gắn Kết  |
| Glossator | Chú Giải Sư   | Wet Ink: Mực Ướt  |
| Cyborg    | Cyborg        | Compute: Tính Lực |

Throttle (the Compute rule): Hạ Xung.

Branch (class branch): nhánh. Trunk: thân. The Warden's: Bức Tường (The Wall), Sổ Nợ (Debt Ledger), Lời Thề Lửa Tàn (Cinder Oath). The Glossator's: Lính Phác Thảo (Sketch-Guard), Bút Đỏ (Red-Pen), Trang Trắng (Blank Page). A correction: lỗi sửa (Cut: Cắt, Red: Đỏ, Ring: Khoanh).

Class: hệ (hệ nhân vật where the sentence needs a noun: "Sáu hệ nhân vật", "Mọi hệ"). Not "lớp", which reads as
a school class, and not "nghề" or "phái": nghề is also a craft ("Nghề Phấn"), and môn phái is the house. A class
teacher: người thầy cùng hệ.

Other settled wordings: Market clerk: thư ký chợ. Stash-keeper: thủ kho. Fixative: Chất Định Hình. The Swept Step
(area and quest): Bậc Thềm Quét Sạch. Kill-resource lines: "mỗi lần hạ gục tạo ra N Hơi Sức". A bounty board is
Bảng Treo Thưởng everywhere, also when Bram's board is meant. A school class (Life Class, Top of the Class) stays
lớp.

## Attributes and stats

`stat.*.name` in the content file is the list; these are the ones that other lines repeat.

| English                       | Vietnamese                                      |
| ----------------------------- | ----------------------------------------------- |
| Might / Grace / Vigor / Mind  | Sức Mạnh / Uyển Chuyển / Sinh Lực / Trí Tuệ     |
| Health, Life                  | máu ("Sinh Lực" is only the attribute Vigor)    |
| Health regeneration           | hồi máu mỗi giây                                |
| Armor / Block / Dodge         | giáp / đỡ đòn / né tránh                        |
| Critical chance / damage      | tỉ lệ chí mạng / sát thương chí mạng            |
| Weapon damage                 | sát thương vũ khí                               |
| Attack speed / Move speed     | tốc độ đánh / tốc độ di chuyển                  |
| Cooldown; "N seconds shorter" | hồi chiêu; "Hồi chiêu ngắn hơn N giây"          |
| Cooldowns recover N% faster   | Tốc độ hồi chiêu tăng N%                        |
| Resistance                    | kháng                                           |
| Thorns                        | phản đòn                                        |
| Damage taken                  | sát thương phải chịu                            |
| Gold found / Finer finds      | tìm vàng / tìm đồ hiếm                          |
| A skill "Gives" a resource    | Tạo ra ("Hồi" is only cooldown and healing)     |
| Experience (xp)               | kinh nghiệm (EXP in a floating number)          |
| Level / skill rank            | cấp (character level) / bậc (skill rank: `bậc {rank}/{max}`, `bậc cao nhất`) |
| Injured (below 35% health)    | bị thương                                       |
| Close / Distant               | ở gần / ở xa                                    |
| Gold (the currency, "glint")  | vàng                                            |

## Statuses and combat

Capitalize a status name where a line means the status.

| English                 | Vietnamese                          |
| ----------------------- | ----------------------------------- |
| Stun / Freeze / Slow    | Choáng / Đóng Băng / Bị Chậm        |
| Chill, Chilled          | Nhiễm Lạnh                          |
| Burn / Bleed / Poison   | Thiêu Đốt / Chảy Máu / Trúng Độc    |
| Vulnerable              | Sơ Hở                               |
| Opening (the Needle's)  | Lộ Điểm Yếu                         |
| Barrier                 | lá chắn                             |
| Ambush                  | Phục Kích                           |
| Haste                   | Thần Tốc                            |
| Unstoppable             | Không Thể Cản                       |
| Taunt, Taunted          | Khiêu Khích, bị Khiêu Khích         |
| Debt (the Warden's count) | Nợ, viết hoa: "ghi 1 Nợ", "thu hết Nợ" |
| debtor                  | con nợ, kẻ đang mang Nợ             |
| Dose (the Strider's Poison count) | liều Độc, viết thường: "ghi 1 liều Độc", "kích nổ mọi liều" |
| cord (Trip Cord)        | dây, viết thường (Dây Vấp là tên kỹ năng) |
| Bramble (the Strider's branch) | Bụi Gai                        |
| Opening (a foe open to the Strider, Needle) | Lộ Điểm Yếu (not Sơ Hở, which is Vulnerable) |
| brace (Keep the Door)   | thủ thế                             |
| fire line               | đường lửa                           |
| wave (of a fire swing)  | sóng lửa                            |
| Called to Arms          | Hào Khí                             |
| War Drum                | Trống Trận                          |
| Free respec             | hoàn điểm miễn phí                  |
| Heat / Overheat         | Nhiệt Lượng / Quá Nhiệt             |
| Vent (Heat)             | xả (Nhiệt Lượng)                    |
| Vent (the skill)        | Xả Nhiệt                            |
| Steady                  | Vững Tay                            |
| Mark, Marked            | Đánh Dấu, Bị Đánh Dấu (the mark itself: Dấu) |
| Quarry                  | con mồi                             |
| Longdraw (the skill)    | Căng Dây                            |
| Swap places             | đổi chỗ                             |
| Evade                   | Né Tránh                            |
| Stacks, "stacking N times" | tầng, "tối đa N tầng"            |
| Root, Rooted            | Trói chân, Bị Trói Chân             |
| Word (a glyph)          | Chữ                                 |
| Word of Night / Fire / Iron / Binding | Chữ Đêm / Chữ Lửa / Chữ Sắt / Chữ Trói |
| Blot                    | Vết Nhòe                            |
| Annotated               | Được Chú Thích                      |
| Sketch soldier          | lính phác thảo (draft: lính nháp)   |
| Drying (Wet Ink)        | Khô Mực                             |
| Crowd control           | khống chế                           |
| Elite / Boss / Elder    | tinh anh / trùm / lão đại           |
| Nemesis                 | túc địch (title case: Túc Địch)     |
| Companions              | bầy thú (a single one: thú)         |
| Pet orders: Attack / Guard / Heel | Tấn công / Phòng thủ / Gọi về |
| Whipcrack (the skill)   | Roi Vang                            |
| Pounce (the skill)      | Vồ Mồi                              |
| Bound (the skill)       | Phóng Cùng Bầy                      |
| Pointed                 | Bị Chỉ Điểm                         |
| Blinded                 | Bị Lóa Mắt                          |
| Tandem                  | Hợp Kích                            |
| Sketch (the one button) | Phác Họa                            |
| Fan Out (the skill)     | Tản Ra                              |
| fanned out / closed in  | tản ra (đang tản) / dồn mục tiêu (đang dồn) |
| the pack's one life     | chung một mạng                      |
| Great Beast             | Đại Thú                             |

Class branches ([design](content/class-branches.md)): Nhánh (branch), Thân chung (trunk), nhánh chính / nhánh phụ (main /
second branch). A skill group is "nhóm", never "nhánh". The branches' names are in that page.

Skill groups: Cơ Bản (Basic), Cốt Lõi (Core), Phòng Thủ (Defensive), Cơ Động (Mobility), Tinh Thông (Mastery),
Tuyệt Kỹ (Ultimate). Elements (always lowercase mid-sentence): vật lý, lửa, băng, sét, độc, bóng tối.

## Items

| English                                             | Vietnamese                                           |
| --------------------------------------------------- | ---------------------------------------------------- |
| Rarity: Common / Magic / Rare / Legendary / Unique  | Thường / Phép thuật / Hiếm / Huyền thoại / Độc nhất  |
| Quality: Sacred / Ancestral                         | Thánh / Tổ truyền                                    |
| Tier: Rough / Fine / Masterwork / Starforged / Inkbound | Thô / Tinh Xảo / Kiệt Tác / Đúc Từ Sao / Mực Ám  |
| Amulet / Ring / Robe / Cloak                        | Dây Chuyền / Nhẫn / Trường Bào / Áo Choàng           |
| Gem / Remove gem                                    | ngọc / Tháo ngọc                                     |
| Gem sizes: Grain / Flake / Chip / Pan / Cake        | Hạt / Vảy / Mảnh / Khay / Bánh                       |
| Socket (noun / verb)                                | ổ khảm / khảm                                        |
| Equip / Take off / Worn                             | Trang bị / Tháo / Đang trang bị                      |
| Mount / Riding / out of combat                      | thú cưỡi / Đang cưỡi thú / khi không giao chiến      |
| Salvage / Re-ink                                    | Phân giải / Tô lại                                   |
| Aspect / Imprint / Commonplace Book                 | dấu ấn / Khắc / Sổ Chép Tay                          |
| Affix                                               | thuộc tính                                           |

## PK and social

| English                                         | Vietnamese                                                  |
| ----------------------------------------------- | ----------------------------------------------------------- |
| Modes: Peace / Party / Guild / Faction / Free-kill | Luyện công / Tổ đội / Bang hội / Môn phái / Đồ sát       |
| Vendetta                                        | Cừu sát                                                     |
| Names: orange / red / dark red                  | Gây hấn / Hồng danh / Tội đồ                                |
| Outlaw, red name (a person)                     | kẻ hồng danh                                                |
| Duel                                            | tỉ thí                                                      |
| Party / Guild                                   | tổ đội / bang hội                                           |
| Party & Guild (HUD button & panel)              | Tổ đội & Bang (not "Giao tiếp", which hides party/guild)    |
| Party leader                                    | đội trưởng                                                  |
| House (the player's allegiance, in the interface) | môn phái; the three themselves are Studio Chalk, ...      |
| House reputation                                | danh vọng môn phái                                          |
| Market, list for sale / take off sale           | chợ, đăng bán / hủy đăng bán                                |
| Friends / Add friend / friend request           | bạn bè / Kết bạn / lời mời kết bạn                          |

## World

| English                       | Vietnamese                                        |
| ----------------------------- | ------------------------------------------------- |
| Wayfarer                      | Lữ Khách                                          |
| Spill / Blot                  | Vết Loang / Vết Mực                               |
| Blot Thief                    | Kẻ Trộm Vết Mực                                   |
| Ink flood / Ink drops / Ink chest | Mực Tràn / Giọt Mực / Rương Mực               |
| Golden hour                   | Giờ Vàng                                          |
| Inkbound                      | Mực Ám                                            |
| Erased                        | Người Bị Tẩy Xóa                                  |
| Scrapers                      | Vô Danh Hội (một người: người Vô Danh Hội)        |
| The Pumice                    | Đá Bọt                                            |
| Waystone (attune)             | Đá Dẫn Đường (kích hoạt)                          |
| Bounty, Warden's board        | treo thưởng, Bảng Treo Thưởng                     |
| Dungeon / Den / Shrine        | Hầm Ngục / Hang Ổ / Đền Thờ                       |
| Duel ground                   | Sân Tỉ Thí                                        |
| Rift / Keystone / Rift key    | vết nứt / ấn khóa / Chìa Khóa Vết Nứt             |
| Rift obelisk / Guardian       | trụ đá vết nứt / vệ thần                          |
| World tiers                   | Phiêu Lưu / Lão Luyện / Ác Mộng / Khổ Hình        |
| The Commons / The Slate Yard  | Bãi Chung / Sân Đá Phiến                          |
| The Tracing Loft; a Tracer    | Gác Đồ Nét; Thợ Đồ Nét                            |
| The Overdraw (area) / Overdraw (key trait) | Vùng Vẽ Đè / Vẽ Quá Tay              |
| Heat writing                  | Chữ Hơ Lửa                                        |
| The Gutter                    | Rãnh Gáy Sách                                     |

## Interface

| English                      | Vietnamese                                       |
| ---------------------------- | ------------------------------------------------ |
| Menu / Settings              | Menu / Cài đặt                                   |
| Hero style: New / Classic    | Kiểu vẽ nhân vật: Mới / Cổ điển                  |
| Player menu (right click)    | Menu người chơi (bấm chuột phải; nhấn giữ trên cảm ứng) |
| Character / Inventory        | Nhân vật / Túi đồ (hero = nhân vật, not "anh hùng") |
| Skill tree / Journal / Map   | Cây kỹ năng / Nhật ký / Bản đồ                   |
| The Register                 | Sổ Điểm Danh (tab: Điểm danh)                    |
| Collection / Achievements    | Bộ sưu tập / Thành tựu                           |
| Met / Known / Mastered (a monster) | Đã gặp / Đã quen / Nằm lòng                |
| Quest: main / side           | nhiệm vụ: Cốt truyện chính / Nhiệm vụ phụ        |
| Delete / Cancel              | Xóa / Hủy                                        |
| Chat / Mute (chat)           | chat / chặn chat (not "tắt tiếng", which is audio) |
| Mailbox / Boon               | hộp thư (not "hòm thư") / phước lành             |
| Absorbed (a barrier takes a hit) | Chặn                                         |
| Connection lost / Reconnect / Reload | Mất kết nối / Kết nối lại / Tải lại      |
| Auto-walk / Show the way     | tự đi / chỉ đường                                |
| Throw out (an item) / pick up | quăng ra đất / nhặt                     |
| Map pin / Drop a pin / Remove the pin | ghim / cắm ghim / bỏ ghim               |
| Gate (between zones)         | cổng                                             |
| Online (heroes online) / Go to / Follow | trực tuyến (người chơi trực tuyến) / Đi tới / Theo sau |
| Tap (a place, a person) / press (a button) | chạm / bấm (not nhấp)              |
| Stick (touch) / Next target  | cần điều khiển / Mục tiêu kế                     |
| Pinch (to zoom) / two-finger drag | chụm hai ngón / kéo bằng hai ngón           |
| Turn your phone sideways     | Xoay ngang điện thoại                            |
| Rotation lock / Auto-rotate  | Khóa xoay màn hình / Tự động xoay                |
| Install (the game) / Add to Home Screen / Share | Cài vào máy / Thêm vào Màn hình chính (iOS: Thêm vào MH chính) / Chia sẻ |
| Install (Chrome's button) / Open in Safari / Open in Chrome | Cài đặt / Mở bằng Safari / Mở bằng Chrome |

## Account

| English                          | Vietnamese                         |
| -------------------------------- | ---------------------------------- |
| Account                          | tài khoản                          |
| Sign in / Sign out               | Đăng nhập / Đăng xuất              |
| Create account (sign up)         | Tạo tài khoản (đăng ký)            |
| Username                         | tên đăng nhập                      |
| Password / Forgot password       | mật khẩu / Quên mật khẩu           |
| Code (one-time, mailed)          | mã xác thực (short: mã)            |
| Recover the account              | khôi phục tài khoản                |
| Email                            | email (not "thư điện tử")          |
