//! Item rules, variety, gems, recipes, looks, rewards, notebooks, and achievements.

use std::collections::BTreeSet;

use rb_sim_content::common::{BaseSlot, ItemKind, Rarity};
use rb_sim_content::ids::{Kind, ZoneId};
use rb_sim_content::items::{
    CLOAK_SHAPE_MAX, FACE_SHAPE_MAX, HAIR_STYLE_MAX, ItemForm, LookKind, MAX_APPEARANCE_ROWS,
    MAX_ITEM_SETS, MAX_LOOKS,
};
use rb_sim_content::quests::Reward;
use rb_sim_content::world::{CounterReset, FlagScope, HOUSES};

use super::Ctx;

pub(super) fn item_rules(cx: &mut Ctx) {
    let r = &cx.db.item_rules;
    if !r.tiers.windows(2).all(|w| w[0].min_ilvl < w[1].min_ilvl) {
        cx.errs
            .push("content/item_rules.json: tiers rise by min_ilvl".to_owned());
    }
    let slots: BTreeSet<BaseSlot> = r.rare_second.iter().map(|(s, _)| *s).collect();
    if slots.len() != r.rare_second.len() {
        cx.errs
            .push("content/item_rules.json: rare_second lists a slot twice".to_owned());
    }
    // The forge (mmo.md §13.6). An avatar's drawn pieces carry their upgrade in 4 bits each.
    let f = &r.crafting;
    if !(1..=15).contains(&f.upgrade_chance.len()) || f.upgrade_chance.iter().any(|&c| c > 100) {
        cx.errs.push(
            "content/item_rules.json: crafting.upgrade_chance has 1 to 15 percentages".to_owned(),
        );
    }
    if f.upgrade_drop_at == 0
        || f.upgrade_gate_at == 0
        || f.upgrade_gate_chapter == 0
        || f.gem_combine_count == 0
    {
        cx.errs.push(
            "content/item_rules.json: crafting.upgrade_drop_at, upgrade_gate_at, upgrade_gate_chapter and gem_combine_count are at least 1"
                .to_owned(),
        );
    }
    if !(0.0..=1.0).contains(&f.upgrade_stat_pct) {
        cx.errs
            .push("content/item_rules.json: crafting.upgrade_stat_pct is in [0, 1]".to_owned());
    }
    // Mounts (mmo.md §13.3): a speed per rarity that rises, and rare drops of magic and better.
    let m = &r.mount;
    let rising = m.speed.windows(2).all(|w| w[0] < w[1]);
    if !rising || m.speed[0] <= 0.0 || m.speed[4] > 1.0 {
        cx.errs
            .push("content/item_rules.json: mount.speed rises by rarity, in (0, 1]".to_owned());
    }
    let chance = |c: f32| (0.0..=1.0).contains(&c);
    if !chance(m.elite_chance) || !chance(m.boss_chance) || !chance(m.own_chance) {
        cx.errs.push(
            "content/item_rules.json: mount.elite_chance, boss_chance and own_chance are in [0, 1]"
                .to_owned(),
        );
    }
    if let Some(p) = m.boss_pity {
        let never = cx
            .db
            .counters
            .get(p.counter.index())
            .is_some_and(|c| c.scope == FlagScope::Character && c.reset == CounterReset::Never);
        if !never || !(p.step > 0.0 && p.step <= 1.0) {
            cx.errs.push(
                "content/item_rules.json: mount.boss_pity names a character counter that never resets, and a step in (0, 1]"
                    .to_owned(),
            );
        }
    }
    let rarities: BTreeSet<Rarity> = m.drop_rarity.iter().map(|(r, _)| *r).collect();
    if m.drop_rarity.is_empty()
        || rarities.len() != m.drop_rarity.len()
        || m.drop_rarity
            .iter()
            .any(|&(r, w)| w == 0 || matches!(r, Rarity::Common | Rarity::Unique))
    {
        cx.errs.push(
            "content/item_rules.json: mount.drop_rarity weighs magic, rare and legendary once each"
                .to_owned(),
        );
    }
    // A mount has no combat stat: no damage, armour, implicit or hands, and no unique or set.
    let db = cx.db;
    for (i, b) in db.item_bases.rows().iter().enumerate() {
        let mount = b.kind == ItemKind::Mount;
        if mount != (b.slot == BaseSlot::Mount) {
            cx.err(
                Kind::ItemBase,
                i,
                &b.key,
                "a mount has kind and slot `mount`",
            );
        }
        if !mount && b.trim.is_some() {
            cx.err(Kind::ItemBase, i, &b.key, "only a mount has a `trim`");
        }
        if mount
            && (b.dmg.is_some()
                || b.armor.is_some()
                || b.speed.is_some()
                || b.hands.is_some()
                || b.weapon_type.is_some()
                || !b.implicit.is_empty())
        {
            cx.err(
                Kind::ItemBase,
                i,
                &b.key,
                "a mount has no type, hands, damage, speed, armor or implicit",
            );
        }
    }
    for (i, u) in db.uniques.rows().iter().enumerate() {
        if db
            .item_bases
            .get(u.base.index())
            .is_some_and(|b| b.kind == ItemKind::Mount)
        {
            cx.err(
                Kind::Unique,
                i,
                &u.key,
                "a unique power never sits on a mount",
            );
        }
    }
}

