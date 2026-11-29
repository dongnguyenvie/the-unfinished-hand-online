# Vietnamese wording review (vi-wording)

A light review of the Vietnamese text in the game and on the site, with a second reader.

## Tooling note

The `gemini` CLI is unsupported on this machine. The `agy` (Antigravity) CLI was used as the second reader instead
(`agy --mode plan -p <prompt>`, no tools). Only public strings went to it: every `vi` string of the content, the web UI and
the site, in 24 chunks, each with its English source beside it. It was asked for only the awkward, unclear, too literal,
wrong or glossary-inconsistent lines, with a better line.

## The class term

| Old | New | Where |
| --- | --- | --- |
| lớp (school class) | **hệ** (hệ nhân vật where a noun is needed) | site nav, meta, home, About, Classes page, guide, privacy, rates; web UI ladder and sheet hint; content quest summaries |

"Sáu lớp" is now "Sáu hệ nhân vật"; "Mọi lớp" is "Mọi hệ"; "Lớp nhân vật" is "Hệ nhân vật"; "người thầy cùng lớp" is "người thầy cùng hệ".
Not "nghề" or "phái" (phái means a faction, and "Môn phái" is already a game term). A school class (Life Class, Top of the Class, "lớp sơn" for a coat of paint) stays "lớp".
Also fixed: `site/text/en.ts` said "five classes" in the home steps; there are six.

## Glossary check (other odd terms)

| Old | New | Why |
| --- | --- | --- |
| Giấy Định Hình (story), Fixative | Chất Định Hình | one name for the Fixative, a substance not paper |
| Bậc Thềm Được Quét / Bậc Thềm Quét | Bậc Thềm Quét Sạch | passive "Được" read as a gift |
| "Nhấp" for tap / press | "Bấm" / "chạm" | glossary: tap = chạm, press = bấm, not nhấp |
| Bảng việc / Việc Đầu Tiên Trên Bảng | Bảng Treo Thưởng | one name for the bounty board |
| "mỗi mạng hạ" | "mỗi lần hạ gục" | kill-resource lines |
| đang Thiêu Đốt / Chậm | bị Thiêu Đốt / Bị Chậm | status wording, one pattern |
| Da Dày (twice) | Da Cứng for toughskin | two passives had the same name |
| Quản lý chợ; Người giữ kho | Thư ký chợ; Thủ kho | market clerk, stash-keeper |

The glossary (`docs/i18n-glossary.md`) records the settled wordings.

## Counts

- 414 suggestions came back from the second reader.
- About 65 were applied (about 16 percent). Most of the rest were rejected: hallucinated meanings, wrong gender or pronouns,
  made-up terms, readings that contradicted the glossary, or changes of tone (UI made longer, story flattened).
- The changes are in 79 hunks over 4 files: `content/text/vi.json`, `apps/web/src/shared/i18n/locales/vi.ts`,
  `apps/web/src/site/text/vi.ts`, `apps/web/src/site/text/story-vi.ts`. Not touched: `content/wanderers/`, the English text
  (except the one "five classes" bug), keys, placeholders and plural forms.

## Evidence

- `pnpm check` green, `pnpm --filter web build` green.
- Screenshots (a throwaway `pnpm e2e` flow on its own stack, `E2E_LOCALE=vi`, not committed):
  `hero-creation.jpg` (the create card), `character-sheet.jpg` (C: "…cho mọi hệ."), `site-home.jpg`, `site-about.jpg`,
  `site-classes.jpg` ("Sáu hệ nhân vật", nav "Các hệ"). `pnpm e2e site-shots` was not run: it rewrites the committed pictures.

## Every change, old to new

#### 1. `content/text/vi.json`
- old: `"area.hush_poser_arena.name": "Khoảng Trống Tạo Dáng",`
- new: `"area.hush_poser_arena.name": "Trảng Tạo Dáng",`

#### 2. `content/text/vi.json`
- old: `"area.swept_step.name": "Bậc Thềm Được Quét",`
- new: `"area.swept_step.name": "Bậc Thềm Quét Sạch",`

#### 3. `content/text/vi.json`
- old: `"dlg.corvin_at_pen.m210_hit": "Phải. Nó ở đó để làm gì thì là vậy. Còn vì sao nó ở đó lại là câu hỏi khác.",`
- new: `"dlg.corvin_at_pen.m210_hit": "Phải. Vì thế nó mới ở đó. Còn vì sao nó ở đó lại là câu hỏi khác.",`

#### 4. `content/text/vi.json`
- old: `"elite_affix.stonehide.desc": "Chịu ít hơn một phần ba sát thương và không thể bị đẩy lùi.",`
- new: `"elite_affix.stonehide.desc": "Giảm một phần ba sát thương phải chịu và không thể bị đẩy lùi.",`

#### 5. `content/text/vi.json`
- old: `"key_passive.ambusher.desc": "Sau khi Lộn Nhào hoặc dùng Túi Khói, 3 đòn đánh kế tiếp gây thêm 60% sát thương (×).",`
- new: `"key_passive.ambusher.desc": "Sau khi dùng Lộn Nhào hoặc Túi Khói, 3 đòn đánh kế tiếp gây thêm 60% sát thương (×).",`

#### 6. `content/text/vi.json`
- old: `"key_passive.conflagration.desc": "Kẻ địch đang Thiêu Đốt chịu thêm 20% sát thương (×) từ bạn.",`
- new: `"key_passive.conflagration.desc": "Kẻ địch bị Thiêu Đốt chịu thêm 20% sát thương (×) từ bạn.",`

