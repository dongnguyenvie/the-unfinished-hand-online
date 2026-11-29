// The script of the intro video (`pnpm e2e intro-video`, docs/debug-kit.md): its segments in the order they play,
// each with the clip it is cut from, its length, the Vietnamese and English caption (the two WebVTT tracks), the line
// the offline voice reads (Vietnamese; the caption when not given) and the label drawn over the picture. The video
// is the Vietnamese one: what is drawn on screen is Vietnamese, and the English track translates it.

/** On-screen text drawn into the picture by the flow (Vietnamese). */
export const ON_SCREEN = {
  kicker: 'Game nhập vai hành động vẽ bằng bút chì',
  title: 'The Unfinished Hand',
  sub: 'Chơi ngay trên trình duyệt',
  cameraTitle: 'Cách chỉnh góc camera',
  rightDrag: 'Giữ chuột phải',
  wheel: 'Lăn chuột',
  rotate: 'Kéo trái / phải: xoay camera',
  zoom: 'Lăn lên / xuống: phóng to, thu nhỏ',
  tilt: 'Kéo lên / xuống: đổi góc nhìn',
  playNow: 'Chơi ngay',
  playPath: '/play/',
  free: 'Miễn phí, không cần tải về',
  labels: {
    signin: 'Đăng nhập và chọn lớp',
    walk: 'Thế giới bút chì',
    combat: 'Chiến đấu',
    map: 'Bản đồ (phím M)',
    quest: 'Nhiệm vụ',
    party: 'Tổ đội và chat',
    market: 'Chợ',
    boss: 'Boss thế giới',
  },
  /** What the two heroes say in the party scene. */
  chat: ['Đi săn cùng mình không?', 'Đi thôi!'],
};

/** What each recorded clip shows, for the source folder's manifest (`.local/intro-video-source/manifest.json`). */
export const CLIP_SCENES = {
  signin: 'The sign-in with an e-mail code, the realm and the six class cards, a new Emberwright, the first steps',
  title: 'Title card over Hearthmere at midday, the camera turning slowly',
  end: 'End card over Hearthmere: free, nothing to download, play now',
  quest: 'The quest giver Bram: walk up, read his lines, accept; the tracker shows the next step',
  walk: 'Clicks on the ground, then W and D held, at midday',
  map: 'M opens the drawn map of the zone, M closes it',
  combat: 'A level 30 geared hero fights bristlehogs and a cragling with the skills on keys 1 to 4',
  camera:
    'The camera with the real mouse: right drag turns it, the wheel zooms, a drag up or down tilts it, with drawn hints',
  party: 'A party with a second account, and the say bubbles of their chat',
  market: 'The market panel with its listings',
  boss: 'The world boss, the Inkwell, rises in the spill basin; two heroes fight it',
};

/**
 * `clip` names the clip the flow records, `mark` the moment in it where the segment starts (`Recorder.mark`), `to`
 * an optional later mark: the stretch between the two is sped up to fit. `dur` is the planned length in seconds (a
 * voice line that runs longer stretches it).
 */
export const SEGMENTS = [
  {
    clip: 'title',
    mark: 'title',
    dur: 5.5,
    vi: 'The Unfinished Hand: game nhập vai vẽ bằng bút chì, chơi ngay trên trình duyệt.',
    en: 'The Unfinished Hand: a pencil-drawn action RPG you play in the browser.',
  },
  {
    clip: 'signin',
    mark: 'signin',
    to: 'entered',
    dur: 8,
    vi: 'Đăng nhập bằng mã gửi qua email, rồi chọn một trong sáu lớp nhân vật.',
    en: 'Sign in with a code sent to your email, then pick one of six classes.',
  },
  {
    clip: 'walk',
    mark: 'walk',
    dur: 7,
    vi: 'Cả thế giới được vẽ bằng bút mực và bút chì màu. Bấm chuột hoặc dùng W A S D để đi.',
    voice: 'Cả thế giới được vẽ bằng bút mực và bút chì màu. Bấm chuột, hoặc dùng các phím W A S D để đi.',
    en: 'The whole world is drawn in pen and coloured pencil. Click, or use W A S D, to walk.',
  },
  {
    clip: 'combat',
    mark: 'combat',
    dur: 7,
    vi: 'Chọn mục tiêu, rồi đánh bằng các kỹ năng trên phím 1 đến 4.',
    en: 'Pick a target, then fight with the skills on keys 1 to 4.',
  },
  {
    clip: 'map',
    mark: 'map',
    dur: 5,
    vi: 'Phím M mở bản đồ: thị trấn, bãi săn và nhiệm vụ.',
    en: 'M opens the map: towns, hunting grounds and quests.',
  },
  {
    clip: 'quest',
    mark: 'quest',
    to: 'accepted',
    dur: 7,
    vi: 'Nhận nhiệm vụ từ dân làng. Bảng Mục tiêu bên phải cho biết việc cần làm tiếp.',
    en: 'Take quests from the townsfolk. The tracker on the right says what to do next.',
  },
  {
    clip: 'party',
    mark: 'party',
    dur: 7.5,
    vi: 'Chơi cùng bạn bè: lập tổ đội, và lời chat hiện thành bong bóng trên đầu nhân vật.',
    en: 'Play with friends: form a party, and chat shows as bubbles over the heroes.',
  },
  {
    clip: 'market',
    mark: 'market',
    dur: 6,
    vi: 'Mua bán trang bị với người chơi khác ở chợ.',
    en: 'Buy and sell gear with other players at the market.',
  },
  {
    clip: 'boss',
    mark: 'boss',
    dur: 7,
    vi: 'Cùng người chơi khác hạ những con boss thế giới khổng lồ.',
    en: 'Bring down giant world bosses with other players.',
  },
  {
    clip: 'camera',
    mark: 'camera',
    dur: 3,
    vi: 'Cách chỉnh góc camera.',
    en: 'How to adjust the camera angle.',
  },
  {
    clip: 'camera',
    mark: 'rotate',
    dur: 5.5,
    vi: 'Giữ chuột phải và kéo sang trái hoặc phải để xoay camera quanh nhân vật.',
    en: 'Hold the right mouse button and drag left or right to turn the camera around your hero.',
  },
  {
    clip: 'camera',
    mark: 'zoom',
    dur: 5,
    vi: 'Lăn chuột để phóng to hoặc thu nhỏ.',
    en: 'Scroll the mouse wheel to zoom in or out.',
  },
  {
    clip: 'camera',
    mark: 'tilt',
    dur: 6.5,
    vi: 'Giữ chuột phải và kéo lên hoặc xuống để đổi góc nhìn: từ trên cao, hay nhìn ngang ra xa.',
    en: 'Hold the right mouse button and drag up or down to change the view angle: from high above, or low across the land.',
  },
  {
    clip: 'end',
    mark: 'end',
    dur: 4.5,
    vi: 'Miễn phí, không cần tải về. Chơi ngay tại /play/.',
    voice: 'Miễn phí, không cần tải về. Chơi ngay!',
    en: 'Free, nothing to download. Play now at /play/.',
  },
];