/// The slot, and for held things the type, that a silhouette family is drawn for.
const fn form_place(form: ItemForm) -> (BaseSlot, Option<&'static str>) {
    use BaseSlot as S;
    use ItemForm as F;
    match form {
        F::Sword | F::Sabre | F::Leafblade | F::Nib => (S::Weapon, Some("sword")),
        F::Axe | F::Hatchet | F::Crescent => (S::Weapon, Some("axe")),
        F::Mace | F::Stamp => (S::Weapon, Some("mace")),
        F::Greatsword | F::Ruler => (S::Weapon, Some("greatsword")),
        F::Greataxe | F::Scraper => (S::Weapon, Some("greataxe")),
        F::Staff | F::Brush | F::Lantern | F::Branch => (S::Weapon, Some("staff")),
        F::Wand | F::Quill | F::Chalkstick => (S::Weapon, Some("wand")),
        F::Shortbow | F::Longbow | F::Recurve => (S::Weapon, Some("bow")),
        F::Dagger | F::Burin => (S::Weapon, Some("dagger")),
        F::Cannon => (S::Weapon, Some("cannon")),
        F::Pinion => (S::Weapon, Some("quill")),
        F::Round | F::Kite | F::Tower | F::Palette => (S::Offhand, Some("shield")),
        F::Orb | F::Inkpot | F::Sketchbook => (S::Offhand, Some("focus")),
        F::Quiver | F::Tube => (S::Offhand, Some("quiver")),
        F::Inkwell => (S::Offhand, Some("inkwell")),
        F::Hood | F::Cap | F::Helm | F::Hat | F::Circlet => (S::Helm, None),
        F::Jerkin | F::Robe | F::Smock | F::Mail | F::Plate | F::Plating => (S::Chest, None),
        F::Gloves | F::Wraps | F::Gauntlets => (S::Gloves, None),
        F::Breeches | F::Greaves | F::Kilt => (S::Legs, None),
        F::Boots | F::Sandals | F::Sabatons => (S::Boots, None),
        F::Pendant | F::Locket | F::Charm => (S::Amulet, None),
        F::Band | F::Signet => (S::Ring, None),
        // The tamer's (docs/content/variety.md, Tamer).
        F::Lash => (S::Weapon, Some("lash")),
        F::Whistle => (S::Offhand, Some("whistle")),
        // Mounts (mmo.md §13.3).
        F::Steed | F::Stag | F::Quillbird => (S::Mount, None),
    }
}

