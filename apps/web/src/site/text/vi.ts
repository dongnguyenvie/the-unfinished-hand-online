// The site's Vietnamese text (docs/i18n-glossary.md): the same shape as en.ts, which the type checker enforces.
import type { SiteText } from './en.ts';

export const vi: SiteText = {
  langName: 'Tiếng Việt',
  langSwitch: 'English',
  langSwitchLabel: 'Read in English',
  skip: 'Bỏ qua, đến nội dung',
  menu: 'Menu',
  nav: {
    home: 'Trang chủ',
    about: 'Giới thiệu',
    story: 'Cốt truyện',
    classes: 'Các hệ',
    guide: 'Cách chơi',
    rates: 'Tỉ lệ chế tạo',
    privacy: 'Quyền riêng tư và cookie',
    play: 'Chơi ngay',
  },
  meta: {
    siteName: 'The Unfinished Hand',
    home: {
      title: 'The Unfinished Hand: bản demo game nhập vai vẽ bút chì mã nguồn mở',
      description:
        'Bản demo chạy thử của dự án mã nguồn mở (MIT): game nhập vai hành động vẽ bằng bút mực và bút chì trên trình duyệt, mở để thử nghiệm và nhận góp ý. Không thu phí, không quảng cáo.',
    },
    about: {
      title: 'Giới thiệu The Unfinished Hand (bản demo mã nguồn mở)',
      description:
        'Cách dự án mã nguồn mở (MIT) này được dựng trên nét vẽ Brushwild của kevintngo (MIT), với máy chủ nhiều người chơi viết bằng Rust, khu vực, bang hội, chợ và cốt truyện, đang chạy thử để lấy góp ý.',
    },
    story: {
      title: 'Cốt truyện: truyện cổ tích u tối trong mười một chương',
      description:
        'Phần cốt truyện của bản demo mã nguồn mở The Unfinished Hand: một thế giới vẽ đè lên thế giới cũ đã bị tẩy xóa, Mực Ám, Đá Bọt và người Lữ Khách đi vẽ rộng trang giấy.',
    },
    classes: {
      title: 'Sáu hệ nhân vật: Hộ Vệ, Hỏa Sư, Du Hiệp, Thuần Thú Sư, Chú Giải Sư, Cyborg',
      description:
        'Mọi hệ nhân vật trong bản demo mã nguồn mở The Unfinished Hand: vai trò, tài nguyên, vũ khí và kỹ năng tiêu biểu, vẽ đúng như trong bản chạy thử.',
    },
    guide: {
      title: 'Cách chơi bản demo: điều khiển, chiến đấu, nhiệm vụ, PK, chợ và vết nứt',
      description:
        'Hướng dẫn bản chạy thử The Unfinished Hand: điều khiển, chiến đấu, nhật ký, tổ đội và chat, chế độ PK và hồng danh, chợ và thư, chế tạo, hầm ngục, vết nứt, sự kiện và mùa giải.',
    },
    rates: {
      title: 'Tỉ lệ chế tạo và nâng cấp (dữ liệu bản demo)',
      description:
        'Mọi tỉ lệ nâng cấp, ổ khảm và ngọc, chi phí khắc ấn và đổi thuộc tính, tỉ lệ rơi đồ theo độ hiếm và công thức chế tạo của The Unfinished Hand, lấy thẳng từ dữ liệu bản demo mã nguồn mở.',
    },
    privacy: {
      title: 'Quyền riêng tư và cookie (bản chạy thử)',
      description:
        'Bản demo chạy thử mã nguồn mở này lưu gì trong trình duyệt và trên máy chủ thử nghiệm, và để làm gì. Không quảng cáo, không script phân tích, không cookie theo dõi.',
    },
  },
  footer: {
    credit:
      'Bên thứ ba: nét vẽ bút chì, bộ tạo thế giới và các sinh vật dựa trên {link}, một dự án riêng của kevintngo (giấy phép MIT). Xin cảm ơn.',
    creditLink: 'Brushwild (procedural-rpg)',
    hobby:
      'Đây là bản demo chạy thử của một dự án mã nguồn mở (MIT), mở ra để thử nghiệm và nhận góp ý qua GitHub Issues hoặc group Facebook. Không thu phí, không cửa hàng, không quảng cáo; nhân vật và dữ liệu có thể bị xóa làm lại bất cứ lúc nào, và bản thử nghiệm có thể tạm dừng hoặc thay đổi không báo trước.',
    notices: 'Ghi công bên thứ ba',
    source: 'Mã nguồn trên GitHub (MIT)',
    community: 'Group Facebook',
    top: 'Lên đầu trang',
  },
  home: {
    kicker: 'Bản demo mã nguồn mở (MIT) · Dùng để thử nghiệm & góp ý',
    tagline:
      'Dự án nhập vai hành động vẽ bút chì, chia sẻ mã nguồn mở để thử nghiệm và nhận góp ý. Thế giới vẽ trên giấy đè lên nét cũ bị tẩy đi—mời bạn vào chạy thử và góp ý.',
    play: 'Chơi ngay',
    playNote:
      'Bản chạy thử trên trình duyệt, không cần tải. Không thu phí, không cửa hàng, không quảng cáo. Nhân vật và dữ liệu có thể bị xóa làm lại bất cứ lúc nào, và trang có thể tạm ngưng hoặc đổi mà không báo trước. Rất mong nhận góp ý qua GitHub Issues hoặc group Facebook.',
    sourceLink: 'Mã nguồn mở: toàn bộ code trên GitHub, trang này chỉ là bản demo',
    phoneLink: 'Chơi được trên điện thoại: thêm vào Màn hình chính',
    phone: {
      title: 'Chơi trên điện thoại',
      lead: 'Game chạy ngay trên trình duyệt của điện thoại, với nút bấm và cần điều khiển dành cho ngón tay. Thêm game vào Màn hình chính là game mở toàn màn hình như một ứng dụng, không còn thanh trình duyệt: không cần cửa hàng ứng dụng, không cần tải.',
      ios: 'iPhone và iPad (Safari)',
      iosNote:
        'Chỉ Safari mới thêm được vào Màn hình chính. Nếu đang mở trong trình duyệt của Zalo hay Facebook, hãy chọn “Mở bằng Safari” trước.',
      android: 'Android (Chrome)',
      androidNote: 'Chrome có thể tự hiện nút Cài đặt: chạm vào là xong. Nếu không, dùng menu của Chrome.',
      after: 'Trong game, các bước này luôn có lại trong phần Cài đặt trên điện thoại.',
    },
    readStory: 'Đọc cốt truyện',
    community: {
      text: 'Gặp lỗi, có góp ý hay muốn tìm người test cùng?',
      link: 'Tham gia group Facebook của người chơi',
    },
    stepsTitle: 'Bắt đầu trong ba bước',
    steps: [
      {
        title: 'Đăng nhập',
        body: 'Bấm Chơi ngay rồi đăng nhập bằng mã dùng một lần gửi qua email, hoặc đặt mật khẩu nếu bạn thích.',
      },
      {
        title: 'Chọn máy chủ và nhân vật',
        body: 'Chọn một máy chủ thử nghiệm, rồi vẽ một nhân vật thuộc một trong sáu hệ. Nhân vật lưu trên máy chủ thử nghiệm và có thể bị xóa khi cập nhật.',
      },
      {
        title: 'Bước vào bức vẽ',
        body: 'Bạn tỉnh dậy giữa quảng trường Hearthmere. Hãy tìm dấu “!” trên đầu dân làng và bấm vào họ để nói chuyện.',
      },
    ],
    featuresTitle: 'Trên trang giấy có gì',
    features: [
      {
        title: 'Một thế giới chung',
        body: 'Thị trấn, đường sá, đầm lầy và đồng tuyết vẽ bằng bút chì, cùng những người chơi khác đi bên cạnh bạn.',
      },
      {
        title: 'Sáu hệ nhân vật',
        body: 'Khiên và thép, lửa và băng, cung và dao, một bầy thú vẽ nguệch ngoạc, thứ mực viết thẳng lên thế giới.',
      },
      {
        title: 'Đánh cùng nhau, hoặc đánh nhau',
        body: 'Tổ đội năm người, bang hội, ba môn phái của học viện và các chế độ PK với hồng danh và tội đồ.',
      },
      {
        title: 'Chinh phục không hồi kết',
        body: 'Hầm ngục ở mọi cánh cửa, vết nứt ấn khóa và vết nứt tuần có bảng xếp hạng, Mực Tràn, Túc Địch, trùm thế giới, bốn bậc thế giới và các mùa giải.',
      },
    ],
    moreTitle: 'Đọc thêm',
    more: {
      story: 'Mười một chương truyện cổ tích u tối, từ nét vẽ đầu tiên đến nếp gấp cuối cùng.',
      classes: 'Sáu hệ nhân vật, cách họ chiến đấu và những gì họ mang theo.',
      guide: 'Điều khiển, nhiệm vụ, PK, chợ, chế tạo và vết nứt.',
      rates: 'Mọi tỉ lệ nâng cấp và rơi đồ, lấy thẳng từ dữ liệu game.',
    },
  },
  about: {
    title: 'Giới thiệu bản demo',
    lead: 'The Unfinished Hand là dự án sở thích mã nguồn mở (MIT)—một bản demo nhập vai hành động vẽ bút chì đưa lên mạng để thử nghiệm và nhận góp ý.',
    creditTitle: 'Dựng trên Brushwild (bên thứ ba)',
    credit: [
      'Nét vẽ của game này vốn không phải của chúng tôi. Nó đến từ {link}, game nhập vai hành động trên trình duyệt của kevintngo: cách vẽ bút chì trên giấy, nét gạch bóng và viền mực, thế giới tạo tự động, địa hình, các sinh vật cùng những luật chiến đấu và rơi đồ đầu tiên. Dự án chia sẻ theo giấy phép MIT, và chúng tôi giữ lời ghi công trong mọi tệp đã lấy và trong phần ghi công bên thứ ba.',
      'Brushwild là game một người chơi, vẽ cả một thế giới lên trang giấy. Chúng tôi mê nó, và muốn được đi khắp thế giới ấy cùng người khác.',
    ],
    builtTitle: 'Những gì chúng tôi làm thêm',
    built: [
      {
        title: 'Máy chủ nhiều người chơi viết bằng Rust',
        body: 'Luật chơi chạy trên máy chủ, viết bằng Rust, 20 nhịp mỗi giây. Cùng bộ luật ấy được dịch sang WebAssembly cho trình duyệt, đoán trước bước đi của bạn để game phản hồi tức thì.',
      },
      {
        title: 'Khu vực và phó bản',
        body: 'Thế giới chia thành nhiều khu vực, mỗi khu do một phòng riêng chạy, đông người thì mở thêm kênh. Hầm ngục, vết nứt và hang trùm là phó bản riêng cho bạn và tổ đội.',
      },
      {
        title: 'Chế độ PK',
        body: 'Luyện công, Tổ đội, Bang hội, Môn phái và Đồ sát, cùng Cừu sát, kẻ gây hấn, hồng danh và tội đồ, theo tinh thần những game kiếm hiệp trực tuyến kinh điển.',
      },
      {
        title: 'Bang hội và môn phái',
        body: 'Tổ đội năm người, bang hội có chức vị, và ba môn phái của học viện: Studio Chalk, Studio Graphite và Studio Sepia, có điểm môn phái và cúp môn phái.',
      },
      {
        title: 'Chợ và thư',
        body: 'Mỗi máy chủ một chợ, có phí đăng bán và thuế bán hàng, và thư đưa mọi món bán được, tiền hoàn lại và phần thưởng đến tận tay nhân vật của bạn.',
      },
      {
        title: 'Mùa giải',
        body: 'Máy chủ mùa giải nơi ai cũng bắt đầu từ cấp 1, hành trình mùa giải với danh hiệu, bảng xếp hạng, và gộp về máy chủ Vĩnh Hằng khi mùa giải kết thúc.',
      },
      {
        title: 'Vết nứt và bậc thế giới',
        body: 'Vết nứt ấn khóa tính giờ lên tới cấp 150, vết nứt tuần cố định cùng bảng xếp hạng, và bốn bậc thế giới từ Phiêu Lưu đến Khổ Hình.',
      },
      {
        title: 'Sáu hệ nhân vật',
        body: 'Hộ Vệ, Hỏa Sư và Du Hiệp, thêm ba hệ của riêng chúng tôi: Thuần Thú Sư dẫn một bầy thú vẽ nguệch ngoạc, Chú Giải Sư viết thẳng lên thế giới, và Cyborg, kẻ lẽ ra không nên có mặt ở đây.',
      },
      {
        title: 'Cốt truyện Pentimento',
        body: 'Một câu chuyện dài nhiều chương, có nhiệm vụ, đoạn phim, Bảng Treo Thưởng và những lựa chọn, về một thế giới vẽ đè lên thế giới cũ. *Pentimento* là chữ của giới họa sĩ: nét cũ hiện lên xuyên qua lớp sơn mới.',
      },
      {
        title: 'Bộ công cụ gỡ lỗi',
        body: 'Một bộ công cụ kiểm thử điều khiển game thật trong trình duyệt không giao diện, chơi trọn từng luồng từ đầu đến cuối, và đã chụp những bức ảnh trên trang này. Nó không bao giờ có mặt trong bản chạy thử.',
      },
    ],
    hobbyTitle: 'Bản chạy thử, không phải dịch vụ thương mại',
    hobby: [
      'Đây là bản demo của một dự án làm cho vui vào những buổi tối rảnh rỗi, mở ra để thử nghiệm và thu thập góp ý. Không có công ty đứng sau, không thu phí, không cửa hàng và không quảng cáo.',
      'Nhân vật và dữ liệu có thể bị xóa làm lại bất cứ lúc nào, và bản thử nghiệm có thể tạm dừng hoặc thay đổi mà không báo trước. Nếu gặp lỗi hay có ý kiến, rất mong bạn báo qua GitHub Issues hoặc group Facebook.',
    ],
    openTitle: 'Mã nguồn mở',
    open: [
      'The Unfinished Hand là mã nguồn mở theo giấy phép MIT. Toàn bộ mã nguồn đều công khai: bạn có thể đọc, học hỏi, fork hoặc gửi góp ý, báo lỗi tại {repo}.',
    ],
    makerTitle: 'Về tác giả',
    maker: [
      'Xin chào, mình là Dong Nguyen, một lập trình viên. Đồng hành cùng mình là biệt đội trợ lý AI gồm Claude, Gemini, Codex và vài phụ tá khác. Từ server nhiều người chơi bằng Rust, chia zone, netcode, thiết kế hệ nhân vật, cốt truyện đến trang web này đều do cả nhóm cùng xoay xở.',
      'Muốn ngó qua mấy dự án linh tinh khác của mình, bạn có thể ghé GitHub tại {github}. Nếu có góp ý, nhặt được bug (kiểu gì chả có) hoặc chỉ muốn ghé chào một câu thì cứ tự nhiên nha.',
      'Email của mình: {email}',
    ],
    play: 'Chơi ngay',
  },
  story: {
    title: 'Cốt truyện',
    lead: 'Một truyện cổ tích u tối trong mười một chương: câu chuyện đằng sau các nhiệm vụ, như chính thế giới này kể lại.',
    contents: 'Các chương',
    chapter: 'Chương {n}',
    spoiler:
      'Truyện đi theo cốt truyện chính của game nên kể cả những gì sẽ xảy ra. Bạn có thể đọc trước khi chơi, hoặc sau.',
    end: 'Trang giấy chưa vẽ xong. Bạn cũng vậy.',
    play: 'Tự mình bước vào',
  },
  classes: {
    title: 'Sáu hệ nhân vật',
    lead: 'Mỗi nhân vật thuộc một trong sáu hệ. Mỗi hệ có tài nguyên, vũ khí riêng và từ 15 đến 23 kỹ năng trên cây kỹ năng, trong đó sáu kỹ năng được gắn lên phím.',
    role: 'Vai trò',
    resource: 'Tài nguyên',
    primary: 'Thuộc tính chính',
    weapons: 'Vũ khí',
    offhand: 'Tay phụ',
    none: 'Không có',
    starts: 'Kỹ năng ban đầu',
    trunk: 'Thân chung, nhánh nào cũng có',
    branches: 'Các nhánh',
    branchesNote:
      'Đến cấp 15, mỗi nhân vật chọn một nhánh chính. Trước đó có thể dùng thử các kỹ năng đầu của cả ba nhánh. Ngoài ra còn được mượn tối đa hai kỹ năng của một nhánh phụ.',
    signature: 'Tuyệt Kỹ',
    allSkills: 'Toàn bộ cây kỹ năng',
    locked: 'Chưa mở cho người chơi: hiện Cyborg vẫn là một bí mật của cốt truyện.',
    roles: {
      warden: 'Đánh cận chiến và che chắn đồng đội',
      emberwright: 'Pháp sư đánh xa bằng lửa, băng và bão',
      strider: 'Cung thủ hoặc đánh dao, nhanh nhẹn',
      cyborg: 'Kẻ mạnh quá mức đến từ bên ngoài bản đồ',
      tamer: 'Chỉ huy một bầy thú được vẽ ra',
      glossator: 'Người chép sách đánh xa, đánh dấu và xóa sổ kẻ địch',
    },
  },
  guide: {
    title: 'Cách chơi',
    lead: 'Những điều nên biết, từ những bước đầu trên quảng trường Hearthmere đến vết nứt cuối cùng.',
    contents: 'Trong trang này',
    sections: [
      {
        id: 'controls',
        title: 'Điều khiển',
        paras: [
          'Game chơi bằng bàn phím và chuột, hoặc cảm ứng trên điện thoại và máy tính bảng (giữ dọc hay xoay ngang đều chơi được).',
        ],
        list: [
          '*Bấm* xuống đất để đi; bấm vào quái để đánh, hoặc vào người để đi tới và nói chuyện.',
          'Giữ *chuột phải* và kéo để xoay góc nhìn; *con lăn* để phóng to, thu nhỏ.',
          '*1 2 3 4 5 6* dùng kỹ năng trên thanh; *R* và *F* uống thuốc.',
          '*W A S D* hoặc phím mũi tên cũng để đi, nếu bạn quen bàn phím.',
          '*Phím cách* để né: lộn nhanh ra khỏi đòn đánh.',
          '*E* để nói chuyện, mở rương và cửa, và sang câu tiếp theo trong đoạn phim.',
          '*I* túi đồ, *C* nhân vật, *K* cây kỹ năng, *J* nhật ký.',
          '*Enter* mở khung chat. *Escape* đóng bảng hoặc mở menu.',
        ],
      },
      {
        id: 'combat',
        title: 'Chiến đấu',
        paras: [
          'Mỗi hệ vận hành theo một tài nguyên riêng: Ý Chí (Hộ Vệ), Nhiệt Lượng (Hỏa Sư), Hơi Sức (Du Hiệp), Gắn Kết (Thuần Thú Sư), Mực Ướt (Chú Giải Sư) hoặc Tính Lực (Cyborg). Một số hệ tích hoặc hồi tài nguyên rồi tiêu vào kỹ năng; riêng Nhiệt Lượng và Mực Ướt đầy dần khi bạn ra chiêu và xả bớt hoặc khô đi khi bạn ngừng tay.',
          'Mỗi kỹ năng đều có nét vẽ mực riêng, và nét gạch bóng trên mặt đất báo trước đòn sắp giáng xuống (vàng mù tạt cho quái tinh anh, đỏ cho quái thường): hãy bước ra khỏi đó hoặc bấm phím cách. Quái tinh anh và trùm hiện rõ cấp bậc ngoài thế giới, đánh đau hơn và có thêm sức mạnh; trùm đánh theo nhiều giai đoạn.',
          'Lên cấp cho điểm thuộc tính (C) và điểm kỹ năng (K). Học kỹ năng và các nhánh rẽ trên cây—các nút nhiều bậc hiện rõ điểm kế tiếp sẽ cộng gì—rồi gắn sáu kỹ năng lên phím. Bấm vào Hiền giả để đặt lại thuộc tính, kỹ năng hoặc tinh thông trong một bảng; dưới cấp 20 được miễn phí (và được hoàn điểm miễn phí một lần khi kỹ năng thay đổi qua bản cập nhật); về sau, bảng tinh thông giúp nhân vật mạnh thêm nữa.',
          'Mọi hệ trừ Thuần Thú Sư đều có thể mời Sứ Giả Corvin đồng hành ngay trong Chương 1 (vai trò cận vệ, cung thủ hoặc người vá nét). Thuần Thú Sư giữ tối đa ba con thú, tùy theo nhánh, sức mạnh ăn theo chính trang bị và chỉ số của chủ, và có thể cử thú về phố bán đồ rác đã đánh dấu; Chú Giải Sư cũng có thể triệu hồi lính phác thảo. Ô trang bị thứ 11 dành cho thú cưỡi giúp chạy nhanh hơn khi không giao chiến.',
        ],
        list: [],
      },
      {
        id: 'quests',
        title: 'Nhiệm vụ và nhật ký',
        paras: [
          'Dấu “!” trên đầu ai đó nghĩa là họ có việc cho bạn; dấu “?” nghĩa là họ đang chờ bạn quay lại. Nhật ký (J) có năm thẻ: Đang làm, Cốt truyện, Ngày & tuần, Đã xong và Sổ tay. Theo dõi một nhiệm vụ để thấy các bước trên màn hình và các địa điểm trên bản đồ.',
          'Cốt truyện chính chia thành từng chương, có đoạn phim dọc đường, còn các vùng đất và nhiệm vụ cấp cao sẽ mở khi bạn đủ cấp (như Larkmeadow và Con Đường Ma ở cấp 10). Bảng Treo Thưởng ở mỗi thị trấn có việc hằng ngày và hằng tuần. Hãy kích hoạt Đá Dẫn Đường trên đường đi để dịch chuyển về từ bản đồ—miễn phí khi đứng cạnh đá, hoặc trả một khoản vàng nếu đang ở chỗ khác, trừ kẻ hồng danh.',
        ],
        list: [],
      },
      {
        id: 'party',
        title: 'Tổ đội, bang hội và chat',
        paras: [
          'Mời tối đa bốn người bạn vào tổ đội năm người: cả đội chia kinh nghiệm, bầy quái nhiệm vụ phối hợp và công hạ quái, đồng thời thấy nhau trên bản đồ. Bang hội có chức vị và tên bang hiện trên đầu bạn. Ở cấp 10, chương một khép lại bằng lễ phân môn phái, đưa bạn vào một trong ba môn phái của học viện: Studio Chalk, Studio Graphite hoặc Studio Sepia.',
          'Danh vọng môn phái mở khóa hàng hiếm và huyền thoại ở thợ rèn và nhà giả kim trong thị trấn, còn khi môn phái nắm giữ lãnh thổ, thành viên được hưởng đặc quyền tại đó như giảm giá sửa đồ của Studio Sepia hay thêm hàng huyền thoại của Studio Graphite.',
          'Khung chat có năm thẻ: Gần (người quanh bạn), Tổ đội, Bang, Mật và Thế giới. Gõ /w Tên nội dung để nhắn riêng.',
        ],
        list: [],
      },
      {
        id: 'pk',
        title: 'Chế độ PK và hồng danh',
        paras: [
          'Dưới cấp 20, không ai đánh được bạn và bạn cũng không đánh được người chơi khác. Sau đó bạn tự chọn chế độ PK. Chuyển sang chế độ chiến đấu mất 10 giây, còn quay về Luyện công cần 60 giây yên ổn. Thị trấn và chợ là vùng an toàn: không ai làm hại được ai ở đó.',
        ],
        list: [
          '*Luyện công*: bạn không đánh ai. Người ở chế độ Đồ sát hoặc kẻ đang Cừu sát vẫn có thể tấn công bạn ngoài vùng an toàn.',
          '*Tổ đội*: bạn đánh được bất kỳ ai ngoài tổ đội của mình và không ở chế độ Luyện công.',
          '*Bang hội*: bất kỳ ai ngoài bang của bạn và không ở chế độ Luyện công.',
          '*Môn phái*: người chơi của các môn phái khác, không ở chế độ Luyện công.',
          '*Đồ sát*: bất kỳ ai ngoài tổ đội của bạn. Tên bạn chuyển sang màu cam khi ở chế độ này.',
          '*Cừu sát*: không phải chế độ mà là một cuộc truy sát. Tốn vàng, từ cấp 30, bạn đánh dấu một người chơi có tên trong 30 phút, bất kể họ ở chế độ nào.',
        ],
        after: [
          'Đánh một người chơi không thù địch với bạn sẽ khiến bạn thành kẻ *Gây hấn* (màu cam) trong một phút: khi đó ai không ở chế độ Luyện công cũng được đánh trả. Giết người trái luật sẽ bị cộng điểm PK. Có điểm, tên bạn chuyển *hồng danh*; từ năm điểm trở lên bạn thành *Tội đồ* (đỏ thẫm). Kẻ hồng danh bị trừ kinh nghiệm và có thể rơi đồ đang mặc khi bị giết, lính gác thị trấn sẽ tấn công, còn thương nhân và thư ký chợ không phục vụ. Điểm PK giảm dần theo thời gian trực tuyến, hoặc qua nhiệm vụ chuộc lỗi.',
        ],
      },
      {
        id: 'market',
        title: 'Chợ và thư',
        paras: [
          'Mỗi máy chủ có một chợ, ở chỗ thư ký chợ trong thị trấn. Đăng bán một món tốn phí 2% giá bán (ít nhất 10 vàng), và khi bán được, người bán nhận giá bán trừ 8% thuế. Bạn được đăng bán tối đa 20 món; món nào sau 48 giờ không bán được sẽ được gửi trả.',
          'Mọi thứ qua chợ đều đến bằng thư: món bạn mua, vàng bạn kiếm được, món đăng bán bị trả về. Nhận thư ở hộp thư trong bất kỳ thị trấn nào. Phần thưởng mùa giải và sự kiện cũng đến bằng thư. Thư chưa nhận được giữ trong 30 ngày.',
        ],
        list: [],
      },
      {
        id: 'crafting',
        title: 'Chế tạo và nâng cấp',
        paras: [
          'Vàng, nguyên liệu và thuốc là của riêng bạn và được tự động nhặt khi bạn đi tới gần. Trang bị quái rớt ra, hay đồ người chơi quăng ra, thì ai cũng thấy: bấm hoặc chạm vào để nhặt, ai nhặt trước là của người đó. Đồ xịn rơi ra—từ Hiếm, Huyền thoại, Độc nhất đến đồ bộ—đều có cột sáng bút chì trên mặt đất, và trong Cài đặt bạn có thể lọc nhãn đồ rơi theo độ hiếm hoặc đánh dấu đồ hợp hệ.',
          'Phân giải đồ không cần dùng để lấy nguyên liệu, rồi mang đến các thợ trong thị trấn. Thợ rèn chế tạo theo công thức mở dần qua từng chương, nâng cấp đồ đến +10, khắc dấu ấn từ Sổ Chép Tay và đổi lại một thuộc tính. Thợ kim hoàn đục thêm ổ khảm, khảm ngọc vào đó và ghép ba viên ngọc thành một viên bậc cao hơn. Cả hai bảng đều hiện rõ giá, tỉ lệ và kết quả.',
          'Nâng cấp từ +5 trở lên có thể thất bại, và khi món đồ đã đạt +7, thất bại sẽ làm nó tụt một cấp, trừ khi bạn dùng bùa giữ. Trang tỉ lệ chế tạo có đủ mọi tỉ lệ và chi phí.',
        ],
        list: [],
      },
      {
        id: 'endgame',
        title: 'Hầm ngục, vết nứt và trùm thế giới',
        paras: [
          'Mọi cánh cửa hầm mộ hay hang động đều dẫn vào một hầm ngục đầy quái và một con trùm theo khoảng cấp của khu vực đó, kèm ghim lối ra trên bản đồ. Từ bậc thế giới Ác Mộng, quái tinh anh và trùm rơi chìa khóa giúp quái trong hầm mạnh hơn và đồ rơi ở cuối tốt hơn.',
          'Vết nứt là một phòng tranh mở ra cho một lượt đi, mở từ bậc thế giới Ác Mộng. Mở nó ở trụ đá vết nứt trong thị trấn bằng Chìa Khóa Vết Nứt: hạ quái để làm đầy thanh tiến độ, rồi hạ vệ thần. Thắng trong 15 phút để nhận ấn khóa; vết nứt dùng ấn khóa lên tới cấp 150, có bảng xếp hạng cho người nhanh nhất. Ngoài ra còn có vết nứt tuần miễn phí với cùng bản đồ, cấp độ và thuộc tính cho mọi người trong tuần, thưởng rương cho lần phá đầu và bảng xếp hạng mười người đi đơn nhanh nhất.',
          'Quái tinh anh từng hạ gục bạn có thể trở thành Túc Địch—mạnh lên và truy lùng bạn khắp vùng đất cho tới khi bạn hạ được nó để lấy thêm chiến lợi phẩm—còn Kẻ Trộm Vết Mực hiếm gặp sẽ tách khỏi bầy chạy trốn cùng vàng, nguyên liệu và ngọc nếu bạn không chặn kịp.',
          'Trùm thế giới xuất hiện theo lịch: ai góp sức hạ trùm cũng có lượt rơi đồ, mỗi ngày một lần cho mỗi trùm, và trang bị rơi ra thì ai nhặt trước là của người đó. Trùm hang ổ được triệu hồi bằng nguyên liệu hiếm, cho bạn và tổ đội.',
        ],
        list: [],
      },
      {
        id: 'tiers',
        title: 'Bậc thế giới',
        paras: [
          'Đổi bậc thế giới ở bức tượng trong thị trấn. Bậc càng cao quái càng mạnh và phần thưởng càng hậu: *Phiêu Lưu*, rồi *Lão Luyện* sau một nhiệm vụ cốt truyện, *Ác Mộng* ở cấp 70 với đồ Thánh, và *Khổ Hình* ở cấp 99 với đồ Tổ truyền.',
        ],
        list: [],
      },
      {
        id: 'events',
        title: 'Việc hằng ngày, Mực Tràn và Sổ tay',
        paras: [
          'Bảng Treo Thưởng và dân làng có việc hằng ngày và hằng tuần. Sự kiện thế giới diễn ra định kỳ ngoài thế giới mở, như Mực Tràn ở Larkmeadow vài giờ một lần, Nghiên Mực trỗi dậy cũng ở đó, hay Buổi Treo Tranh ở Đầm Liễu vào Chủ nhật. Một tấm biển báo trước khi trùm thế giới xuất hiện.',
          'Mỗi tối từ 20:00 đến 21:00 giờ Việt Nam (13:00–14:00 UTC) là Giờ Vàng: mọi lần hạ quái ở mọi cấp đều nhận 1,5× kinh nghiệm, và Nghiên Mực xuất hiện hai đợt tại Larkmeadow lúc 20:15 và 20:40.',
          'Những đợt Mực Tràn tính giờ cũng tràn qua cả một vùng trong 30 phút với bầy quái dày hơn, Giọt Mực và Rương Mực—hãy tiêu hết Giọt Mực trước khi nước mực rút đi. Dọc đường, quái tinh anh cùng rương hầm ngục và vết nứt có thể rơi trang rách của ba cuốn sổ tay (*Nhật Ký Của Bram*, *Lề Vở Chép* và *Lịch Mép Triều*); hoàn thành một cuốn trong Nhật ký để nhận danh hiệu.',
        ],
        list: [],
      },
      {
        id: 'seasons',
        title: 'Mùa giải',
        paras: [
          'Mỗi mùa giải kéo dài khoảng ba tháng. Nhân vật mùa giải bắt đầu từ cấp 1 trên một máy chủ mới cùng mọi người; hành trình mùa giải thưởng vàng và danh hiệu cho từng mục tiêu, còn bảng xếp hạng vinh danh người nhanh nhất. Khi mùa giải kết thúc, nhân vật mùa giải và đồ đạc của họ chuyển sang máy chủ Vĩnh Hằng, và một trang giấy mới bắt đầu.',
        ],
        list: [],
      },
    ],
    play: 'Chơi ngay',
  },
  rates: {
    title: 'Tỉ lệ chế tạo và nâng cấp',
    lead: 'Mọi con số trên trang này được đọc từ chính dữ liệu của game khi dựng trang, và một bài kiểm tra sẽ báo lỗi nếu chúng lệch nhau.',
    ilvlNote:
      'Giá vàng tùy theo cấp vật phẩm: mỗi cột là một khoảng cấp vật phẩm, tính từ cấp thấp nhất của khoảng đó.',
    ilvl: 'Cấp vật phẩm {n}+',
    gold: 'Vàng',
    materials: 'Nguyên liệu',
    none: '—',
    upgradeTitle: 'Nâng cấp (thợ rèn)',
    upgradeLead:
      'Mỗi cấp nâng tăng thêm {pct}% chỉ số của món đồ, tối đa +{max}. Khi món đồ đã đạt +{drop}, nâng cấp thất bại sẽ làm nó tụt một cấp; dùng {ward} thì món đồ giữ nguyên cấp.',
    level: 'Nâng cấp',
    chance: 'Thành công',
    onFail: 'Khi thất bại',
    stays: 'Giữ nguyên',
    dropsOne: 'Tụt một cấp',
    socketsTitle: 'Ổ khảm và ngọc (thợ kim hoàn)',
    socketsLead:
      'Mỗi món đồ có tối đa {max} ổ khảm. Đục thêm một ổ tốn một {material} và vàng; tháo ngọc ra tốn vàng theo bậc của viên ngọc. {n} viên ngọc cùng bậc ghép thành một viên bậc kế tiếp.',
    slot: 'Vị trí',
    sockets: 'Ổ khảm',
    addSocket: 'Đục thêm ổ',
    unsocket: 'Tháo ngọc',
    grade: 'Bậc',
    combine: 'Ghép lên bậc kế',
    gemsTitle: 'Ngọc',
    gem: 'Ngọc',
    inWeapon: 'Trên vũ khí',
    inArmor: 'Trên giáp',
    inJewelry: 'Trên trang sức',
    imprintTitle: 'Khắc ấn và đổi thuộc tính (thợ rèn)',
    imprintLead:
      'Khắc ấn chép một sức mạnh huyền thoại lên món đồ. Đổi thuộc tính rút lại một thuộc tính; từ lần đổi thứ hai trên cùng món đồ, giá sẽ cao hơn.',
    rarity: 'Độ hiếm',
    imprint: 'Khắc ấn',
    reroll: 'Lần đổi đầu',
    rerollAgain: 'Các lần sau',
    dropsTitle: 'Rơi đồ',
    dropsLead:
      'Một lần hạ quái rơi bao nhiêu món, và mỗi món hiếm đến đâu, theo hạng quái và bậc thế giới. Món dưới cấp vật phẩm {ilvl} không bao giờ là đồ Độc nhất và ít khi là đồ Huyền thoại. Món đầu tiên trùm rơi luôn là đồ Huyền thoại, hoặc Độc nhất với tỉ lệ {unique}%.',
    rank: 'Quái',
    sure: 'Chắc chắn rơi',
    extra: 'Cơ hội rơi thêm một món',
    tier: 'Bậc thế giới',
    smartLoot: 'Rơi đồ thông minh: {pct}% trang bị rơi ra được làm cho chính hệ nhân vật của bạn.',
    recipesTitle: 'Công thức (thợ rèn)',
    recipesLead: 'Những gì thợ rèn chế tạo được, cấp vật phẩm làm ra và chi phí.',
    recipe: 'Công thức',
    makes: 'Làm ra',
    itemLevel: 'Cấp vật phẩm',
    slots: {
      weapon: 'Vũ khí một tay',
      weapon_2h: 'Vũ khí hai tay',
      offhand: 'Tay phụ',
      helm: 'Mũ',
      chest: 'Áo',
      gloves: 'Găng tay',
      legs: 'Quần',
      boots: 'Giày',
      amulet: 'Dây chuyền',
      ring: 'Nhẫn',
    },
    ranks: {
      normal: 'Thường',
      elite: 'Tinh anh',
      boss: 'Trùm',
      chest: 'Rương',
    },
  },
  notice: {
    label: 'Trình duyệt này lưu gì',
    text: 'The Unfinished Hand lưu phiên đăng nhập, ngôn ngữ và cài đặt của bạn trong trình duyệt này. Không quảng cáo, không theo dõi.',
    ok: 'Đã hiểu',
  },
  privacy: {
    title: 'Quyền riêng tư và cookie',
    lead: 'The Unfinished Hand là bản demo của một dự án mã nguồn mở làm cho vui. Trang chỉ lưu những gì cần để đăng nhập, nhớ lựa chọn của bạn và chạy bản thử nghiệm.',
    cookiesTitle: 'Cookie và theo dõi',
    cookies: [
      'Game và các trang này không đặt cookie nào. Những gì trình duyệt giữ cho game nằm trong bộ nhớ cục bộ (local storage), liệt kê bên dưới.',
      'Không có quảng cáo, không có script phân tích, không có pixel theo dõi. Phông chữ, hình ảnh và mã đều đi cùng trang: không tải gì từ công ty khác.',
    ],
    browserTitle: 'Lưu trong trình duyệt của bạn',
    browserIntro: 'Mỗi mục được giữ cho đến khi bị thay thế hoặc bạn xóa dữ liệu của trang này trong trình duyệt.',
    cols: { name: 'Tên', purpose: 'Dùng để làm gì' },
    items: {
      lang: 'Ngôn ngữ bạn đã chọn.',
      notice: 'Bạn đã đóng thông báo về những gì được lưu.',
      access: 'Phiên đăng nhập: cho máy chủ biết đó là bạn. Bị xóa khi bạn đăng xuất.',
      refresh: 'Gia hạn phiên, để bạn không phải đăng nhập lại mỗi lần vào. Bị xóa khi bạn đăng xuất.',
      userId: 'Mã số tài khoản của bạn. Bị xóa khi bạn đăng xuất.',
      email: 'Địa chỉ email dùng lần gần nhất, để điền sẵn vào ô đăng nhập.',
      deviceId: 'Một số ngẫu nhiên cho trình duyệt này, để mỗi thiết bị của bạn có phiên riêng.',
      settings: 'Cài đặt âm thanh, đồ họa và toàn màn hình, cho trình duyệt này và cho từng tài khoản đã dùng nó.',
      hints: 'Những gợi ý mà mỗi nhân vật đã tắt.',
      tracked: 'Nhiệm vụ mỗi nhân vật đang theo dõi.',
      muted: 'Những người chơi mỗi nhân vật đã chặn chat.',
      mended: 'Một lựa chọn trong cốt truyện của mỗi nhân vật, để về sau vẫn đọc đúng như vậy.',
      respecHint: 'Nhân vật đã được nhắc một lần rằng sắp hết thời gian đặt lại điểm miễn phí ở Hiền giả.',
      menuHint: 'Bạn đã được chỉ cách mở menu người chơi.',
      install: 'Bạn đã đóng hướng dẫn thêm trò chơi vào Màn hình chính, hoặc đã cài trò chơi, trên thiết bị này.',
      touch:
        'Kiểu giao diện điện thoại bạn chọn trên thiết bị này (giao diện gọn, ẩn khung nhân vật, số nút kỹ năng, nút lớn, góc nhìn, hướng bản đồ nhỏ và mức thu phóng). Không bao giờ gửi lên tài khoản.',
      camera:
        'Góc nhìn, hướng bản đồ nhỏ và mức thu phóng bạn chọn khi chơi bằng chuột trên thiết bị này. Không bao giờ gửi lên tài khoản.',
      loot: 'Bạn chọn hiện tên đồ rơi nào trên thiết bị này, nhãn có tự ẩn sau khi đồ rơi hay không, và có đánh dấu trang bị hợp lớp hay không. Không bao giờ gửi lên tài khoản.',
      hunt: 'Cách tự săn quái hoạt động trên thiết bị này: phạm vi săn, khi nào uống thuốc, dùng kỹ năng nào, có nhặt đồ rơi không, bỏ qua quái nào, khi nào dừng và làm gì sau khi chết. Không bao giờ gửi lên tài khoản.',
      chat: 'Kênh chat bạn viết gần nhất, và khung xem trước chat trên điện thoại có đang thu gọn không, trên thiết bị này.',
      perfReports:
        'Thiết bị này có gửi số liệu hiệu năng ẩn danh hay không (Cài đặt). Không bao giờ gửi lên tài khoản.',
      gfxWarmed:
        'Trên Windows, trình duyệt này đã chuẩn bị đồ họa của trò chơi một lần, nên màn hình tải không nhắc lại nữa.',
      meshFigures:
        'Thiết bị này có vẽ nhân vật và quái vật bằng mô hình 3D dựng sẵn khi bật qua đường dẫn hay không. Không bao giờ gửi lên tài khoản.',
      versionReload:
        'Chỉ cho thẻ này (session storage): phiên bản mà trang đã tải lại tới trong lúc cập nhật, để chỉ tải lại một lần, không lặp.',
    },
    serverTitle: 'Lưu trên máy chủ',
    server: [
      'Tài khoản: địa chỉ email hoặc tên đăng nhập, mã băm một chiều của mật khẩu nếu bạn đặt, và ngôn ngữ của bạn.',
      'Các phiên đăng nhập và việc bạn chấp nhận điều khoản, kèm địa chỉ mạng (IP) và loại trình duyệt đã dùng. Địa chỉ mạng còn được dùng để chặn việc thử đăng nhập liên tục.',
      'Dữ liệu chơi: nhân vật, vật phẩm, bạn bè, bang hội, hàng đang rao ở chợ, thư và báo cáo.',
      'Tin nhắn chat, trong 14 ngày, để kiểm tra khi có báo cáo quấy rối. Vị trí bạn chia sẻ trong chat là một phần của tin nhắn đó: vùng và chỗ bạn đứng lúc chia sẻ, không bao giờ là nơi bạn đi sau đó.',
      '50 dòng chat công khai gần nhất của mỗi vùng, tổ đội và bang hội, cùng dòng báo một nhân vật vừa vào game, để người vào sau đọc được. Nơi nào 7 ngày không ai nói thì mất các dòng đó. Tin nhắn riêng không bao giờ được lưu theo cách này.',
      'Số liệu hiệu năng ẩn danh, trong 30 ngày, để chúng tôi làm trò chơi chạy tốt hơn: khung hình được vẽ mượt đến đâu, trò chơi hoặc đường truyền bị khựng bao nhiêu lần, cài đặt đồ họa và việc trò chơi có phải vẽ ở mức thấp nhất hay không, tên card đồ họa, loại trình duyệt và hệ điều hành, cỡ màn hình và vùng đang chơi. Số liệu chỉ kèm một số ngẫu nhiên tạo cho mỗi lần chơi, không bao giờ kèm tài khoản, nhân vật, email hay địa chỉ mạng. Tắt trong Cài đặt.',
    ],
    othersTitle: 'Ai khác thấy được',
    others: [
      'Không ai mua hay nhận dữ liệu của bạn để quảng cáo. Công ty chạy máy chủ và công ty gửi email xử lý những gì đi qua họ, ví dụ địa chỉ của bạn khi gửi mã đăng nhập.',
      'Khi bạn chơi, những người chơi khác đã đăng nhập cùng máy chủ thấy nhân vật của bạn trong danh sách trực tuyến: tên, cấp, hệ, vùng và tổ đội hay bang hội. Vị trí nhân vật chỉ hiện với người chơi cùng vùng, những người vốn đã thấy bạn ở đó. Máy chủ chỉ giữ danh sách này trong bộ nhớ vài giây.',
      'Bạn bè của bạn (những nhân vật đã kết bạn với nhân vật của bạn qua lời mời kết bạn) thấy nhân vật của bạn có đang trực tuyến không, cùng cấp, hệ và vùng lưu gần nhất. Một lời mời kết bạn cho người nhận thấy tên và cấp nhân vật của bạn. Xóa một người bạn, hoặc xóa nhân vật, sẽ xóa tên khỏi danh sách của cả hai bên.',
      'Để thế giới lúc vắng người không quá trống trải, trò chơi tự điều khiển vài nhân vật. Để đưa họ đến gần người chơi, trò chơi đọc vùng, cấp và vị trí của các nhân vật đang trực tuyến, không bao giờ đọc tên hay tài khoản, và không lưu lại gì.',
    ],
    choiceTitle: 'Bạn có thể làm gì',
    choice: [
      'Đăng xuất để xóa phiên khỏi trình duyệt. Xóa dữ liệu của trang này để xóa hết những mục ở trên; khi đó bạn cần đăng nhập lại và cài đặt trở về mặc định.',
    ],
    contact: 'Có câu hỏi về dữ liệu của bạn: viết cho {email}.',
  },
  video: {
    title: 'Trò chơi trong một phút rưỡi',
    label: 'Video giới thiệu The Unfinished Hand',
    caption:
      'Một vòng giới thiệu ngắn, không có lời đọc, phụ đề tiếng Việt nằm ngay trong hình: đăng nhập, sáu hệ nhân vật, chiến đấu, bản đồ, nhiệm vụ, tổ đội, chợ, trùm thế giới và cuối cùng là cách xoay, phóng to và đổi góc nhìn camera.',
    track: 'English',
    download: 'Trình duyệt không phát được video này ở đây: tải video về (MP4).',
  },
  alt: {
    hero: 'Một nhân vật trong thế giới vẽ bút chì của The Unfinished Hand',
    class: '{name}, vẽ trong game',
    hud: 'Màn hình game với thanh kỹ năng, thanh máu và bản đồ nhỏ',
    panel: 'Bảng {name} trong game',
    chapter: 'Tranh minh họa chương {n}: {title}',
  },
  shots: {
    'panel-journal': 'nhật ký',
    'panel-skills': 'cây kỹ năng',
    'panel-bag': 'túi đồ',
    'panel-character': 'nhân vật',
    'panel-pk': 'chế độ PK',
    'panel-map': 'bản đồ',
    'panel-tier': 'bậc thế giới',
    'panel-market': 'chợ',
    'panel-rift': 'vết nứt',
  },
};