#### 7. `content/text/vi.json`
- old: `"key_passive.great_beast.desc": "Một con thú duy nhất được +60% sát thương và máu, và mọi con thú có thêm 30% máu (×).",`
- new: `"key_passive.great_beast.desc": "Khi chỉ có một con thú, nó được +60% sát thương và máu; mọi con thú có thêm 30% máu (×).",`

#### 8. `content/text/vi.json`
- old: `"key_passive.venomous.desc": "Mỗi đòn trúng gây độc bằng 15% sát thương trong 4 giây, và mỗi mạng hạ cho 3 Hơi Sức.",`
- new: `"key_passive.venomous.desc": "Mỗi đòn trúng gây Trúng Độc bằng 15% sát thương trong 4 giây, và mỗi lần hạ gục tạo ra 3 Hơi Sức.",`

#### 9. `content/text/vi.json`
- old: `"key_passive.wrath.desc": "Kỹ năng Cốt Lõi gây thêm 20% sát thương (×), và mỗi mạng hạ cho 6 Ý Chí.",`
- new: `"key_passive.wrath.desc": "Kỹ năng Cốt Lõi gây thêm 20% sát thương (×), và mỗi lần hạ gục tạo ra 6 Ý Chí.",`

#### 10. `content/text/vi.json`
- old: `"look.tunic_sand.name": "Cát Nhám",`
- new: `"look.tunic_sand.name": "Giấy Nhám",`

#### 11. `content/text/vi.json`
- old: `"material.fixative.name": "Giấy Định Hình",`
- new: `"material.fixative.name": "Chất Định Hình",`

#### 12. `content/text/vi.json`
- old: `"material.gallery_brush.name": "Cây Cọ Của Bức Tranh Đặt",`
- new: `"material.gallery_brush.name": "Cọ Của Đơn Đặt Vẽ",`

#### 13. `content/text/vi.json`
- old: `"material.gilt_casket.name": "Hộp Quà Thếp Vàng",`
- new: `"material.gilt_casket.name": "Hòm Thếp Vàng",`

#### 14. `content/text/vi.json`
- old: `"monster.gloam_cantor.name": "Ca Sĩ Hoàng Hôn",`
- new: `"monster.gloam_cantor.name": "Ca Trưởng Hoàng Hôn",`

#### 15. `content/text/vi.json`
- old: `"passive.secondwind.desc": "Mỗi mạng hạ trả lại 5 Hơi Sức mỗi cấp.",`
- new: `"passive.secondwind.desc": "Mỗi lần hạ gục tạo ra 5 Hơi Sức mỗi cấp.",`

#### 16. `content/text/vi.json`
- old: `"passive.toughskin.name": "Da Dày",`
- new: `"passive.toughskin.name": "Da Cứng",`

#### 17. `content/text/vi.json`
- old: `"quest.bounty_cull.summary": "Bảng việc của Bram trả công cho việc này.",`
- new: `"quest.bounty_cull.summary": "Bảng Treo Thưởng của Bram trả công cho việc này.",`

#### 18. `content/text/vi.json`
- old: `"quest.bounty_delve.summary": "Bảng việc của Bram trả công cho việc này.",`
- new: `"quest.bounty_delve.summary": "Bảng Treo Thưởng của Bram trả công cho việc này.",`

#### 19. `content/text/vi.json`
- old: `"quest.bounty_elder.summary": "Bảng việc của Bram trả công cho việc này.",`
- new: `"quest.bounty_elder.summary": "Bảng Treo Thưởng của Bram trả công cho việc này.",`

#### 20. `content/text/vi.json`
- old: `"quest.bounty_gather.summary": "Bảng việc của Bram trả công cho việc này.",`
- new: `"quest.bounty_gather.summary": "Bảng Treo Thưởng của Bram trả công cho việc này.",`

#### 21. `content/text/vi.json`
- old: `"quest.bounty_scout.summary": "Bảng việc của Bram trả công cho việc này.",`
- new: `"quest.bounty_scout.summary": "Bảng Treo Thưởng của Bram trả công cho việc này.",`

#### 22. `content/text/vi.json`
- old: `"quest.hearthmere_brams_first_board.title": "Việc Đầu Tiên Trên Bảng",`
- new: `"quest.hearthmere_brams_first_board.title": "Bảng Treo Thưởng Đầu Tiên Của Bram",`

#### 23. `content/text/vi.json`
- old: `"quest.m1_02_swept_step.hint.dummy": "Một hình nộm tập hiện ra trên bậc thềm. Nhấp vào nó để đánh; phím 1 là kỹ năng cơ bản.",`
- new: `"quest.m1_02_swept_step.hint.dummy": "Một hình nộm tập hiện ra trên bậc thềm. Bấm vào nó để đánh; phím 1 là kỹ năng cơ bản.",`

#### 24. `content/text/vi.json`
- old: `"quest.m1_02_swept_step.hint.walk": "Bậc Thềm Được Quét là một khung cửa đứng trơ trọi giữa bãi cỏ, phía tây bắc quảng trường.",`
- new: `"quest.m1_02_swept_step.hint.walk": "Bậc Thềm Quét Sạch là một khung cửa đứng trơ trọi giữa bãi cỏ, phía tây bắc quảng trường.",`

#### 25. `content/text/vi.json`
- old: `"quest.m1_04_first_line_emberwright.summary": "Học kỹ năng đầu tiên với người thầy dạy nghề của bạn, rồi thử nó ở các bờ giậu ngoài Bãi Chung.",`
- new: `"quest.m1_04_first_line_emberwright.summary": "Học kỹ năng đầu tiên với người thầy cùng hệ với bạn, rồi thử nó ở các bờ giậu ngoài Bãi Chung.",`

