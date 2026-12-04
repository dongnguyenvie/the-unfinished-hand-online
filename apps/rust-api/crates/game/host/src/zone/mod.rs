//! Zone rooms on the host (mmo.md §4.3–§4.5, §6.3): admission with a loaded character, the
//! save path out of the pool, presence and the `game:zone:<id>` heartbeat.

mod admit;
mod book;
mod build;
pub(crate) mod convert;
mod effects;
#[cfg(test)]
mod failed_tests;
#[cfg(test)]
mod old_save_tests;
mod quests;

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use rb_game_ticket::directory::{SERVER_TTL_S, ZoneInstanceDto};
use rb_game_ticket::mmo::{
    CharacterDto, CharacterSaveDto, ONLINE_REFRESH_S, ONLINE_TTL_S, ROSTER_TTL_S, RosterDto,
    RosterEntryDto, ZoneKey,
};
use rb_sim_netcode::MatchId;

pub(crate) use self::effects::handle;
use crate::state::HostState;

/// A character and lease the node loaded: the base every save of it is merged on.
struct Loaded {
    dto: Arc<CharacterDto>,
    instance: MatchId,
    online: bool,
    /// The last `ZoneEffect::Seen` (the saved spot and level until then), for the roster.
    x: f32,
    z: f32,
    level: u16,
}

/// A zone room this node runs.
struct Instance {
    shard: u16,
    zone_key: String,
    realm: u16,
    players: u32,
    capacity: u32,
    closing: bool,
}

/// Character and instance bookkeeping of the side runtime (never touched by a shard).
#[derive(Default)]
pub(crate) struct ZoneBook {
    chars: Mutex<HashMap<([u8; 16], u64), Loaded>>,
    instances: Mutex<HashMap<MatchId, Instance>>,
    /// Saves spawned and not yet queued: the node waits for them before it stops.
    saves_in_flight: AtomicU32,
    /// The first half of a trade's pair of saves, by trade id, until the second arrives (the
    /// room sends them back to back).
    pairs: Mutex<HashMap<u64, CharacterSaveDto>>,
    /// Leases whose `Leave`/`Drain` handoff is being written: their presence goes offline only
    /// after it (P14), so a `/enter` that waits for the kick finds the handoff (M18).
    handoffs: Mutex<HashMap<([u8; 16], u64), Handoff>>,
}

/// Handoff writes of a lease in flight, and the presence ids to clear after the last.
#[derive(Default)]
struct Handoff {
    writing: u32,
    offline: Option<Ids>,
}

type Ids = (String, String);

impl ZoneBook {
    fn chars(&self) -> std::sync::MutexGuard<'_, HashMap<([u8; 16], u64), Loaded>> {
        self.chars.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn instances(&self) -> std::sync::MutexGuard<'_, HashMap<MatchId, Instance>> {
        self.instances
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn loaded(&self, key: ([u8; 16], u64), dto: Arc<CharacterDto>, instance: MatchId) {
        let mut chars = self.chars();
        // A reconnect with the same lease keeps the entry (and its online flag).
        let (x, z, level) = (dto.state.pos_x, dto.state.pos_z, dto.state.level);
        chars.entry(key).or_insert(Loaded {
            dto,
            instance,
            online: false,
            x,
            z,
            level,
        });
    }

    fn base(&self, key: &([u8; 16], u64)) -> Option<Arc<CharacterDto>> {
        self.chars().get(key).map(|l| l.dto.clone())
    }

    /// The loaded base of `character` in `instance` (a trade partner, any lease).
    fn base_in(&self, character: &[u8; 16], instance: MatchId) -> Option<Arc<CharacterDto>> {
        self.chars()
            .iter()
            .filter(|((c, _), l)| c == character && l.instance == instance)
            .max_by_key(|((_, e), _)| *e)
            .map(|(_, l)| l.dto.clone())
    }

    /// Parks the first half of trade `id`, or returns both halves (first, second).
    fn pair_half(
        &self,
        id: u64,
        half: CharacterSaveDto,
    ) -> Option<(CharacterSaveDto, CharacterSaveDto)> {
        let mut pairs = self.pairs.lock().unwrap_or_else(PoisonError::into_inner);
        match pairs.remove(&id) {
            Some(first) => Some((first, half)),
            None => {
                pairs.insert(id, half);
                None
            }
        }
    }

    /// Marks the character online; its ids for the presence keys.
    fn entered(&self, key: &([u8; 16], u64)) -> Option<Ids> {
        let mut chars = self.chars();
        let l = chars.get_mut(key)?;
        let first = !l.online;
        l.online = true;
        let ids = (l.dto.character_id.clone(), l.dto.user_id.clone());
        let instance = l.instance;
        drop(chars);
        if first && let Some(inst) = self.instances().get_mut(&instance) {
            inst.players += 1;
        }
        Some(ids)
    }

