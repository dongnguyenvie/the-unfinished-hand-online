// The site's English text: the source every other language follows (vi.ts must have the same shape, which the
// type checker enforces). Game terms and names follow the game's own text (content/text/en.json, locales/en.ts).
// `*words*` is emphasis; `{slots}` are filled when the page is built.

export const en = {
  langName: 'English',
  langSwitch: 'Tiếng Việt',
  langSwitchLabel: 'Đọc bằng tiếng Việt',
  skip: 'Skip to the page',
  menu: 'Menu',
  nav: {
    home: 'Home',
    about: 'About',
    story: 'Story',
    classes: 'Classes',
    guide: 'How to play',
    rates: 'Crafting rates',
    privacy: 'Privacy and cookies',
    play: 'Play now',
  },
  meta: {
    siteName: 'The Unfinished Hand',
    home: {
      title: 'The Unfinished Hand: open-source pencil-drawn action RPG (live demo)',
      description:
        'Live demo of an open-source (MIT) pencil-drawn action RPG in your browser, online for testing and feedback. Six classes, shared world, dungeons, rifts and story. No shop, no ads.',
    },
    about: {
      title: 'About The Unfinished Hand (open-source live demo)',
      description:
        'How this open-source (MIT) hobby project is built on Brushwild by kevintngo (MIT), with a Rust multiplayer server, zones, guilds, market and story, running as a live test demo.',
    },
    story: {
      title: 'The story: a dark fairy tale in eleven chapters',
      description:
        'The story of The Unfinished Hand (open-source demo): a world drawn over an older one that was rubbed out, the Inkbound, the Pumice and the Wayfarer who walks the page wider.',
    },
    classes: {
      title: 'The six classes: Warden, Emberwright, Strider, Tamer, Glossator, Cyborg',
      description:
        'Every class in the Unfinished Hand open-source demo with its role, resource, weapons and signature skills, drawn as they look in the test build.',
    },
    guide: {
      title: 'How to play the demo: controls, combat, quests, PK, market and endgame',
      description:
        'A guide to the Unfinished Hand test demo: controls, combat, the journal, parties and chat, PK modes and red names, the market and mail, crafting, dungeons, rifts, events and seasons.',
    },
    rates: {
      title: 'Crafting and upgrade rates (demo data)',
      description:
        'Every upgrade chance, socket and gem, imprint and reroll cost, rarity drop weight and recipe of The Unfinished Hand, generated from the open-source demo data.',
    },
    privacy: {
      title: 'Privacy and cookies (test demo)',
      description:
        'What this open-source live demo keeps in your browser and on the test server, and why. No ads, no analytics scripts, no tracking cookies.',
    },
  },
  footer: {
    credit:
      'Third party: the pencil look, the world generator and the creatures are based on {link}, a separate project by kevintngo (MIT License). Thank you.',
    creditLink: 'Brushwild (procedural-rpg)',
    hobby:
      'Live demo / test build of an open-source hobby project (MIT) for testing and feedback—share bugs or ideas via GitHub issues or the Facebook group. No payments, no shop, no ads; characters and data may be reset at any time, and the demo may be offline or change without notice.',
    notices: 'Third-party notices',
    source: 'Source on GitHub (MIT)',
    community: 'Facebook group',
    top: 'Back to top',
  },
  home: {
    kicker: 'Open-source (MIT) live demo · For testing & feedback',
    tagline:
      'A pencil-drawn action RPG built in public on GitHub for testing and feedback. The world was drawn on paper over an older one somebody rubbed out—try the build and tell us what breaks.',
    play: 'Play now',
    playNote:
      'Test build in your browser, no download. No payments, no shop, no ads. Characters and data may be reset at any time, and the demo may be offline or change without notice. Feedback welcome via GitHub issues or the Facebook group.',
    sourceLink: 'Open source: the full code is on GitHub, this site is only a demo',
    phoneLink: 'Plays on phones too: add it to your Home Screen',
    phone: {
      title: 'Play on your phone',
      lead: 'The game runs in your phone’s browser, with buttons and a stick made for fingers. Add it to the Home Screen and it opens full screen like an app, with no browser bars: no store and no download.',
      ios: 'iPhone and iPad (Safari)',
      iosNote:
        'Only Safari adds to the Home Screen. In the browser inside Zalo or Facebook, choose “Open in Safari” first.',
      android: 'Android (Chrome)',
      androidNote: 'Chrome may offer an Install button by itself: tap it and you are done. Otherwise use its menu.',
      after: 'The game shows these steps again on your phone, under Settings.',
    },
    readStory: 'Read the story',
    community: {
      text: 'Found a bug, have feedback, or looking for testers?',
      link: 'Join the players’ Facebook group',
    },
    stepsTitle: 'Start in three steps',
    steps: [
      {
        title: 'Sign in',
        body: 'Press Play now and sign in with a one-time email code, or set a password if you prefer.',
      },
      {
        title: 'Pick a realm and a hero',
        body: 'Choose a test realm, then draw a hero from six classes. Test characters are saved on the demo server and may be wiped during updates.',
      },
      {
        title: 'Step into the drawing',
        body: 'You wake on the square of Hearthmere. Look for “!” over the townsfolk, and click them to talk.',
      },
    ],
    featuresTitle: 'What waits on the page',
    features: [
      {
        title: 'One shared world',
        body: 'Towns, roads, fens and snowfields drawn in pencil, with other players walking them beside you.',
      },
      {
        title: 'Six classes',
        body: 'Shield and steel, fire and frost, bow and knife, a pack of doodled beasts, ink that writes on the world.',
      },
      {
        title: 'Fight together, or not',
        body: 'Parties of five, guilds, three academy houses and PK modes with red names and outlaws.',
      },
      {
        title: 'An endgame that keeps going',
        body: 'Dungeons at every door, keystone and weekly rifts with ladders, ink floods, nemeses, world bosses, four world tiers and seasons.',
      },
    ],
    moreTitle: 'Read on',
    more: {
      story: 'Eleven chapters of a dark fairy tale, from the first line to the last fold.',
      classes: 'The six classes, how they fight and what they carry.',
      guide: 'Controls, quests, PK, the market, crafting and the endgame.',
      rates: 'Every upgrade chance and drop weight, straight from the game data.',
    },
  },
  about: {
    title: 'About this demo',
    lead: 'The Unfinished Hand is an open-source (MIT) hobby project—a pencil-drawn action RPG put online as a live demo for testing and feedback.',
    creditTitle: 'Built on Brushwild (third party)',
    credit: [
      'The look of this game is not ours to begin with. It comes from {link}, the browser action RPG by kevintngo: the pencil and paper rendering, the hatching and the ink outlines, the procedural world, the terrain, the creatures and the first rules of combat and loot. It is shared under the MIT License, and we kept its credit in every file we took and in our third-party notices.',
      'Brushwild is a single-player game that draws a whole world on the page. We loved it, and wanted to walk that world with other people.',
    ],
    builtTitle: 'What we built on top',
    built: [
      {
        title: 'A Rust multiplayer server',
        body: 'The game rules run on the server, in Rust, at 20 ticks a second. The same rules compile to WebAssembly for the browser, which predicts your moves so the game feels instant.',
      },
      {
        title: 'Zones and instances',
        body: 'The world is cut into zones, each run by its own room with channels when it fills up. Dungeons, rifts and boss lairs are instances for you and your party.',
      },
      {
        title: 'PK modes',
        body: 'Training, Party, Guild, House and Massacre modes, Vendetta, aggressors, red names and outlaws, in the spirit of classic online wuxia games.',
      },
      {
        title: 'Guilds and houses',
        body: 'Parties of five, guilds with ranks, and the three academy houses, Studio Chalk, Studio Graphite and Studio Sepia, with house points and a house cup.',
      },
      {
        title: 'Market and mail',
        body: 'One market per realm, a listing fee and a sales tax, and mail that carries every sale, refund and reward safely to your hero.',
      },
      {
        title: 'Seasons',
        body: 'Seasonal realms where everyone starts at level 1, a season journey with titles, ladders, and a merge into the eternal realm when the season ends.',
      },
      {
        title: 'Rifts and world tiers',
        body: 'Timed keystone rifts up to level 150, a seeded weekly rift with ladders, and four world tiers from Adventurer to Torment.',
      },
      {
        title: 'Six classes',
        body: 'The Warden, Emberwright and Strider, plus three of our own: the Tamer with a pack of doodled beasts, the Glossator who writes on the world, and the Cyborg, who should not be here at all.',
      },
      {
        title: 'The Pentimento story',
        body: 'A long story in chapters, with quests, cutscenes, bounty boards and choices, about a world drawn over an older one. *Pentimento* is a painter’s word: the old line that shows through the new paint.',
      },
      {
        title: 'A debug kit',
        body: 'A test kit that drives the real game in a headless browser, plays whole flows end to end and took the pictures on this site. It never ships in the demo build.',
      },
    ],
    hobbyTitle: 'A test build, not a commercial service',
    hobby: [
      'This is a live demo of a hobby project built in spare evenings for testing and feedback. There is no company behind it, no payments, no shop and no ads.',
      'Characters and data may be reset at any time, and the demo may go offline or change without notice. If something breaks or feels rough, please tell us via GitHub issues or the Facebook group.',
    ],
    openTitle: 'Open source',
    open: [
      'The Unfinished Hand is open source under the MIT license. The whole code is public: read it, learn from it, fork it, or file issues with feedback at {repo}.',
    ],
    makerTitle: 'About the Maker',
    maker: [
      "Hi, I'm Dong Nguyen, a solo developer. Riding shotgun with me is a crew of AI assistants: Claude, Gemini, Codex, and a few others. Together, we handle everything from the Rust-powered multiplayer server, zoning, and netcode to class design, lore, and this modest website.",
      "If you'd like to check out my other random side projects, drop by my GitHub at {github}. Found a bug (bound to be a few), got feedback, or just want to say hi? Feel free to reach out.",
      'Reach me at {email}',
    ],
    play: 'Play now',
  },
  story: {
    title: 'The story',
    lead: 'A dark fairy tale in eleven chapters: the saga behind the quests, as the world itself would tell it.',
    contents: 'Chapters',
    chapter: 'Chapter {n}',
    spoiler: 'It follows the main story of the game, so it tells what happens. Read it before you play, or after.',
    end: 'The page is not finished. Neither are you.',
    play: 'Walk it yourself',
  },
  classes: {
    title: 'The six classes',
    lead: 'Every hero is one of six classes. Each has its own resource, weapons and 15 to 23 skills on its skill tree, of which six go on your keys.',
    role: 'Role',
    resource: 'Resource',
    primary: 'Main attribute',
    weapons: 'Weapons',
    offhand: 'Off-hand',
    none: 'None',
    starts: 'Starts with',
    trunk: 'Trunk, for every branch',
    branches: 'Branches',
    branchesNote:
      'At level 15 a hero chooses one branch as its own. Until then the first skills of all three can be tried. It may also borrow up to two skills from a second one.',
    signature: 'Ultimate skills',
    allSkills: 'The whole skill tree',
    locked: 'Not open to players yet: the Cyborg is a story secret for now.',
    roles: {
      warden: 'Melee fighter and protector',
      emberwright: 'Ranged caster of fire, frost and storm',
      strider: 'Archer or knife fighter, fast on the feet',
      cyborg: 'Overpowered visitor from beyond the map',
      tamer: 'Commander of a pack of drawn beasts',
      glossator: 'Ranged scribe who marks and erases foes',
    },
  },
  guide: {
    title: 'How to play',
    lead: 'The things worth knowing, from your first steps on the square of Hearthmere to the last rift.',
    contents: 'On this page',
    sections: [
      {
        id: 'controls',
        title: 'Controls',
        paras: [
          'The game plays with keyboard and mouse, and with touch on a phone or tablet (held upright or sideways).',
        ],
        list: [
          '*Click* the ground to walk; click a creature to attack it, or a person to walk up and talk.',
          'Hold the *right mouse button* and drag to turn the view; the *wheel* zooms.',
          '*1 2 3 4 5 6* use the skills on your bar; *R* and *F* drink your tonics.',
          '*W A S D* or the arrow keys walk too, if you prefer the keyboard.',
          '*Space* evades: a quick roll out of harm.',
          '*E* talks, opens chests and doors, and picks the next line in a cutscene.',
          '*I* inventory, *C* character, *K* skill tree, *J* journal.',
          '*Enter* opens the chat. *Escape* closes a panel or opens the menu.',
        ],
      },
      {
        id: 'combat',
        title: 'Combat',
        paras: [
          'Each class runs on its own resource: Resolve (Warden), Heat (Emberwright), Breath (Strider), Rapport (Tamer), Wet Ink (Glossator) or Compute (Cyborg). Some are pools you build or regenerate and spend; Heat and Wet Ink fill as you cast and vent or dry when you pause.',
          'Every skill leaves its own ink effect, and ground hatching warns of incoming blows before they land (mustard for elites, red for others): step out of it or press Space. Elites and bosses show their rank in the world, hit harder and carry extra powers; bosses fight in phases.',
          'Levels give attribute points (C) and skill points (K). Learn skills and forks on the tree—multi-rank nodes show what the next point adds—and put six on your keys. Click a Sage to reset attributes, skills or mastery in one panel; it is free below level 20 (and once free after a skill update), and the mastery board grows your hero further later on.',
          'Every class except the Tamer can invite Herald Corvin to walk beside them in Chapter 1 (as guard, archer or mender). Tamers keep up to three companions, shaped by their branch, that scale with their own build and can send a companion to town to sell marked junk; Glossators can also draft sketch soldiers. An 11th equipment slot holds a mount for faster travel out of combat.',
        ],
        list: [],
      },
      {
        id: 'quests',
        title: 'Quests and the journal',
        paras: [
          'A “!” over someone means they have work for you; a “?” means they are waiting to hear from you. Your journal (J) has five tabs: Active, Story, Daily & weekly, Done, and Notebooks. Track a quest to see its steps on the screen and its places on the map.',
          'The main story runs in chapters, with cutscenes along the way, and higher zones and quests open as you reach their level gates (such as Larkmeadow and the Ghost Road at level 10). The bounty board in each town gives daily and weekly work. Attune waystones as you travel to teleport back from the map—free at a waystone, or for a gold fare anywhere else, except for outlaws.',
        ],
        list: [],
      },
      {
        id: 'party',
        title: 'Party, guild and chat',
        paras: [
          'Invite up to four friends into a party of five: you share experience, co-op quest packs and kill credit, and see each other on the map. Guilds have ranks and a tag over your name. At level 10 the first chapter ends with your sorting into one of three academy houses: Studio Chalk, Studio Graphite or Studio Sepia.',
          'House reputation unlocks rare and legendary studio stock at town smiths and alchemists, and holding territory grants house members local perks such as cheaper repairs for Studio Sepia or a legendary shop row for Studio Graphite.',
          'The chat has five tabs: Say (people near you), Party, Guild, Whisper and World. Type /w Name and your message to whisper.',
        ],
        list: [],
      },
      {
        id: 'pk',
        title: 'PK modes and red names',
        paras: [
          'Below level 20 nobody can fight you and you cannot fight players. After that you choose a PK mode. A switch to a fighting mode takes 10 seconds, and going back to Training needs 60 seconds of peace. Towns and markets are safe areas: no player can hurt another there.',
        ],
        list: [
          '*Training*: you fight nobody. A Massacre player or a vendetta hunter can still attack you in the open.',
          '*Party*: you can fight anyone outside your party who is not in Training.',
          '*Guild*: anyone outside your guild who is not in Training.',
          '*House*: players of the other academy houses who are not in Training.',
          '*Massacre*: anyone outside your party. Your name turns orange while you are in it.',
          '*Vendetta*: not a mode but a hunt. For gold, from level 30, you mark one named player for 30 minutes, whatever their mode.',
        ],
        after: [
          'Hitting a player who was not hostile to you makes you an *Aggressor* (orange) for a minute: anyone not in Training may then hit you back. An unlawful kill gives PK points. With points your name turns *red*; with five or more you are an *Outlaw* (dark red). A red name loses some experience and may drop worn gear when killed, town guards attack it, and merchants and the market clerk will not serve it. Points fade with time online, or through penance quests.',
        ],
      },
      {
        id: 'market',
        title: 'Market and mail',
        paras: [
          'Each realm has one market, at the market clerk in town. Listing an item costs a fee of 2% of the price (at least 10 gold), and a sale pays the seller the price less an 8% tax. You may have 20 items for sale; a listing that does not sell in 48 hours comes back.',
          'Everything the market moves arrives by mail: the item you bought, the gold you earned, the listing that came back. Take it at the mailbox in any town. Season rewards and event rewards come by mail too. Unclaimed mail is kept for 30 days.',
        ],
        list: [],
      },
      {
        id: 'crafting',
        title: 'Crafting and upgrades',
        paras: [
          'Gold, materials and tonics are your own and are picked up automatically as you walk close. Items a monster drops, and items a player throws out, are there for everyone: click or tap one to take it, and whoever takes it first owns it. Great drops—rare, legendary, unique and set gear—shine with a pencil beam on the ground, and in Settings you can filter drop labels by rarity and mark gear for your class.',
          'Salvage gear you do not need for materials, then take them to the town’s craftspeople. The smith crafts from recipes that unlock by chapter, upgrades items up to +10, imprints aspects from your Commonplace Book and rerolls a property. The jeweller adds sockets, sets gems in them and combines three gems into one of the next grade. Both panels show prices, odds and results.',
          'Upgrades to +5 and beyond can fail, and once an item is +7 a failure drops it a level, unless you use a ward. The crafting rates page has every chance and cost.',
        ],
        list: [],
      },
      {
        id: 'endgame',
        title: 'Dungeons, rifts and world bosses',
        paras: [
          'Every crypt and cave door leads into a dungeon filled with packs and a boss scaled to that zone’s level band, with a way-out pin on the map. From world tier III, elites and bosses drop keys that add powers to a dungeon’s monsters and better loot to its end.',
          'A rift is a gallery cut for one run, open from world tier III. Open it at the rift obelisk in town with a rift key: beat its monsters to fill the bar, then beat the guardian. Win within 15 minutes to earn a keystone, and keystone rifts go up to level 150, with ladders for the fastest. A free seeded weekly rift also gives everyone the same run each week, with a chest for your first clear and a ladder for the top ten solo times.',
          'Elites that kill you can become your nemesis—growing stronger and hunting you across the land until you bring them down for extra spoils—and rare Blot Thieves dart out of packs carrying gold, materials and gems if you catch them in time.',
          'World bosses come on a schedule: everyone who helps to bring one down rolls loot, once a day per boss, and its items lie there for whoever picks them up first. Lair bosses are summoned with rare materials, for you and your party.',
        ],
        list: [],
      },
      {
        id: 'tiers',
        title: 'World tiers',
        paras: [
          'Change your world tier at the statue in town. Each tier makes the monsters stronger and the rewards richer: *Adventurer*, then *Veteran* after a story quest, *Nightmare* at level 70 with sacred items, and *Torment* at level 99 with ancestral items.',
        ],
        list: [],
      },
      {
        id: 'events',
        title: 'Dailies, floods and notebooks',
        paras: [
          'The bounty board and the townsfolk have daily and weekly work. World events come round on a clock in the open world, such as a Spillover in Larkmeadow every few hours, the Inkwell rising there, or the Hanging in the Withy Fens on Sundays. A sign warns you before a world boss arrives.',
          'Every evening from 13:00 to 14:00 UTC (20:00–21:00 Vietnam time) is Golden hour: every kill pays 1.5× XP at every level, and the Inkwell rises twice in Larkmeadow at 13:15 and 13:40 UTC.',
          'Timed ink floods also sweep across whole regions for 30 minutes with denser packs, ink drops and ink chests—spend your ink drops before the flood drains away. Along the way, elites and dungeon or rift chests drop torn pages from three lore notebooks (*Bram’s Daybook*, *Margins of a Copybook* and *The Tideline Almanac*); complete a notebook in your Journal to earn its title.',
        ],
        list: [],
      },
      {
        id: 'seasons',
        title: 'Seasons',
        paras: [
          'A season lasts about three months. A seasonal hero starts at level 1 in a fresh realm with everyone else; the season journey gives gold and titles for its goals, and the ladders crown the fastest. When the season ends, seasonal heroes and their things move to the eternal realm, and a new page begins.',
        ],
        list: [],
      },
    ],
    play: 'Play now',
  },
  rates: {
    title: 'Crafting and upgrade rates',
    lead: 'Every number on this page is read from the game’s own data when the site is built, and a test fails if they ever disagree.',
    ilvlNote:
      'Gold costs depend on the item level: one column for each item level band, from the lowest item level it starts at.',
    ilvl: 'Item level {n}+',
    gold: 'Gold',
    materials: 'Materials',
    none: '—',
    upgradeTitle: 'Upgrading (smith)',
    upgradeLead:
      'An upgrade adds {pct}% to the item’s stats per level, up to +{max}. Once an item is +{drop}, a failed upgrade drops it one level; a {ward} keeps it where it is.',
    level: 'Upgrade',
    chance: 'Success',
    onFail: 'On failure',
    stays: 'Stays',
    dropsOne: 'Drops one level',
    socketsTitle: 'Sockets and gems (jeweller)',
    socketsLead:
      'Items can hold up to {max} sockets. Adding one costs a {material} and gold; taking a gem out costs gold by the gem’s grade. {n} gems of one grade combine into one of the next.',
    slot: 'Item slot',
    sockets: 'Sockets',
    addSocket: 'Add a socket',
    unsocket: 'Remove a gem',
    grade: 'Grade',
    combine: 'Combine into the next',
    gemsTitle: 'Gems',
    gem: 'Gem',
    inWeapon: 'In a weapon',
    inArmor: 'In armour',
    inJewelry: 'In jewellery',
    imprintTitle: 'Imprint and reroll (smith)',
    imprintLead:
      'Imprinting copies a legendary power onto an item. A reroll draws one property again; the second and later rerolls of the same item cost more.',
    rarity: 'Rarity',
    imprint: 'Imprint',
    reroll: 'First reroll',
    rerollAgain: 'Later rerolls',
    dropsTitle: 'What drops',
    dropsLead:
      'How many items a kill drops, and how rare each one is, by the monster’s rank and the world tier. Items below item level {ilvl} are never unique and more rarely legendary. A boss’s first item is always legendary, or unique {unique}% of the time.',
    rank: 'Monster',
    sure: 'Sure drops',
    extra: 'Chance of one more',
    tier: 'World tier',
    smartLoot: 'Smart loot: {pct}% of the gear that drops is made for your own class.',
    recipesTitle: 'Recipes (smith)',
    recipesLead: 'What the smith can craft, the item level it is made at, and what it costs.',
    recipe: 'Recipe',
    makes: 'Makes',
    itemLevel: 'Item level',
    slots: {
      weapon: 'One-handed weapon',
      weapon_2h: 'Two-handed weapon',
      offhand: 'Off-hand',
      helm: 'Helm',
      chest: 'Chest',
      gloves: 'Gloves',
      legs: 'Legs',
      boots: 'Boots',
      amulet: 'Amulet',
      ring: 'Ring',
    } as Record<string, string>,
    ranks: {
      normal: 'Normal',
      elite: 'Elite',
      boss: 'Boss',
      chest: 'Chest',
    } as Record<string, string>,
  },
  notice: {
    label: 'What this browser keeps',
    text: 'The Unfinished Hand keeps your sign-in session, language and settings in this browser. No ads, no tracking.',
    ok: 'OK',
  },
  privacy: {
    title: 'Privacy and cookies',
    lead: 'The Unfinished Hand is an open-source hobby demo. It keeps only what it needs to sign you in, remember your choices and run the test build.',
    cookiesTitle: 'Cookies and tracking',
    cookies: [
      'The game and these pages set no cookies. What your browser keeps for us is in its local storage, listed below.',
      'There are no ads, no analytics scripts and no tracking pixels. Fonts, pictures and code are served with the site: nothing is loaded from another company.',
    ],
    browserTitle: 'Kept in your browser',
    browserIntro: 'Each entry stays until it is replaced or you clear this site’s data in your browser.',
    cols: { name: 'Name', purpose: 'What it is for' },
    items: {
      lang: 'The language you picked.',
      notice: 'That you have closed the notice about what is stored.',
      access: 'Your sign-in session: proves to the server that it is you. Removed when you sign out.',
      refresh: 'Renews the session, so you stay signed in between visits. Removed when you sign out.',
      userId: 'The identifier of your account. Removed when you sign out.',
      email: 'The email address you last used, so the sign-in field is filled in.',
      deviceId: 'A random number for this browser, so each of your devices has its own session.',
      settings: 'Your sound, graphics and fullscreen settings, for this browser and for each account that used it.',
      hints: 'The hints each hero has put away.',
      tracked: 'The quest each hero is tracking.',
      muted: 'The players each hero has muted.',
      mended: 'A story choice of each hero, so it reads the same later.',
      respecHint: 'That a hero has been told once that free point resets at a Sage are about to end.',
      menuHint: 'That you have been shown how to open a player’s menu.',
      install:
        'That you have closed the guide to adding the game to your Home Screen, or installed the game, on this device.',
      touch:
        'The phone layout and camera view you chose on this device (compact HUD, hidden hero frame, skill button count, big button, camera view, minimap orientation and zoom). Never sent to your account.',
      camera:
        'The camera view, minimap orientation and zoom you chose with a mouse on this device. Never sent to your account.',
      loot: 'Which names of items on the ground you chose to show on this device, whether they hide by themselves after a drop, and whether gear for your class is marked. Never sent to your account.',
      hunt: 'How the auto hunt behaves on this device: its range, when it drinks tonics, which skills it casts, whether it picks up drops, which monsters it leaves alone, when it stops and what it does after a death. Never sent to your account.',
      chat: 'The chat channel you last wrote in, and whether the phone’s chat preview is folded, on this device.',
      perfReports: 'Whether this device sends anonymous performance data (Settings). Never sent to your account.',
      gfxWarmed:
        'On Windows, that this browser has prepared the game’s graphics once, so the loading screen stops saying so.',
      meshFigures:
        'Whether this device draws characters and creatures as baked 3D meshes when switched from the URL. Never sent to your account.',
      versionReload:
        'For this tab only (session storage): the version the page reloaded to during an update, so it reloads once and never in a loop.',
    },
    serverTitle: 'Kept on the server',
    server: [
      'Your account: email address or username, a one-way hash of your password if you set one, and your language.',
      'Your sign-in sessions and your acceptance of the terms, with the network (IP) address and browser type they came from. Addresses are also used to limit repeated sign-in attempts.',
      'Your game: heroes, items, friends, guilds, market listings, mail and reports.',
      'Chat messages, for 14 days, so that reports of abuse can be checked. A location you share in chat is part of that message: the zone and the spot you stood on when you shared it, never where you go after.',
      'The last 50 public chat lines of each zone, party and guild, and a line saying when a hero came online, so that players who join later can read them. A place nobody has spoken in for 7 days loses its lines. Whispers are never kept this way.',
      'Anonymous performance data, for 30 days, so we can make the game run better: how smoothly frames were drawn, how often the game or the connection hitched, your graphics settings and whether the game had to draw at the lowest one, the graphics card’s name, the browser and system family, the screen size and the zone. It carries a random number made for each visit, never your account, hero, email or network address. Turn it off in Settings.',
    ],
    othersTitle: 'Who else sees it',
    others: [
      'Nobody buys or receives your data for advertising. The companies that host the game and deliver its email handle what passes through them, such as your address when a sign-in code is sent.',
      'While you play, other signed-in players of your realm can see your hero in the online list: name, level, class, zone and party or guild. Where your hero stands is shown only to players in the same zone, who can see you there anyway. The server keeps this list in memory for a few seconds only.',
      'Your friends (heroes that became friends with yours through a friend request) see whether your hero is online, its level, class and the zone where it last saved. A friend request shows your hero’s name and level to the hero you sent it to. Removing a friend, or deleting your hero, removes it from both lists.',
      'To keep a quiet world from feeling empty, the game plays a few heroes of its own. To bring them near players, it reads which zone the heroes online are in, their level and where they stand, never their name or account, and keeps none of it.',
    ],
    choiceTitle: 'Your choices',
    choice: [
      'Sign out to remove the session from the browser. Clear this site’s data to remove everything listed above; you will need to sign in again, and the settings go back to their defaults.',
    ],
    contact: 'Questions about your data: write to {email}.',
  },
  video: {
    title: 'The game in a minute and a half',
    label: 'Intro video of The Unfinished Hand',
    caption:
      'A short tour with no voice and Vietnamese captions in the picture (the *CC* button adds an English translation): signing in, the six classes, fighting, the map, quests, a party, the market, a world boss and, at the end, how to turn, zoom and tilt the camera.',
    track: 'English (translation)',
    download: 'Your browser cannot play this video here: download it (MP4).',
  },
  alt: {
    hero: 'A hero in the pencil-drawn world of The Unfinished Hand',
    class: 'The {name}, drawn in the game',
    hud: 'The game screen with its skill bar, health and the minimap',
    panel: 'The {name} panel in the game',
    chapter: 'An illustration for chapter {n}: {title}',
  },
  shots: {
    'panel-journal': 'journal',
    'panel-skills': 'skill tree',
    'panel-bag': 'inventory',
    'panel-character': 'character',
    'panel-pk': 'PK mode',
    'panel-map': 'map',
    'panel-tier': 'world tier',
    'panel-market': 'market',
    'panel-rift': 'rift',
  } as Record<string, string>,
};

export type SiteText = typeof en;
