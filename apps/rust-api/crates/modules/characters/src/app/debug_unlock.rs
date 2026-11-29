//! The debug kit's class unlock (`POST /debug/unlock`, docs/debug-kit.md). Compiled only with
//! `debug-tools`: a release build creates no locked class (mmo.md §20, owner answer 1). The
//! unlock lives in this process alone and is gone with it.

use std::sync::Mutex;

use uuid::Uuid;

use crate::domain::starter::{CYBORG, StarterClass};

static UNLOCKED: Mutex<Vec<Uuid>> = Mutex::new(Vec::new());

/// Opens the locked class `class` to `user`; false when `class` is not one.
pub fn unlock(user: Uuid, class: &str) -> bool {
    if class != CYBORG.id {
        return false;
    }
    if let Ok(mut list) = UNLOCKED.lock()
        && !list.contains(&user)
    {
        list.push(user);
    }
    true
}

/// The locked class `id`, when `user` has it open.
pub(crate) fn locked_class(user: Uuid, id: &str) -> Option<&'static StarterClass> {
    let open = UNLOCKED.lock().is_ok_and(|list| list.contains(&user));
    (open && id == CYBORG.id).then_some(&CYBORG)
}
