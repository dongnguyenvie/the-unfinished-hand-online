//! The switches block of the `PURSUIT` section (mmo.md §15.14): nothing without a switch, six bytes
//! with one, beside a running cast and the openings.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use rb_sim_netcode::zone::{OWNER_STATE_MAX, OwnerState, OwnerSwitches, owner_sections};
use rb_sim_world::zone::systems::run_cast::RunCast;

#[test]
fn the_switches_follow_the_running_cast_only_when_there_is_something_to_say() {
    let mut a = OwnerState {
        tick: 100,
        ..OwnerState::default()
    };
    let mut buf = [0u8; OWNER_STATE_MAX];
    let bare = a.encode(owner_sections::PURSUIT, &mut buf).unwrap();
    assert_eq!(bare, 6 + 7 + 1, "as before the mechanic");

    a.switches = OwnerSwitches {
        hot_casts: 3,
        target: 3,
        count: 2,
        element: 2,
        vent_element: 3,
        window_end: 180,
        ready_end: 0,
        vent: 40,
    };
    assert_eq!(a.changed(&OwnerState::default()), owner_sections::PURSUIT);
    let n = a.encode(owner_sections::PURSUIT, &mut buf).unwrap();
    assert_eq!(n, bare + 6);
    let mut client = OwnerState::default();
    client.apply(&buf[..n]).unwrap();
    assert_eq!(client.switches, a.switches);

    a.run = RunCast {
        percent: 85,
        end: 112,
    };
    a.openings.loaded = true;
    // The fullest state fits its frame.
    a.quest_send = u32::MAX;
    a.status_len = 8;
    a.tallies.mine_len = 6;
    a.tallies.on_me_len = 4;
    a.openings.len = a.openings.foes.len() as u8;
    assert!(a.encode(owner_sections::ALL, &mut buf).is_ok());
    let n = a.encode(owner_sections::PURSUIT, &mut buf).unwrap();
    client.apply(&buf[..n]).unwrap();
    assert_eq!(client.switches, a.switches);
    assert_eq!(client.run, a.run);
    assert_eq!(client.openings, a.openings);

    // Without any, what the client held is gone.
    let n = OwnerState::default()
        .encode(owner_sections::PURSUIT, &mut buf)
        .unwrap();
    client.apply(&buf[..n]).unwrap();
    assert_eq!(client.switches, OwnerSwitches::default());
}
