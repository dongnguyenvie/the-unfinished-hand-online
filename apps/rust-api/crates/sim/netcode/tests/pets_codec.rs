//! The `PETS` section of `OwnerState`: its size is counted before it is written.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use rb_sim_netcode::zone::{
    OWNER_STATE_MAX, OwnerCompanion, OwnerPet, OwnerPets, OwnerState, owner_sections,
};

/// The header, the three head bytes, three roster entries and the story companion.
const BYTES: usize = 6 + 3 + 3 * 10 + 11;

#[test]
fn the_largest_pets_section_fills_a_buffer_of_exactly_its_size() {
    let entry = OwnerPet {
        id: 2240,
        pet: 3,
        hp: 255,
        bond: 20,
        ready: u32::MAX,
    };
    let state = OwnerState {
        pets: OwnerPets {
            order: u8::MAX,
            slots: 3,
            formation: 2,
            entries: [entry; 3],
            companion: OwnerCompanion {
                flags: u8::MAX,
                role: 2,
                picks: u8::MAX,
                free: 5,
                hp: 255,
                weapon: 255,
                relic: 255,
                ready: u32::MAX,
            },
        },
        ..OwnerState::default()
    };
    let mut exact = [0u8; BYTES];
    assert_eq!(state.encode(owner_sections::PETS, &mut exact), Ok(BYTES));
    let mut client = OwnerState::default();
    client.apply(&exact).unwrap();
    assert_eq!(client.pets, state.pets);
    // A byte short is refused before anything is written past the end.
    let mut short = [0u8; BYTES - 1];
    assert!(state.encode(owner_sections::PETS, &mut short).is_err());
    let mut whole = [0u8; OWNER_STATE_MAX];
    assert_eq!(state.encode(owner_sections::PETS, &mut whole), Ok(BYTES));
}