#### 26. `content/text/vi.json`
- old: `"quest.m1_04_first_line_strider.summary": "Học kỹ năng đầu tiên với người thầy dạy nghề của bạn, rồi thử nó ở các bờ giậu ngoài Bãi Chung.",`
- new: `"quest.m1_04_first_line_strider.summary": "Học kỹ năng đầu tiên với người thầy cùng hệ với bạn, rồi thử nó ở các bờ giậu ngoài Bãi Chung.",`

#### 27. `content/text/vi.json`
- old: `"quest.m1_04_first_line_warden.summary": "Học kỹ năng đầu tiên với người thầy dạy nghề của bạn, rồi thử nó ở các bờ giậu ngoài Bãi Chung.",`
- new: `"quest.m1_04_first_line_warden.summary": "Học kỹ năng đầu tiên với người thầy cùng hệ với bạn, rồi thử nó ở các bờ giậu ngoài Bãi Chung.",`

#### 28. `content/text/vi.json`
- old: `"quest.m2_04_what_the_inkbound_are.hint.back": "Quay lại gặp Corvin ở Bậc Thềm Được Quét.",`
- old: `"quest.m2_04_what_the_inkbound_are.hint.listen": "Corvin chờ ở Bậc Thềm Được Quét, phía tây bắc quảng trường.",`
- new: `"quest.m2_04_what_the_inkbound_are.hint.back": "Quay lại gặp Corvin ở Bậc Thềm Quét Sạch.",`
- new: `"quest.m2_04_what_the_inkbound_are.hint.listen": "Corvin chờ ở Bậc Thềm Quét Sạch, phía tây bắc quảng trường.",`

#### 29. `content/text/vi.json`
- old: `"quest.m2_06_plumb_tracing.hint.trace": "Đồ lại đường rãnh cạnh Bậc Thềm Được Quét, phía tây bắc quảng trường, rồi ba khung cửa ma ngay phía bắc giữa quảng trường.",`
- new: `"quest.m2_06_plumb_tracing.hint.trace": "Đồ lại đường rãnh cạnh Bậc Thềm Quét Sạch, phía tây bắc quảng trường, rồi ba khung cửa ma ngay phía bắc giữa quảng trường.",`

#### 30. `content/text/vi.json`
- old: `"quest.m2_07_into_the_cellar.summary": "Phong ấn đã vỡ. Hãy đi xuống quá cầu thang đỏ, vào những căn phòng còn cổ hơn cả Atelier.",`
- new: `"quest.m2_07_into_the_cellar.summary": "Phong ấn đã vỡ. Hãy đi xuống qua cầu thang đỏ, vào những căn phòng còn cổ hơn cả Atelier.",`

#### 31. `content/text/vi.json`
- old: `"quest.scraper_sweep.summary": "Bảo vệ khoảng trống khi bọn Cạo Giấy tràn qua.",`
- new: `"quest.scraper_sweep.summary": "Bảo vệ bãi đất trống khi bọn Cạo Giấy tràn qua.",`

#### 32. `content/text/vi.json`
- old: `"skill.deepfreeze.desc": "Làm cả thế giới quanh bạn ngừng lại: mọi thứ trong {radius} bước chịu {coef} sát thương vũ khí và bị đóng băng {freeze} giây.",`
- new: `"skill.deepfreeze.desc": "Làm cả thế giới quanh bạn ngừng lại: mọi thứ trong {radius} bước chịu {coef} sát thương vũ khí và bị Đóng Băng {freeze} giây.",`

#### 33. `content/text/vi.json`
- old: `"skill.firestorm.desc": "Quấn lửa quanh mình trong {duration} giây: mọi thứ trong {radius} bước chịu {coef} sát thương vũ khí hai lần mỗi giây và bốc cháy.",`
- new: `"skill.firestorm.desc": "Quấn lửa quanh mình trong {duration} giây: mọi thứ trong {radius} bước chịu {coef} sát thương vũ khí hai lần mỗi giây và bị Thiêu Đốt.",`

#### 34. `content/text/vi.json`
- old: `"skill.flurry.upgrade.0.desc": "Mỗi nhát gây độc bằng 25% sát thương trong 4 giây.",`
- new: `"skill.flurry.upgrade.0.desc": "Mỗi nhát gây Trúng Độc bằng 25% sát thương trong 4 giây.",`

#### 35. `content/text/vi.json`
- old: `"skill.frostward.desc": "Một vòng sương giá: kẻ địch trong {radius} bước chịu {coef} sát thương vũ khí và bị đóng băng {freeze} giây, còn bạn nhận lá chắn bằng {barrierPct} máu.",`
- new: `"skill.frostward.desc": "Một vòng sương giá: kẻ địch trong {radius} bước chịu {coef} sát thương vũ khí và bị Đóng Băng {freeze} giây, còn bạn nhận lá chắn bằng {barrierPct} máu.",`

#### 36. `content/text/vi.json`
- old: `"skill.grapple.upgrade.1.name": "Đáp Nặng",`
- new: `"skill.grapple.upgrade.1.name": "Tiếp Đất Nặng",`

#### 37. `content/text/vi.json`
- old: `"skill.heel.upgrade.1.desc": "Lá chắn mạnh hơn 15% máu của chúng.",`
- new: `"skill.heel.upgrade.1.desc": "Lá chắn dày thêm 15% máu của chúng.",`

#### 38. `content/text/vi.json`
- old: `"skill.inkfall.desc": "Gọi một khối mực cháy: sau một thoáng nó rơi xuống gây {coef} sát thương vũ khí và để mặt đất bốc cháy.",`
- new: `"skill.inkfall.desc": "Gọi một vết mực cháy: sau một thoáng nó rơi xuống gây {coef} sát thương vũ khí và để mặt đất bốc cháy.",`