    /// Forgets a lease. The ids to clear from presence, when no other lease of the character
    /// is loaded here.
    fn left(&self, key: &([u8; 16], u64)) -> Option<Ids> {
        let mut chars = self.chars();
        let l = chars.remove(key)?;
        let other = chars.keys().any(|(c, _)| *c == key.0);
        drop(chars);
        if l.online
            && let Some(inst) = self.instances().get_mut(&l.instance)
        {
            inst.players = inst.players.saturating_sub(1);
        }
        (!other && l.online).then(|| (l.dto.character_id.clone(), l.dto.user_id.clone()))
    }

    /// A `Leave`/`Drain` handoff of the lease is being written.
    pub(crate) fn handoff_started(&self, key: ([u8; 16], u64)) {
        let mut h = self.handoffs.lock().unwrap_or_else(PoisonError::into_inner);
        h.entry(key).or_default().writing += 1;
    }

    /// The handoff is written: the presence ids to clear now, when the lease left meanwhile.
    fn handoff_done(&self, key: &([u8; 16], u64)) -> Option<Ids> {
        let mut h = self.handoffs.lock().unwrap_or_else(PoisonError::into_inner);
        let e = h.get_mut(key)?;
        e.writing = e.writing.saturating_sub(1);
        if e.writing > 0 {
            return None;
        }
        h.remove(key).and_then(|e| e.offline)
    }

    /// [`Self::left`], but presence waits for a handoff still being written: `None` then, and
    /// [`Self::handoff_done`] hands the ids back.
    fn left_after_handoff(&self, key: &([u8; 16], u64)) -> Option<Ids> {
        let ids = self.left(key)?;
        let mut h = self.handoffs.lock().unwrap_or_else(PoisonError::into_inner);
        match h.get_mut(key) {
            Some(e) => {
                e.offline = Some(ids);
                None
            }
            None => Some(ids),
        }
    }

    /// Every lease of `character` loaded here: (epoch, instance, shard).
    pub(crate) fn leases_of(&self, character: &[u8; 16]) -> Vec<(u64, MatchId, u16)> {
        let chars = self.chars();
        let instances = self.instances();
        chars
            .iter()
            .filter(|((c, _), _)| c == character)
            .filter_map(|((_, e), l)| Some((*e, l.instance, instances.get(&l.instance)?.shard)))
            .collect()
    }

    /// The shard of `instance`.
    pub(crate) fn shard_of(&self, instance: MatchId) -> Option<u16> {
        self.instances().get(&instance).map(|i| i.shard)
    }

    /// A join that never reached the world: forget the lease unless it is live.
    fn join_failed(&self, key: &([u8; 16], u64)) {
        let mut chars = self.chars();
        if chars.get(key).is_some_and(|l| !l.online) {
            chars.remove(key);
        }
    }

    fn opened(&self, id: MatchId, shard: u16, zone_key: String, realm: u16, capacity: u32) {
        self.instances().insert(
            id,
            Instance {
                shard,
                zone_key,
                realm,
                players: 0,
                capacity,
                closing: false,
            },
        );
    }

    /// The room is gone: every lease loaded for it, for presence (a lease whose handoff is
    /// still being written goes offline after it).
    fn closed(&self, id: MatchId) -> Vec<Ids> {
        self.instances().remove(&id);
        let mut out = Vec::new();
        let mut handoffs = self.handoffs.lock().unwrap_or_else(PoisonError::into_inner);
        self.chars().retain(|key, l| {
            if l.instance != id {
                return true;
            }
            if l.online {
                let ids = (l.dto.character_id.clone(), l.dto.user_id.clone());
                match handoffs.get_mut(key) {
                    Some(h) => h.offline = Some(ids),
                    None => out.push(ids),
                }
            }
            false
        });
        out
    }

    pub(crate) fn zone_key(&self, id: MatchId) -> Option<String> {
        self.instances().get(&id).map(|i| i.zone_key.clone())
    }

    /// Every room of `(zone_key, realm)` here: (instance, shard).
    pub(crate) fn rooms_of(&self, zone_key: &str, realm: u16) -> Vec<(MatchId, u16)> {
        self.instances()
            .iter()
            .filter(|(_, i)| i.zone_key == zone_key && i.realm == realm)
            .map(|(id, i)| (*id, i.shard))
            .collect()
    }

    pub(crate) fn zone_meta(&self, id: MatchId) -> Option<(String, u16)> {
        self.instances()
            .get(&id)
            .map(|i| (i.zone_key.clone(), i.realm))
    }

    pub(crate) fn zones_on(&self, shard: u16) -> u32 {
        self.instances()
            .values()
            .filter(|i| i.shard == shard)
            .count() as u32
    }

    pub(crate) fn save_started(&self) {
        self.saves_in_flight.fetch_add(1, Ordering::AcqRel);
    }

    pub(crate) fn save_done(&self) {
        self.saves_in_flight.fetch_sub(1, Ordering::AcqRel);
    }

    /// Saves spawned and not yet queued (the shutdown waits for 0).
    pub(crate) fn saves_in_flight(&self) -> u32 {
        self.saves_in_flight.load(Ordering::Acquire)
    }

    pub(crate) fn drain(&self) {
        for i in self.instances().values_mut() {
            i.closing = true;
        }
    }

