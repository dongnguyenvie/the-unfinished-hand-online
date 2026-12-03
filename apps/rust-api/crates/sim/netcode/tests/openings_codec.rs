//! The openings block of the `PURSUIT` section (mmo.md §15.16): nothing without openings, a byte
//! and two a foe with them.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use rb_sim_netcode::zone::{OWNER_STATE_MAX, OwnerOpenings, OwnerState, owner_sections};

#[test]
fn the_openings_follow_the_tally_only_when_there_is_something_to_say() {
    let mut a = OwnerState::default();
    let mut buf = [0u8; OWNER_STATE_MAX];
    let bare = a.encode(owner_sections::PURSUIT, &mut buf).unwrap();
    assert_eq!(bare, 6 + 7 + 1, "as before the mechanic");

    a.openings.loaded = true;
    assert_eq!(a.changed(&OwnerState::default()), owner_sections::PURSUIT);
    let n = a.encode(owner_sections::PURSUIT, &mut buf).unwrap();
    assert_eq!(n, bare + 1);
    let mut client = OwnerState::default();
    client.apply(&buf[..n]).unwrap();
    assert_eq!(client.openings, a.openings);

    for (i, id) in a.openings.foes.iter_mut().enumerate() {
        *id = 128 + i as u16;
    }
    a.openings.len = a.openings.foes.len() as u8;
    let n = a.encode(owner_sections::PURSUIT, &mut buf).unwrap();
    assert_eq!(n, bare + 17);
    client.apply(&buf[..n]).unwrap();
    assert_eq!(client.openings, a.openings);
    // The fullest state fits its frame.
    a.quest_send = u32::MAX;
    a.status_len = 8;
    a.tallies.mine_len = 6;
    a.tallies.on_me_len = 4;
    assert!(a.encode(owner_sections::ALL, &mut buf).is_ok());

    // More foes than there are is a bad message, and leaves the state as it was.
    let n = a.encode(owner_sections::PURSUIT, &mut buf).unwrap();
    buf[n - 17] = 9;
    let held = client.openings;
    assert!(client.apply(&buf[..n]).is_err());
    assert_eq!(client.openings, held);

    // Without any, what the client held is gone.
    let n = OwnerState::default()
        .encode(owner_sections::PURSUIT, &mut buf)
        .unwrap();
    client.apply(&buf[..n]).unwrap();
    assert_eq!(client.openings, OwnerOpenings::default());
}