#### 39. `content/text/vi.json`
- old: `"skill.inkfall.upgrade.0.desc": "Ba khối nhỏ hơn, mỗi khối 55% sát thương.",`
- new: `"skill.inkfall.upgrade.0.desc": "Ba vết mực nhỏ hơn, mỗi vết 55% sát thương.",`

#### 40. `content/text/vi.json`
- old: `"skill.inkflick.upgrade.1.desc": "Kẻ trúng đòn bị Làm Chậm.",`
- new: `"skill.inkflick.upgrade.1.desc": "Kẻ trúng đòn Bị Chậm.",`

#### 41. `content/text/vi.json`
- old: `"skill.laststand.desc": "Trụ vững đôi chân. Trong {duration} giây bạn gây thêm 50% sát thương (×) và chịu ít hơn 30%.",`
- new: `"skill.laststand.desc": "Trụ vững đôi chân. Trong {duration} giây bạn gây thêm 50% sát thương (×) và chịu ít hơn 30% sát thương.",`

#### 42. `content/text/vi.json`
- old: `"skill.shadowfang.upgrade.1.desc": "Gây thêm 40% lên kẻ địch bị Choáng, Đóng Băng hoặc Làm Chậm.",`
- new: `"skill.shadowfang.upgrade.1.desc": "Gây thêm 40% lên kẻ địch bị Choáng, Đóng Băng hoặc Bị Chậm.",`

#### 43. `content/text/vi.json`
- old: `"spot.lintmoth_the_thaw.name": "Mọt Mùa Tan",`
- new: `"spot.lintmoth_the_thaw.name": "Bướm Đêm Mùa Tan",`

#### 44. `apps/web/src/shared/i18n/locales/vi.ts`
- old: `'title.tagline': 'Thế giới mở vẽ bằng bút mực và bút chì màu',`
- new: `'title.tagline': 'Thế giới mở vẽ bằng bút mực và bút chì',`

#### 45. `apps/web/src/shared/i18n/locales/vi.ts`
- old: `'world.canvas': 'Thế giới của The Unfinished Hand, vẽ bằng bút mực và bút chì màu',`
- new: `'world.canvas': 'Thế giới của The Unfinished Hand, vẽ bằng bút mực và bút chì',`

#### 46. `apps/web/src/shared/i18n/locales/vi.ts`
- old: `'npc.title.stash': 'Người giữ kho',`
- new: `'npc.title.stash': 'Thủ kho',`

#### 47. `apps/web/src/shared/i18n/locales/vi.ts`
- old: `'Số khung hình tối đa mỗi giây. Ít hơn thì máy mát hơn và pin lâu hơn. Menu và bản đồ vẽ ở 30.',`
- new: `'Số khung hình tối đa mỗi giây. Đặt thấp hơn thì máy mát hơn và pin lâu hơn. Menu và bản đồ vẽ ở 30.',`

#### 48. `apps/web/src/shared/i18n/locales/vi.ts`
- old: `'map.role.clerk': 'Quản lý chợ',`
- new: `'map.role.clerk': 'Thư ký chợ',`

#### 49. `apps/web/src/shared/i18n/locales/vi.ts`
- old: `'mmo.market.refused.bound': 'Không thể bán vật phẩm đã gắn kết.',`
- new: `'mmo.market.refused.bound': 'Không thể bán vật phẩm đã gắn với bạn.',`

#### 50. `apps/web/src/shared/i18n/locales/vi.ts`
- old: `'endgame.tier.hint': 'Bạn đổi bậc thế giới tại tượng bậc, trong thị trấn.',`
- new: `'endgame.tier.hint': 'Bạn đổi bậc thế giới tại bức tượng trong thị trấn.',`

#### 51. `apps/web/src/shared/i18n/locales/vi.ts`
- old: `'endgame.ladder.class': 'Lớp nhân vật',`
- old: `'endgame.ladder.allClasses': 'Mọi lớp',`
- old: `'endgame.ladder.loading': 'Đang đọc bảng xếp hạng…',`
- new: `'endgame.ladder.class': 'Hệ nhân vật',`
- new: `'endgame.ladder.allClasses': 'Mọi hệ',`
- new: `'endgame.ladder.loading': 'Đang tải bảng xếp hạng…',`

#### 52. `apps/web/src/shared/i18n/locales/vi.ts`
- old: `'Kéo trên chỗ đất trống, hoặc kéo bằng hai ngón, để xoay góc nhìn; chụm hai ngón để phóng to, thu nhỏ.',`
- new: `'Kéo trên chỗ đất trống, hoặc kéo bằng hai ngón, để xoay góc nhìn; chụm hai ngón để thu phóng.',`

#### 53. `apps/web/src/shared/i18n/locales/vi.ts`
- old: `'skills.locked.exclusive': 'Bạn đã chọn {name}.',`
- new: `'skills.locked.exclusive': 'Bạn đã chọn {name} thay vào đó.',`

#### 54. `apps/web/src/shared/i18n/locales/vi.ts`
- old: `'sheet.hint.vigor': 'Máu và hồi máu, cho mọi lớp.',`
- new: `'sheet.hint.vigor': 'Máu và hồi máu, cho mọi hệ.',`

#### 55. `apps/web/src/site/text/vi.ts`
- old: `classes: 'Các lớp',`
- new: `classes: 'Các hệ',`