/// Item forms, level bands, drop sources and sets (docs/content/variety.md).
pub(super) fn item_variety(cx: &mut Ctx) {
    let db = cx.db;
    // A source zone must be able to roll the band at all (its monsters are in `zone.band`).
    let meets = |zone: &ZoneId, lo: u8, hi: u8| {
        db.zones
            .get(zone.index())
            .is_some_and(|z| z.at.is_some() && lo <= z.band[1] && hi >= z.band[0])
    };
    if db.item_bases.len() > MAX_APPEARANCE_ROWS || db.uniques.len() > MAX_APPEARANCE_ROWS {
        cx.errs.push(format!(
            "content: at most {MAX_APPEARANCE_ROWS} item bases and uniques fit an avatar's appearance"
        ));
    }
    for (i, b) in db.item_bases.rows().iter().enumerate() {
        let (slot, kind) = form_place(b.form);
        if b.slot != slot || kind.is_some_and(|k| b.weapon_type.as_deref() != Some(k)) {
            cx.err(
                Kind::ItemBase,
                i,
                &b.key,
                "`form` is not for this slot and type",
            );
        }
        let [lo, hi] = b.levels;
        if lo == 0 || lo > hi || hi > 99 {
            cx.err(
                Kind::ItemBase,
                i,
                &b.key,
                "`levels` is [min, max] in 1..=99",
            );
        }
        if !b.zones.iter().all(|z| meets(z, lo, hi)) {
            cx.err(
                Kind::ItemBase,
                i,
                &b.key,
                "every source zone is placed and its band meets `levels`",
            );
        }
    }
    for (i, u) in db.uniques.rows().iter().enumerate() {
        if u.min_ilvl == 0 || u.min_ilvl > u.max_ilvl || u.max_ilvl > 99 {
            cx.err(
                Kind::Unique,
                i,
                &u.key,
                "`min_ilvl`..`max_ilvl` is in 1..=99",
            );
        }
        if !u.zones.iter().all(|z| meets(z, u.min_ilvl, u.max_ilvl)) {
            cx.err(
                Kind::Unique,
                i,
                &u.key,
                "every source zone is placed and its band meets the unique's levels",
            );
        }
    }
    if db.item_sets.len() > MAX_ITEM_SETS {
        cx.errs.push(format!(
            "content/item_sets.json: at most {MAX_ITEM_SETS} sets"
        ));
    }
    for (i, set) in db.item_sets.rows().iter().enumerate() {
        let mut slots = Vec::new();
        for u in db.uniques.rows() {
            if u.set.is_some_and(|s| s.index() == i)
                && let Some(b) = db.item_bases.get(u.base.index())
            {
                slots.push(b.slot);
            }
        }
        let rings = slots.iter().filter(|s| **s == BaseSlot::Ring).count();
        let distinct: BTreeSet<BaseSlot> = slots.iter().copied().collect();
        if !(2..=6).contains(&slots.len()) || slots.len() - distinct.len() > usize::from(rings == 2)
        {
            cx.err(
                Kind::ItemSet,
                i,
                &set.key,
                "a set has 2..=6 pieces that can be worn together",
            );
        }
        let mut last = 1;
        let rising = set.bonuses.iter().all(|b| {
            let ok = b.pieces > last && usize::from(b.pieces) <= slots.len();
            last = b.pieces;
            ok && !b.effects.is_empty()
        });
        if set.bonuses.is_empty() || !rising {
            cx.err(
                Kind::ItemSet,
                i,
                &set.key,
                "bonuses rise from 2 pieces up to the set's size, each with an effect",
            );
        }
    }
}

pub(super) fn gems(cx: &mut Ctx) {
    let db = cx.db;
    for (i, g) in db.gems.rows().iter().enumerate() {
        if !(1..=5).contains(&g.grade) {
            cx.err(Kind::Gem, i, &g.key, "grade must be 1..=5");
        }
        if let Some(next_id) = g.next {
            if let Some(next) = db.gems.get(next_id.index())
                && (next.grade != g.grade + 1 || next.kind != g.kind)
            {
                cx.err(
                    Kind::Gem,
                    i,
                    &g.key,
                    "next gem must be grade + 1 of the same kind",
                );
            }
        } else if g.grade < 5 {
            cx.err(Kind::Gem, i, &g.key, "grades 1..=4 must set `next`");
        }
    }
}

