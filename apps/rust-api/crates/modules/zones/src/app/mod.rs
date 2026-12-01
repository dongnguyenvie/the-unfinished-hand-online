//! The use cases, one per file, on the ports of [`ports`].

mod arena;
mod enter;
mod online;
mod place;
pub mod ports;
mod state;
mod transfer;
mod war;

use std::sync::Arc;

use rb_kernel_core::Clock;
use rb_kernel_db::Db;
use rb_kernel_http::{GuardState, Guards};

pub use self::arena::ArenaEnterRequest;
pub use self::enter::{EnterRequest, Entered};
pub use self::online::{ONLINE_MAX, OnlineList, OnlinePlayer};
pub use self::ports::{
    CharacterLeases, DueWar, HouseCup, InstanceRow, InstanceStore, Lease, LockedWar, NewInstance,
    PickedServer, ServerPicker, ServerVersions, TerritoryStore, ZoneDirectory, ZoneTicketMinter,
};
pub use self::transfer::TransferRequest;
/// The lease's handoff type, for the `rb_app` adapter (which does not name game crates).
pub use rb_game_ticket::mmo::{CharacterDto, CharacterSaveDto};

/// The components every use case shares.
pub struct UseCases {
    pub(crate) leases: Arc<dyn CharacterLeases>,
    pub(crate) instances: Arc<dyn InstanceStore>,
    pub(crate) territories: Arc<dyn TerritoryStore>,
    pub(crate) cup: Arc<dyn HouseCup>,
    pub(crate) directory: Arc<dyn ZoneDirectory>,
    pub(crate) picker: Arc<dyn ServerPicker>,
    pub(crate) minter: Arc<dyn ZoneTicketMinter>,
    pub(crate) db: Db,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) guards: Arc<Guards>,
    /// `MMO_LOGIN_ANNOUNCE`: a fresh login is announced in World (§11.1).
    pub(crate) login_announce: bool,
}

impl GuardState for UseCases {
    fn guards(&self) -> &Guards {
        &self.guards
    }
}

/// The ports a [`UseCases`] runs on.
pub struct Ports {
    pub leases: Arc<dyn CharacterLeases>,
    pub instances: Arc<dyn InstanceStore>,
    pub territories: Arc<dyn TerritoryStore>,
    pub cup: Arc<dyn HouseCup>,
    pub directory: Arc<dyn ZoneDirectory>,
    pub picker: Arc<dyn ServerPicker>,
    pub minter: Arc<dyn ZoneTicketMinter>,
}

impl UseCases {
    pub fn new(p: Ports, db: Db, clock: Arc<dyn Clock>, guards: Arc<Guards>) -> Self {
        Self {
            leases: p.leases,
            instances: p.instances,
            territories: p.territories,
            cup: p.cup,
            directory: p.directory,
            picker: p.picker,
            minter: p.minter,
            db,
            clock,
            guards,
            login_announce: true,
        }
    }

    /// Turns the World login line off (`MMO_LOGIN_ANNOUNCE=false`).
    #[must_use]
    pub fn with_login_announce(mut self, on: bool) -> Self {
        self.login_announce = on;
        self
    }
}
