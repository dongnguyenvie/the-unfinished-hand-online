//! The use cases, one per file, on the ports of [`ports`].

mod enter;
mod place;
pub mod ports;
mod state;
mod transfer;

use std::sync::Arc;

use rb_kernel_core::Clock;
use rb_kernel_db::Db;
use rb_kernel_http::{GuardState, Guards};

pub use self::enter::{EnterRequest, Entered};
pub use self::ports::{
    CharacterLeases, InstanceRow, InstanceStore, Lease, NewInstance, PickedServer, ServerPicker,
    ZoneDirectory, ZoneTicketMinter,
};
pub use self::transfer::TransferRequest;
/// The lease's handoff type, for the `rb_app` adapter (which does not name game crates).
pub use rb_game_ticket::mmo::{CharacterDto, CharacterSaveDto};

/// The components every use case shares.
pub struct UseCases {
    pub(crate) leases: Arc<dyn CharacterLeases>,
    pub(crate) instances: Arc<dyn InstanceStore>,
    pub(crate) directory: Arc<dyn ZoneDirectory>,
    pub(crate) picker: Arc<dyn ServerPicker>,
    pub(crate) minter: Arc<dyn ZoneTicketMinter>,
    pub(crate) db: Db,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) guards: Arc<Guards>,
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
    pub directory: Arc<dyn ZoneDirectory>,
    pub picker: Arc<dyn ServerPicker>,
    pub minter: Arc<dyn ZoneTicketMinter>,
}

impl UseCases {
    pub fn new(p: Ports, db: Db, clock: Arc<dyn Clock>, guards: Arc<Guards>) -> Self {
        Self {
            leases: p.leases,
            instances: p.instances,
            directory: p.directory,
            picker: p.picker,
            minter: p.minter,
            db,
            clock,
            guards,
        }
    }
}