pub(super) fn recipes(cx: &mut Ctx) {
    let db = cx.db;
    for (i, r) in db.recipes.rows().iter().enumerate() {
        if r.ilvl[0] == 0 || r.ilvl[0] > r.ilvl[1] {
            cx.err(
                Kind::Recipe,
                i,
                &r.key,
                "ilvl must be [min, max] with 1 <= min <= max",
            );
        }
        if r.materials.is_empty() {
            cx.err(
                Kind::Recipe,
                i,
                &r.key,
                "recipe must require at least one material",
            );
        }
        if r.min_rep > 0 && r.house.is_none() {
            cx.err(Kind::Recipe, i, &r.key, "min_rep requires `house`");
        }
    }
}

/// The look word holds 8-bit ids and 3-bit shapes (`items::pack_look`); every house cosmetic
/// is a cloak, and each shape is one the renderer draws.
pub(super) fn looks(cx: &mut Ctx) {
    let db = cx.db;
    if db.looks.len() > MAX_LOOKS {
        cx.errs.push(format!(
            "content/looks: {} rows, the look word holds {MAX_LOOKS}",
            db.looks.len()
        ));
    }
    let mut house_cloaks = [0u8; HOUSES];
    for (i, l) in db.looks.rows().iter().enumerate() {
        let range = match l.kind {
            LookKind::Tunic | LookKind::Hair => 0..=0,
            LookKind::Face => 0..=FACE_SHAPE_MAX,
            LookKind::HairStyle => 0..=HAIR_STYLE_MAX,
            LookKind::Cloak => 1..=CLOAK_SHAPE_MAX,
        };
        if !range.contains(&l.shape) {
            cx.err(
                Kind::Look,
                i,
                &l.key,
                format!("shape is {}..={}", range.start(), range.end()),
            );
        }
        let Some(house) = l.house else { continue };
        if l.kind != LookKind::Cloak {
            cx.err(Kind::Look, i, &l.key, "a house cosmetic is a cloak");
        } else if let Some(n) = house_cloaks.get_mut(house.index()) {
            *n += 1;
            if *n > 1 {
                cx.err(Kind::Look, i, &l.key, "a house has one cloak");
            }
        }
    }
}

/// `chance` is 1..=100 % and `per_counter` scales an amount (xp, xp_pct, gold, an item).
pub(super) fn rewards(cx: &mut Ctx) {
    fn bad(r: &Reward) -> Option<&'static str> {
        match r {
            Reward::Chance { pct, reward } => {
                if *pct == 0 || *pct > 100 {
                    Some("a `chance` is 1..=100")
                } else {
                    bad(reward)
                }
            }
            Reward::PerCounter { reward, .. } => match reward.as_ref() {
                Reward::Xp(_) | Reward::XpPct(_) | Reward::Gold(_) | Reward::Item { .. } => None,
                _ => Some("`per_counter` scales xp, xp_pct, gold or an item"),
            },
            Reward::Choose(list) => list.iter().find_map(bad),
            _ => None,
        }
    }
    let db = cx.db;
    for (qi, q) in db.quests.rows().iter().enumerate() {
        if let Some(m) = q.rewards.iter().find_map(bad) {
            cx.err(Kind::Quest, qi, &q.key, m);
        }
    }
    for (i, e) in db.events.rows().iter().enumerate() {
        if let Some(m) = e.tiers.iter().flat_map(|t| &t.rewards).find_map(bad) {
            cx.err(Kind::Event, i, &e.key, m);
        }
    }
}

