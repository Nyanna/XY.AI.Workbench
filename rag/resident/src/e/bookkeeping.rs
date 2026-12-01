use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::b::arena_state::ArenaState;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;

/// Thread-safe; `Send + Sync`.
pub(crate) struct Bookkeeping {
    pub(crate) arenas: Arc<ArenaSet>,
    pub(crate) state: Mutex<HashMap<ArenaKind, ArenaState>>,
}
