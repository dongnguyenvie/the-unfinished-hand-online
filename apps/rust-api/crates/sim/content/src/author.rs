//! The author resolver: while `rb_bin_content_gen` reads the JSON sources, ids are written as
//! string keys and resolved here. Without the `author` feature (the sim, the wasm client) JSON
//! ids fail and only `content.bin` decodes.

#[cfg(not(feature = "author"))]
use crate::ids::Kind;

#[cfg(feature = "author")]
mod imp {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use crate::ids::Kind;

    /// The keys of every table, in row order, plus the local scope of the row being read.
    #[derive(Default, Debug)]
    pub struct Keys {
        tables: BTreeMap<Kind, Vec<String>>,
        index: BTreeMap<(Kind, String), u32>,
        local: Vec<String>,
    }

    impl Keys {
        /// Adds a table's keys in row order. A duplicate key is an error.
        pub fn add(&mut self, kind: Kind, keys: Vec<String>) -> Result<(), String> {
            if keys.len() as u64 > u64::from(kind.max_id()) + 1 {
                return Err(format!("{kind}: {} rows, more than ids allow", keys.len()));
            }
            for (i, key) in keys.iter().enumerate() {
                if self.index.insert((kind, key.clone()), i as u32).is_some() {
                    return Err(format!("{kind} `{key}` is defined twice"));
                }
            }
            self.tables.insert(kind, keys);
            Ok(())
        }

        pub fn keys(&self, kind: Kind) -> &[String] {
            self.tables.get(&kind).map_or(&[], Vec::as_slice)
        }

        pub fn id(&self, kind: Kind, key: &str) -> Option<u32> {
            if kind == Kind::Local {
                return self.local.iter().position(|k| k == key).map(|i| i as u32);
            }
            self.index.get(&(kind, key.to_owned())).copied()
        }
    }

    thread_local! {
        static KEYS: RefCell<Option<Keys>> = const { RefCell::new(None) };
    }

    /// Runs `f` with `keys` as the resolver, and gives them back.
    pub fn with_keys<T>(keys: Keys, f: impl FnOnce() -> T) -> (T, Keys) {
        KEYS.with(|k| *k.borrow_mut() = Some(keys));
        let out = f();
        let keys = KEYS.with(|k| k.borrow_mut().take()).unwrap_or_default();
        (out, keys)
    }

    /// Sets the names a `LocalId` resolves against (a quest's stages, a dialogue's nodes).
    pub fn set_local_scope(names: Vec<String>) {
        KEYS.with(|k| {
            if let Some(keys) = k.borrow_mut().as_mut() {
                keys.local = names;
            }
        });
    }

    pub(crate) fn resolve(kind: Kind, key: &str) -> Result<u32, String> {
        KEYS.with(|k| match k.borrow().as_ref() {
            None => Err("JSON ids need the author resolver (rb_bin_content_gen)".to_owned()),
            Some(keys) => keys.id(kind, key).ok_or_else(|| match kind {
                Kind::Local => format!("unknown stage or node `{key}`"),
                Kind::Text => format!("unknown text key `{key}` (add it to content/text/en.json)"),
                _ => format!("unknown {kind} `{key}`"),
            }),
        })
    }

    pub(crate) fn key_of(kind: Kind, id: u32) -> Option<String> {
        KEYS.with(|k| {
            let keys = k.borrow();
            let keys = keys.as_ref()?;
            let list = if kind == Kind::Local {
                &keys.local
            } else {
                keys.tables.get(&kind)?
            };
            list.get(id as usize).cloned()
        })
    }
}

#[cfg(feature = "author")]
pub use imp::{Keys, set_local_scope, with_keys};

#[cfg(feature = "author")]
pub(crate) use imp::{key_of, resolve};

#[cfg(not(feature = "author"))]
pub(crate) fn resolve(kind: Kind, key: &str) -> Result<u32, String> {
    Err(format!(
        "{kind} `{key}`: JSON content needs rb_sim_content's `author` feature; load content.bin"
    ))
}

#[cfg(not(feature = "author"))]
pub(crate) fn key_of(_kind: Kind, _id: u32) -> Option<String> {
    None
}