#### 56. `apps/web/src/site/text/vi.ts`
- old: `'Game nhập vai hành động trực tuyến miễn phí, vẽ bằng bút mực và bút chì. Sáu lớp nhân vật, một thế giới chung, hầm ngục, vết nứt, chế độ PK và một truyện cổ tích u tối. Chơi trên trình duyệt, không cần tải.',`
- new: `'Game nhập vai hành động trực tuyến miễn phí, vẽ bằng bút mực và bút chì. Sáu hệ nhân vật, một thế giới chung, hầm ngục, vết nứt, chế độ PK và một truyện cổ tích u tối. Chơi trên trình duyệt, không cần tải.',`

#### 57. `apps/web/src/site/text/vi.ts`
- old: `title: 'Sáu lớp nhân vật: Hộ Vệ, Hỏa Sư, Du Hiệp, Thuần Thú Sư, Chú Giải Sư, Cyborg',`
- new: `title: 'Sáu hệ nhân vật: Hộ Vệ, Hỏa Sư, Du Hiệp, Thuần Thú Sư, Chú Giải Sư, Cyborg',`

#### 58. `apps/web/src/site/text/vi.ts`
- old: `'Mọi lớp nhân vật của The Unfinished Hand: vai trò, tài nguyên, vũ khí và kỹ năng tiêu biểu, vẽ đúng như trong game.',`
- new: `'Mọi hệ nhân vật của The Unfinished Hand: vai trò, tài nguyên, vũ khí và kỹ năng tiêu biểu, vẽ đúng như trong game.',`

#### 59. `apps/web/src/site/text/vi.ts`
- old: `body: 'Chọn một máy chủ, rồi vẽ một nhân vật từ năm lớp. Nhân vật của bạn được lưu trên máy chủ.',`
- new: `body: 'Chọn một máy chủ, rồi vẽ một nhân vật thuộc một trong sáu hệ. Nhân vật của bạn được lưu trên máy chủ.',`

#### 60. `apps/web/src/site/text/vi.ts`
- old: `title: 'Sáu lớp nhân vật',`
- new: `title: 'Sáu hệ nhân vật',`

#### 61. `apps/web/src/site/text/vi.ts`
- old: `classes: 'Sáu lớp nhân vật, cách họ chiến đấu và những gì họ mang theo.',`
- new: `classes: 'Sáu hệ nhân vật, cách họ chiến đấu và những gì họ mang theo.',`

#### 62. `apps/web/src/site/text/vi.ts`
- old: `title: 'Sáu lớp nhân vật',`
- old: `body: 'Hộ Vệ, Hỏa Sư và Du Hiệp, thêm ba lớp của riêng chúng tôi: Thuần Thú Sư dẫn một bầy thú vẽ nguệch ngoạc, Chú Giải Sư viết thẳng lên thế giới, và Cyborg, kẻ lẽ ra không nên có mặt ở đây.',`
- new: `title: 'Sáu hệ nhân vật',`
- new: `body: 'Hộ Vệ, Hỏa Sư và Du Hiệp, thêm ba hệ của riêng chúng tôi: Thuần Thú Sư dẫn một bầy thú vẽ nguệch ngoạc, Chú Giải Sư viết thẳng lên thế giới, và Cyborg, kẻ lẽ ra không nên có mặt ở đây.',`

#### 63. `apps/web/src/site/text/vi.ts`
- old: `'Xin chào, mình là Dong Nguyen, một lập trình viên. Đồng hành cùng mình là biệt đội trợ lý AI gồm Claude, Gemini, Codex và vài phụ tá khác. Từ server MMO bằng Rust, chia zone, netcode, hệ thống class, cốt truyện đến trang web này đều do cả nhóm cùng xoay xở.',`
- new: `'Xin chào, mình là Dong Nguyen, một lập trình viên. Đồng hành cùng mình là biệt đội trợ lý AI gồm Claude, Gemini, Codex và vài phụ tá khác. Từ server MMO bằng Rust, chia zone, netcode, thiết kế hệ nhân vật, cốt truyện đến trang web này đều do cả nhóm cùng xoay xở.',`

#### 64. `apps/web/src/site/text/vi.ts`
- old: `title: 'Sáu lớp nhân vật',`
- old: `lead: 'Mỗi nhân vật thuộc một trong sáu lớp. Mỗi lớp có tài nguyên, vũ khí riêng và khoảng hai mươi lăm kỹ năng trên cây kỹ năng, trong đó bốn kỹ năng được gắn lên phím.',`
- new: `title: 'Sáu hệ nhân vật',`
- new: `lead: 'Mỗi nhân vật thuộc một trong sáu hệ. Mỗi hệ có tài nguyên, vũ khí riêng và khoảng hai mươi lăm kỹ năng trên cây kỹ năng, trong đó bốn kỹ năng được gắn lên phím.',`

#### 65. `apps/web/src/site/text/vi.ts`
- old: `'Mỗi lớp tích một loại tài nguyên riêng rồi dùng nó cho kỹ năng: Ý Chí, Tập Trung, Hơi Sức, Gắn Kết, Mực Ướt hoặc Tính Lực. Kỹ năng Cơ Bản tạo ra tài nguyên, kỹ năng Cốt Lõi tiêu nó.',`
- new: `'Mỗi hệ tích một loại tài nguyên riêng rồi dùng nó cho kỹ năng: Ý Chí, Tập Trung, Hơi Sức, Gắn Kết, Mực Ướt hoặc Tính Lực. Kỹ năng Cơ Bản tạo ra tài nguyên, kỹ năng Cốt Lõi tiêu nó.',`

