//! Character and guild identifiers, names, looks, and purse clamping.

use rb_game_ticket::mmo::LookDto;
use rb_sim_content::ContentDb;
use rb_sim_content::items::pack_look;
use rb_sim_netcode::zone::NAME_MAX;

pub(crate) fn parse_id(s: &str) -> Result<[u8; 16], String> {
    uuid::Uuid::parse_str(s)
        .map(|u| *u.as_bytes())
        .map_err(|_| format!("bad uuid {s:?}"))
}

pub(in crate::zone) fn id_string(id: &[u8; 16]) -> String {
    uuid::Uuid::from_bytes(*id).hyphenated().to_string()
}

/// FNV-1a 64 of `s`, never 0: the sim's stable number for a character or a guild.
pub(super) fn stable_key(s: &str) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for b in s.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3);
    }
    h.max(1)
}

/// The avatar's look word (`items::pack_look`). An unknown or empty key is the default; a
/// member of a house wears its cloak instead of the one picked at creation.
pub(super) fn look_word(db: &ContentDb, look: &LookDto, house: Option<u8>) -> u32 {
    let id = |key: &str| db.looks.find(key).map(|i| i as u16);
    let shape = |key: &str| db.looks.find(key).map_or(0, |i| db.looks.rows()[i].shape);
    let house_cloak = house.and_then(|h| {
        db.looks
            .rows()
            .iter()
            .position(|l| l.house.is_some_and(|id| id.index() == usize::from(h)))
    });
    pack_look(
        id(&look.tunic).unwrap_or(0),
        id(&look.hair).unwrap_or(0),
        house_cloak.map(|i| i as u16).or_else(|| id(&look.cloak)),
        shape(&look.face),
        shape(&look.hair_style),
    )
}

/// `name` cut at `NAME_MAX` bytes on a char boundary.
pub(super) fn name_bytes(name: &str) -> ([u8; NAME_MAX], u8) {
    let mut n = name.len().min(NAME_MAX);
    while !name.is_char_boundary(n) {
        n -= 1;
    }
    let mut out = [0; NAME_MAX];
    out[..n].copy_from_slice(&name.as_bytes()[..n]);
    (out, n as u8)
}

/// The part of the saved gold the zone carries.
pub(super) fn purse(gold: u64) -> u32 {
    u32::try_from(gold).unwrap_or(u32::MAX)
}
