//! The online list (mmo.md §11.6): who is in the world on any game node, read from the nodes'
//! `mmo:roster:*`. The positions of heroes in the caller's own zone instance only, for "Go to".

use rb_game_ticket::mmo::RosterEntryDto;
use rb_kernel_core::AppError;

use super::UseCases;
use crate::domain::ZonesError;

/// At most this many rows: the realm is small; a larger one shows the first (same zone first).
pub const ONLINE_MAX: usize = 200;

/// One other hero in the world.
#[derive(Debug, Clone, PartialEq)]
pub struct OnlinePlayer {
    pub character_id: String,
    pub name: String,
    pub class: String,
    pub level: u16,
    pub zone_key: String,
    /// In the caller's zone instance: `pos` is where they were a few seconds ago.
    pub same_zone: bool,
    pub pos: Option<(f32, f32)>,
    pub party: bool,
    pub guild: bool,
    pub guild_tag: String,
}

/// The caller's own row and the others of its realm.
#[derive(Debug, Clone, PartialEq)]
pub struct OnlineList {
    pub zone_key: String,
    pub players: Vec<OnlinePlayer>,
}

impl UseCases {
    /// What the game nodes' zones accept (`GET /mmo/version`); `None` while none is up.
    pub async fn server_versions(&self) -> Result<Option<super::ServerVersions>, AppError> {
        self.picker.versions().await
    }

    /// Heroes online in the realm of `character_id`, which must be the member's and in the world.
    pub async fn online(&self, user_id: &str, character_id: &str) -> Result<OnlineList, AppError> {
        let mut all: Vec<RosterEntryDto> = Vec::new();
        for r in self.picker.rosters().await? {
            all.extend(r.players);
        }
        Ok(list_for(user_id, character_id, all)?)
    }
}

/// The list as `character_id` of `user_id` sees it (pure; a character on two nodes counts once).
pub fn list_for(
    user_id: &str,
    character_id: &str,
    mut all: Vec<RosterEntryDto>,
) -> Result<OnlineList, ZonesError> {
    let me = all
        .iter()
        .find(|e| e.character_id == character_id && e.user_id == user_id)
        .cloned()
        .ok_or(ZonesError::NotFound)?;
    all.sort_by(|a, b| a.character_id.cmp(&b.character_id));
    all.dedup_by(|a, b| a.character_id == b.character_id);
    let same = |a: &Option<String>, b: &Option<String>| a.is_some() && a == b;
    let mut players: Vec<OnlinePlayer> = all
        .into_iter()
        .filter(|e| e.realm == me.realm && e.character_id != me.character_id)
        .map(|e| {
            let same_zone = e.instance == me.instance;
            OnlinePlayer {
                party: same(&e.party, &me.party),
                guild: same(&e.guild, &me.guild),
                pos: same_zone.then_some((e.x, e.z)),
                same_zone,
                character_id: e.character_id,
                name: e.name,
                class: e.class,
                level: e.level,
                zone_key: e.zone_key,
                guild_tag: e.guild_tag,
            }
        })
        .collect();
    // Same zone instance first, then the same zone (another channel), then by name.
    players.sort_by(|a, b| {
        (
            !a.same_zone,
            a.zone_key != me.zone_key,
            a.name.to_lowercase(),
        )
            .cmp(&(
                !b.same_zone,
                b.zone_key != me.zone_key,
                b.name.to_lowercase(),
            ))
    });
    players.truncate(ONLINE_MAX);
    Ok(OnlineList {
        zone_key: me.zone_key,
        players,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn entry(id: &str, name: &str, zone: &str, instance: &str) -> RosterEntryDto {
        RosterEntryDto {
            character_id: id.into(),
            user_id: format!("u-{id}"),
            name: name.into(),
            class: "warden".into(),
            level: 3,
            realm: 0,
            zone_key: zone.into(),
            instance: instance.into(),
            x: 1.0,
            z: 2.0,
            party: None,
            guild: None,
            guild_tag: String::new(),
        }
    }

    #[test]
    fn same_zone_first_positions_only_there() {
        let mut me = entry("a", "Me", "ow:0:0", "i1");
        me.party = Some("p".into());
        let mut b = entry("b", "Zed", "ow:0:0", "i1");
        b.party = Some("p".into());
        let c = entry("c", "Ann", "ow:1:0", "i2");
        let d = entry("d", "Bo", "ow:0:0", "i3");
        let mut other_realm = entry("e", "Far", "ow:0:0", "i1");
        other_realm.realm = 1;
        let list = list_for("u-a", "a", vec![c, me, d, b.clone(), b, other_realm]).unwrap();
        let names: Vec<&str> = list.players.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Zed", "Bo", "Ann"]);
        assert!(list.players[0].party && list.players[0].pos.is_some());
        assert!(list.players[1].pos.is_none() && !list.players[1].same_zone);
    }

    #[test]
    fn not_the_members_character() {
        let me = entry("a", "Me", "ow:0:0", "i1");
        assert_eq!(list_for("u-x", "a", vec![me]), Err(ZonesError::NotFound));
    }
}