#### 66. `apps/web/src/site/text/vi.ts`
- old: `'Hầm ngục là những hầm mộ và hang động, cuối đường có trùm. Từ bậc thế giới Ác Mộng, quái tinh anh và trùm rơi chìa khóa, thêm sức mạnh cho quái trong hầm và đồ tốt hơn ở cuối.',`
- new: `'Hầm ngục là những hầm mộ và hang động, cuối đường có trùm. Từ bậc thế giới Ác Mộng, quái tinh anh và trùm rơi chìa khóa giúp quái trong hầm mạnh hơn và đồ rơi ở cuối tốt hơn.',`

#### 67. `apps/web/src/site/text/vi.ts`
- old: `'Đổi bậc thế giới ở tượng bậc trong thị trấn. Bậc càng cao quái càng mạnh và phần thưởng càng hậu: *Phiêu Lưu*, rồi *Lão Luyện* sau một nhiệm vụ cốt truyện, *Ác Mộng* ở cấp 70 với đồ Thánh, và *Khổ Hình* ở cấp 99 với đồ Tổ truyền.',`
- new: `'Đổi bậc thế giới ở bức tượng trong thị trấn. Bậc càng cao quái càng mạnh và phần thưởng càng hậu: *Phiêu Lưu*, rồi *Lão Luyện* sau một nhiệm vụ cốt truyện, *Ác Mộng* ở cấp 70 với đồ Thánh, và *Khổ Hình* ở cấp 99 với đồ Tổ truyền.',`

#### 68. `apps/web/src/site/text/vi.ts`
- old: `'Bảng Treo Thưởng và dân làng có việc hằng ngày và hằng tuần. Sự kiện thế giới diễn ra theo giờ ngoài thế giới mở, như Mực Tràn ở Larkmeadow vài giờ một lần, Nghiên Mực trỗi dậy cũng ở đó, hay Buổi Treo Tranh ở Đầm Liễu vào Chủ nhật. Một tấm biển báo trước khi trùm thế giới xuất hiện.',`
- new: `'Bảng Treo Thưởng và dân làng có việc hằng ngày và hằng tuần. Sự kiện thế giới diễn ra định kỳ ngoài thế giới mở, như Mực Tràn ở Larkmeadow vài giờ một lần, Nghiên Mực trỗi dậy cũng ở đó, hay Buổi Treo Tranh ở Đầm Liễu vào Chủ nhật. Một tấm biển báo trước khi trùm thế giới xuất hiện.',`

#### 69. `apps/web/src/site/text/vi.ts`
- old: `'Mỗi cấp nâng thêm {pct}% chỉ số cho món đồ, tối đa +{max}. Khi món đồ đã đạt +{drop}, nâng cấp thất bại sẽ làm nó tụt một cấp; dùng {ward} thì món đồ giữ nguyên cấp.',`
- new: `'Mỗi cấp nâng tăng thêm {pct}% chỉ số của món đồ, tối đa +{max}. Khi món đồ đã đạt +{drop}, nâng cấp thất bại sẽ làm nó tụt một cấp; dùng {ward} thì món đồ giữ nguyên cấp.',`

#### 70. `apps/web/src/site/text/vi.ts`
- old: `smartLoot: 'Rơi đồ thông minh: {pct}% trang bị rơi ra được làm cho chính lớp nhân vật của bạn.',`
- new: `smartLoot: 'Rơi đồ thông minh: {pct}% trang bị rơi ra được làm cho chính hệ nhân vật của bạn.',`

#### 71. `apps/web/src/site/text/vi.ts`
- old: `browserIntro: 'Mỗi mục nằm đó cho đến khi bị ghi đè hoặc bạn xóa dữ liệu của trang này trong trình duyệt.',`
- new: `browserIntro: 'Mỗi mục được giữ cho đến khi bị thay thế hoặc bạn xóa dữ liệu của trang này trong trình duyệt.',`

#### 72. `apps/web/src/site/text/vi.ts`
- old: `hints: 'Những gợi ý mà mỗi nhân vật đã cất đi.',`
- new: `hints: 'Những gợi ý mà mỗi nhân vật đã tắt.',`

#### 73. `apps/web/src/site/text/vi.ts`
- old: `'Khi bạn chơi, những người chơi khác đã đăng nhập cùng máy chủ thấy nhân vật của bạn trong danh sách trực tuyến: tên, cấp, lớp, vùng và tổ đội hay bang hội. Vị trí nhân vật chỉ hiện với người chơi cùng vùng, những người vốn đã thấy bạn ở đó. Máy chủ chỉ giữ danh sách này trong bộ nhớ vài giây.',`
- new: `'Khi bạn chơi, những người chơi khác đã đăng nhập cùng máy chủ thấy nhân vật của bạn trong danh sách trực tuyến: tên, cấp, hệ, vùng và tổ đội hay bang hội. Vị trí nhân vật chỉ hiện với người chơi cùng vùng, những người vốn đã thấy bạn ở đó. Máy chủ chỉ giữ danh sách này trong bộ nhớ vài giây.',`

#### 74. `apps/web/src/site/text/vi.ts`
- old: `'Một vòng giới thiệu ngắn, không có lời đọc, phụ đề tiếng Việt nằm ngay trong hình: đăng nhập, sáu lớp nhân vật, chiến đấu, bản đồ, nhiệm vụ, tổ đội, chợ, boss thế giới và cuối cùng là cách xoay, phóng to và đổi góc nhìn camera.',`
- new: `'Một vòng giới thiệu ngắn, không có lời đọc, phụ đề tiếng Việt nằm ngay trong hình: đăng nhập, sáu hệ nhân vật, chiến đấu, bản đồ, nhiệm vụ, tổ đội, chợ, boss thế giới và cuối cùng là cách xoay, phóng to và đổi góc nhìn camera.',`

