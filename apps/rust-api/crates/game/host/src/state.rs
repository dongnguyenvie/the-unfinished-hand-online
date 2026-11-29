use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use crossbeam_channel::Sender;
use rb_game_room::zone::AvatarRecord;
use rb_game_room::{ModeSpec, RoomDefaults};
use rb_game_shard::{ShardCtl, TickClock};

use crate::drain::Draining;
use crate::metrics::HostMetrics;
use crate::open_rooms::OpenRooms;
use crate::ports::Providers;
use crate::router::RoomRouter;
use crate::social::SocialHub;
use crate::zone::ZoneBook;

pub(crate) struct ShardRef {
    pub ctl: Sender<ShardCtl>,
    pub rooms: Arc<AtomicU32>,
    pub max_rooms: u32,
    /// `ShardConfig::max_zones`.
    pub max_zones: u32,
}

/// Shared by admission, the effects dispatcher, the heartbeat and admin.
pub(crate) struct HostState {
    pub server_id: String,
    pub region: String,
    pub public_url: String,
    pub modes: &'static [ModeSpec],
    pub room_defaults: RoomDefaults,
    pub providers: Providers,
    pub router: RoomRouter,
    pub shards: Vec<ShardRef>,
    pub draining: Draining,
    pub next_session: AtomicU64,
    pub metrics: HostMetrics,
    pub clock: TickClock,
    pub side: tokio::runtime::Handle,
    /// The last heartbeat reached the directory.
    pub directory_ok: std::sync::atomic::AtomicBool,
    /// The seats of this node's open rooms, published in the directory.
    pub open_rooms: OpenRooms,
    /// Loaded characters and live zone instances.
    pub zones: ZoneBook,
    /// Social bus subscriptions and the members they serve (P14).
    pub social: SocialHub,
    /// Where save records go back to (`ShardConfig::saves`); `None` without zone providers.
    pub save_pool: Option<Sender<Box<AvatarRecord>>>,
}

impl HostState {
    /// The shard with the fewest rooms that still has room.
    pub fn pick_shard(&self) -> Option<(u16, Sender<ShardCtl>)> {
        self.shards
            .iter()
            .enumerate()
            .filter(|(_, s)| s.rooms.load(Ordering::Relaxed) < s.max_rooms)
            .min_by_key(|(_, s)| s.rooms.load(Ordering::Relaxed))
            .map(|(i, s)| (i as u16, s.ctl.clone()))
    }

    /// [`Self::pick_shard`] among the shards below their `max_zones` zone rooms.
    pub fn pick_zone_shard(&self) -> Option<(u16, Sender<ShardCtl>)> {
        self.shards
            .iter()
            .enumerate()
            .filter(|(i, s)| {
                s.rooms.load(Ordering::Relaxed) < s.max_rooms
                    && self.zones.zones_on(*i as u16) < s.max_zones
            })
            .min_by_key(|(_, s)| s.rooms.load(Ordering::Relaxed))
            .map(|(i, s)| (i as u16, s.ctl.clone()))
    }

    /// A record back to the save pool (or freed here when the pool is full or absent).
    pub fn return_record(&self, rec: Box<AvatarRecord>) {
        if let Some(tx) = &self.save_pool {
            let _ = tx.try_send(rec);
        }
    }

    pub fn shard_ctl(&self, shard: u16) -> Option<&Sender<ShardCtl>> {
        self.shards.get(usize::from(shard)).map(|s| &s.ctl)
    }

    pub fn rooms(&self) -> u32 {
        self.shards
            .iter()
            .map(|s| s.rooms.load(Ordering::Relaxed))
            .sum()
    }

    pub fn capacity(&self) -> u32 {
        self.shards.iter().map(|s| s.max_rooms).sum()
    }
}