    /// A room reported where the lease's avatar is (`ZoneEffect::Seen`).
    fn seen(&self, key: &([u8; 16], u64), x: f32, z: f32, level: u8) {
        if let Some(l) = self.chars().get_mut(key) {
            l.x = x;
            l.z = z;
            l.level = u16::from(level);
        }
    }

    /// Every character in the world here (§11.6), with the party, guild and tag of `marks`.
    fn roster(&self, marks: &crate::social::Marks) -> Vec<RosterEntryDto> {
        let chars = self.chars();
        let instances = self.instances();
        let mut newest: HashMap<[u8; 16], (u64, &Loaded)> = HashMap::new();
        for ((c, e), l) in chars.iter().filter(|(_, l)| l.online) {
            if newest.get(c).is_none_or(|(was, _)| *was < *e) {
                newest.insert(*c, (*e, l));
            }
        }
        newest
            .iter()
            .filter_map(|(c, (_, l))| {
                let inst = instances.get(&l.instance)?;
                let (party, guild, guild_tag) = marks.get(c).cloned().unwrap_or_default();
                Some(RosterEntryDto {
                    character_id: l.dto.character_id.clone(),
                    user_id: l.dto.user_id.clone(),
                    name: l.dto.name.clone(),
                    class: l.dto.class.clone(),
                    level: l.level,
                    realm: inst.realm,
                    zone_key: inst.zone_key.clone(),
                    instance: uuid::Uuid::from_bytes(l.instance.0)
                        .hyphenated()
                        .to_string(),
                    x: l.x,
                    z: l.z,
                    party,
                    guild,
                    guild_tag,
                })
            })
            .collect()
    }

    fn online(&self) -> Vec<Ids> {
        self.chars()
            .values()
            .filter(|l| l.online)
            .map(|l| (l.dto.character_id.clone(), l.dto.user_id.clone()))
            .collect()
    }
}

/// Soft cap: two thirds of the hard cap (80 of 120, §0).
const fn soft_cap(capacity: u32) -> u32 {
    let s = capacity * 2 / 3;
    if s == 0 { 1 } else { s }
}

/// Soft cap: two thirds of the hard cap for overworld rooms, full cap for dungeons/raids, or the
/// event's `max_players` for event instances.
fn soft_cap_for(zone_key: &str, capacity: u32) -> u32 {
    match ZoneKey::parse(zone_key) {
        Some(ZoneKey::Event { max_players, .. }) => {
            u32::from(max_players).clamp(1, capacity.max(1))
        }
        Some(ZoneKey::Dungeon { .. } | ZoneKey::Lair { .. } | ZoneKey::Rift { .. }) => {
            capacity.max(1)
        }
        _ => {
            #[cfg(feature = "debug-tools")]
            if let Some(c) = crate::debug::zone_soft_cap() {
                return c.clamp(1, capacity.max(1));
            }
            soft_cap(capacity)
        }
    }
}

/// `game:zone:<id>` for every zone room, and every [`ONLINE_REFRESH_S`] the presence keys.
pub(crate) async fn beat(h: &HostState, beat: u64) {
    let Some(z) = h.providers.zones.as_ref() else {
        return;
    };
    let now = (h.providers.unix_ms)();
    let draining = h.draining.get();
    let loads: Vec<(MatchId, ZoneInstanceDto)> = h
        .zones
        .instances()
        .iter()
        .map(|(id, i)| {
            let cap = match ZoneKey::parse(&i.zone_key) {
                Some(ZoneKey::Event { max_players, .. }) => {
                    u32::from(max_players).clamp(1, i.capacity.max(1))
                }
                _ => i.capacity,
            };
            let load = ZoneInstanceDto {
                players: i.players,
                capacity: cap,
                soft_cap: soft_cap_for(&i.zone_key, i.capacity),
                accepting: !i.closing && !draining,
                step_p99_us: h.metrics.zone_step_p99(i.shard),
                updated_unix_ms: now,
            };
            (*id, load)
        })
        .collect();
    let ttl = Duration::from_secs(SERVER_TTL_S);
    for (id, load) in &loads {
        if let Err(e) = h
            .providers
            .directory
            .zone_instance(id, Some(load), ttl)
            .await
        {
            tracing::warn!(error = %e, "zone heartbeat failed");
        }
    }
    let roster = RosterDto {
        server_id: h.server_id.clone(),
        players: h.zones.roster(&h.social.marks()),
        updated_unix_ms: now,
    };
    if let Err(e) = z
        .presence
        .roster(&roster, Duration::from_secs(ROSTER_TTL_S))
        .await
    {
        tracing::warn!(error = %e, "roster write failed");
    }
    let every = (ONLINE_REFRESH_S / rb_game_ticket::directory::HEARTBEAT_S).max(1);
    if beat.is_multiple_of(every) {
        let ttl = Duration::from_secs(ONLINE_TTL_S);
        for (c, u) in h.zones.online() {
            if let Err(e) = z.presence.online(&c, &u, ttl).await {
                tracing::warn!(error = %e, "presence refresh failed");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::soft_cap;

    #[test]
    fn soft_cap_is_two_thirds() {
        assert_eq!(soft_cap(120), 80);
        assert_eq!(soft_cap(1), 1);
    }
}