#### 75. `apps/web/src/site/text/story-vi.ts`
- old: `'Trước lễ phân viện, ba vị thầy cô đứng đầu các Studio thử thách đôi tay cùng niềm tin của bạn. Lúc chạng vạng bên dấu niêm phong cửa hầm, Thầy Aubrey Gall nghiêm khắc của Studio Sepia—người từng mất mẹ vì một Vết Loang và luôn tâm niệm *"Thứ gì đã đi mực thì phải giữ nguyên mực"*—giao bạn canh gác ngôi trường trước những vong hồn bên dưới. Dưới mái nhà nơi Gác Đồ Nét, Thầy Tobiah Plumb hiếu kỳ của Studio Graphite—người rao giảng *"Mọi đường nét đều có thể chồng lên nét khác"*—đưa giấy da dê sai bạn đi đồ lại rãnh hằn nơi khung cửa quét sạch. Ngoài quảng trường, Cô Ione Whiting trẻ trung táo bạo của Studio Chalk—với phương châm *"Xóa đi và vẽ lại cho đẹp hơn"*—đưa cho bạn chiếc giẻ để chà sạch vết ố mực rồi dựng lên đó một chiếc ghế dài mới thật vững chãi.',`
- new: `'Trước lễ phân viện, ba vị thầy cô đứng đầu các Studio thử thách đôi tay cùng niềm tin của bạn. Lúc chạng vạng bên dấu niêm phong cửa hầm, Thầy Aubrey Gall nghiêm khắc của Studio Sepia—người từng mất mẹ vì một Vết Loang và luôn tâm niệm *"Thứ gì đã vẽ bằng mực thì phải giữ nguyên như thế"*—giao bạn canh gác ngôi trường trước những vong hồn bên dưới. Dưới mái nhà nơi Gác Đồ Nét, Thầy Tobiah Plumb hiếu kỳ của Studio Graphite—người rao giảng *"Mọi đường nét đều có thể chồng lên nét khác"*—đưa giấy da dê sai bạn đi đồ lại rãnh hằn nơi khung cửa quét sạch. Ngoài quảng trường, Cô Ione Whiting trẻ trung táo bạo của Studio Chalk—với phương châm *"Xóa đi và vẽ lại cho đẹp hơn"*—đưa cho bạn chiếc giẻ để chà sạch vết ố mực rồi dựng lên đó một chiếc ghế dài mới thật vững chãi.',`

#### 76. `apps/web/src/site/text/story-vi.ts`
- old: `'Những bóng hình xám ngoét, cao gầy khẳng khiu đứng chực sẵn với đôi bàn tay dẹt mỏng như dao trộn màu: bọn Cạo Giấy của Mẹ Rasp, đang lùng sục cho một triều đình say ngủ. Chúng đã ghim cậu học trò Du Hiệp nhút nhát Pip Marrow vào một thân cây. Bạn lao vút vào; ngay cạnh bạn, Linnet vốn chẳng biết sợ là gì bỗng chết trân như hóa đá. Một mình bạn đánh bật những lưỡi dao thì thào sắc lạnh ấy cho tới khi một tên Cạo Giấy móc ngón tay dẹt xuống dưới đường viền của Pip rồi lật lên hệt như lật mép một trang giấy. Bên dưới là một người đàn ông Bản Thảo Đầu mang sắc nâu đất đang chớp mắt ngơ ngác. *"Không phải cậu ấy,"* tên Cạo Giấy rít lên sột soạt như sắt cào mặt đá phiến, buông vạt giấy rơi xuống lại—để mặc Pip sống sót, tay ôm chặt mảng xám trên vai sẽ chẳng bao giờ lên màu trở lại.',`
- new: `'Những bóng hình xám ngoét, cao gầy khẳng khiu đứng chực sẵn với đôi bàn tay dẹt mỏng như dao trộn màu: bọn Cạo Giấy của Mẹ Rasp, đang lùng sục một triều đình say ngủ. Chúng đã ghim cậu học trò Du Hiệp nhút nhát Pip Marrow vào một thân cây. Bạn lao vút vào; ngay cạnh bạn, Linnet vốn chẳng biết sợ là gì bỗng chết trân như hóa đá. Một mình bạn đánh bật những lưỡi dao thì thào sắc lạnh ấy cho tới khi một tên Cạo Giấy móc ngón tay dẹt xuống dưới đường viền của Pip rồi lật lên hệt như lật mép một trang giấy. Bên dưới là một người đàn ông Bản Thảo Đầu mang sắc nâu đất đang chớp mắt ngơ ngác. *"Không phải cậu ấy,"* tên Cạo Giấy rít lên sột soạt như sắt cào mặt đá phiến, buông vạt giấy rơi xuống lại—để mặc Pip sống sót, tay ôm chặt mảng xám trên vai sẽ chẳng bao giờ lên màu trở lại.',`