/// Notebooks (issue #195): at most `MAX_NOTEBOOKS`, each with 3..=8 unique page keys, its own
/// title (two notebooks never share one) and drop chances in 0..=1.
pub(super) fn notebooks(cx: &mut Ctx) {
    use rb_sim_content::world::{MAX_NOTEBOOKS, NOTEBOOK_PAGES_MAX, NOTEBOOK_PAGES_MIN};
    let db = cx.db;
    if db.notebooks.len() > MAX_NOTEBOOKS {
        cx.errs.push(format!(
            "content/notebooks.json: at most {MAX_NOTEBOOKS} notebooks"
        ));
    }
    let mut titles = BTreeSet::new();
    for (i, nb) in db.notebooks.rows().iter().enumerate() {
        if !(NOTEBOOK_PAGES_MIN..=NOTEBOOK_PAGES_MAX).contains(&nb.pages.len()) {
            cx.err(
                Kind::Notebook,
                i,
                &nb.key,
                format!("{NOTEBOOK_PAGES_MIN}..={NOTEBOOK_PAGES_MAX} pages"),
            );
        }
        let mut pages = BTreeSet::new();
        for p in &nb.pages {
            let key_ok = p.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
                && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            if !key_ok || !pages.insert(p.as_str()) {
                cx.err(
                    Kind::Notebook,
                    i,
                    &nb.key,
                    format!("page `{p}`: a unique key"),
                );
            }
        }
        if !titles.insert(nb.title.index()) {
            cx.err(
                Kind::Notebook,
                i,
                &nb.key,
                "another notebook gives this title",
            );
        }
        if [nb.elite, nb.chest]
            .iter()
            .any(|c| !(c.is_finite() && (0.0..=1.0).contains(c)))
        {
            cx.err(Kind::Notebook, i, &nb.key, "`elite` and `chest` are 0..=1");
        }
    }
}

/// Achievements (`content/achievements.json`, mmo.md §12.8): at most `MAX_ACHIEVEMENTS`, each
/// with a positive target, at least one reward (title or gold <= `ACHIEVEMENT_GOLD_MAX`), and no
/// two achievements sharing a title.
pub(super) fn achievements(cx: &mut Ctx) {
    use rb_sim_content::world::{
        ACHIEVEMENT_GOLD_MAX, AchievementGoalKind, MAX_ACHIEVEMENTS, MAX_BOOK_CHAPTERS,
        MAX_BOOK_MONSTERS, MAX_BOOK_UNIQUES,
    };
    let db = cx.db;
    for (table, rows, most) in [
        ("monsters", db.monsters.len(), MAX_BOOK_MONSTERS),
        ("uniques", db.uniques.len(), MAX_BOOK_UNIQUES),
        ("chapters", db.chapters.len(), MAX_BOOK_CHAPTERS),
    ] {
        if rows > most {
            cx.errs.push(format!(
                "content/{table}: the collection book tracks at most {most} rows"
            ));
        }
    }
    if db.achievements.len() > MAX_ACHIEVEMENTS {
        cx.errs.push(format!(
            "content/achievements.json: at most {MAX_ACHIEVEMENTS} achievements"
        ));
    }
    let mut titles = BTreeSet::new();
    for (i, a) in db.achievements.rows().iter().enumerate() {
        let target = a.goal.target();
        if target == 0 {
            cx.err(Kind::Achievement, i, &a.key, "goal target must be > 0");
        }
        if a.goal.kind == AchievementGoalKind::Level && target > 99 {
            cx.err(Kind::Achievement, i, &a.key, "level target must be <= 99");
        }
        if a.goal.kind == AchievementGoalKind::UpgradeLevel && target > 15 {
            cx.err(
                Kind::Achievement,
                i,
                &a.key,
                "upgrade_level target must be <= 15",
            );
        }
        if a.title.is_none() && a.gold == 0 {
            cx.err(
                Kind::Achievement,
                i,
                &a.key,
                "achievement needs a title or gold reward",
            );
        }
        if a.gold > ACHIEVEMENT_GOLD_MAX {
            cx.err(
                Kind::Achievement,
                i,
                &a.key,
                format!("gold reward exceeds {ACHIEVEMENT_GOLD_MAX}"),
            );
        }
        if let Some(t) = a.title
            && !titles.insert(t.index())
        {
            cx.err(
                Kind::Achievement,
                i,
                &a.key,
                "another achievement gives this title",
            );
        }
    }
}