#### 77. `apps/web/src/site/text/story-vi.ts`
- old: `'Băng qua Bờ Bãi lộng gió của Saltreach, mỗi ngày hai bận biển lại rút xa để lộ con đường ma của Aldo: hàng dấu chân một thiếu niên rảo bước thẳng xuống dưới làn sóng—đi kèm bên cạnh là những dấu chân loạng choạng của một bé gái nhỏ hơn, đôi bàn tay nguệch ngoạc dang rộng giữ thăng bằng gần một dải ruy băng vùi trong cát mà chỉ đôi mắt tinh tường của Du Hiệp mới nhận ra. Qua khỏi Gullhaven—nơi Khu Triển Lãm mở các bảng chợ và cô thợ rèn Tamsin trò chuyện với sắt thép như dỗ dành chú ngựa hay hoảng sợ, truyền dạy cách Tô lại bằng Muội Than và Mực Ngũ Bội, Khảm màu Chu Sa hay Lam Thẫm khắc bằng Mũi Dao Khắc, cùng Giấy Định Hình của Odette để giữ cho nét vẽ lỡ trượt khỏi dỗi hờn—khi con nước ròng chạm đáy sẽ phơi lộ Bãi Đá Thủy Triều, và thị trấn Brinewick rỏ nước trồi lên, sắc phấn đỏ năm nào đã bạc thành hồng nhạt vì muối biển.',`
- new: `'Băng qua Bờ Bãi lộng gió của Saltreach, mỗi ngày hai bận biển lại rút xa để lộ con đường ma của Aldo: hàng dấu chân một thiếu niên rảo bước thẳng xuống dưới làn sóng—đi kèm bên cạnh là những dấu chân loạng choạng của một bé gái nhỏ hơn, đôi bàn tay nguệch ngoạc dang rộng giữ thăng bằng gần một dải ruy băng vùi trong cát mà chỉ đôi mắt tinh tường của Du Hiệp mới nhận ra. Qua khỏi Gullhaven—nơi Khu Triển Lãm mở các bảng chợ và cô thợ rèn Tamsin trò chuyện với sắt thép như dỗ dành chú ngựa hay hoảng sợ, truyền dạy cách Tô lại bằng Muội Than và Mực Ngũ Bội, Khảm màu Chu Sa hay Lam Thẫm khắc bằng Mũi Dao Khắc, cùng Chất Định Hình của Odette để giữ cho nét vẽ lỡ trượt khỏi dỗi hờn—khi con nước ròng chạm đáy sẽ phơi lộ Bãi Đá Thủy Triều, và thị trấn Brinewick rỏ nước trồi lên, sắc phấn đỏ năm nào đã bạc thành hồng nhạt vì muối biển.',`

#### 78. `apps/web/src/site/text/story-vi.ts`
- old: `'Giờ đây phải đeo găng để giấu đi đôi bàn tay đang mờ mỏng dần, Odette trao cho bạn công thức cổ pha chế Giấy Định Hình, thứ thuốc phun giữ cho bức vẽ bám chặt vào mặt giấy. Các vị thảo dược làm ra nó chỉ mọc giữa lớp tuyết dày của vùng Deepfir: Cải Sương Muối, Ngải Băng Giá và Cỏ Lệ Hob. Trước khi bạn lên đường xuôi về phương bắc, bà khẽ dặn thêm một lời cảnh báo: người ta đồn rằng trên miền tuyết ấy có một xưởng vẽ, và bạn tuyệt đối không được bước vào đó một mình.',`
- new: `'Giờ đây phải đeo găng để giấu đi đôi bàn tay đang mờ mỏng dần, Odette trao cho bạn công thức cổ pha chế Chất Định Hình, thứ thuốc phun giữ cho bức vẽ bám chặt vào mặt giấy. Các vị thảo dược làm ra nó chỉ mọc giữa lớp tuyết dày của vùng Deepfir: Cải Sương Muối, Ngải Băng Giá và Cỏ Lệ Hob. Trước khi bạn lên đường xuôi về phương bắc, bà khẽ dặn thêm một lời cảnh báo: người ta đồn rằng trên miền tuyết ấy có một xưởng vẽ, và bạn tuyệt đối không được bước vào đó một mình.',`

#### 79. `apps/web/src/site/text/story-vi.ts`
- old: `'Rồi Ysolde trồi lên từ nếp gấp giữa bóng chiều chạng vạng. Cuối cùng cũng nhìn thấy bạn đứng cạnh Bàn Tay, nàng thì thào *"Aldo,"* với cả một trăm mùa đông chất chứa trong giọng nói, giữa lúc bọn Cạo Giấy của nàng áp sát toan lật cậu ra khỏi hình hài bạn. Rồi nàng nhìn thấy Grisaille—*"Chào con yêu"*—và vụ đánh cắp ký ức của Đá Bọt vỡ tan tành: nàng nhớ lại viên đá, nhớ Aldo bị cạo đầu tiên, nhớ cảnh hoang tàn trắng xóa. Nàng phát ra một âm thanh chẳng thành lời—và ngay sau lưng nàng, xé toạc nếp gấp, khối Đá Bọt nghiến rền trồi lên, khổng lồ bằng cả quả đồi, mang đúng hình dáng bàn tay phẫn nộ của chính nàng.',`
- new: `'Rồi Ysolde trồi lên từ nếp gấp giữa bóng chiều chạng vạng. Cuối cùng cũng nhìn thấy bạn đứng cạnh Bàn Tay, nàng thì thào *"Aldo,"* với cả một trăm mùa đông chất chứa trong giọng nói, giữa lúc bọn Cạo Giấy của nàng áp sát toan nhấc cậu ra khỏi hình hài bạn. Rồi nàng nhìn thấy Grisaille—*"Chào con yêu"*—và vụ đánh cắp ký ức của Đá Bọt vỡ tan tành: nàng nhớ lại viên đá, nhớ Aldo bị cạo đầu tiên, nhớ cảnh hoang tàn trắng xóa. Nàng phát ra một âm thanh chẳng thành lời—và ngay sau lưng nàng, xé toạc nếp gấp, khối Đá Bọt nghiến rền trồi lên, khổng lồ bằng cả quả đồi, mang đúng hình dáng bàn tay phẫn nộ của chính nàng.',`
