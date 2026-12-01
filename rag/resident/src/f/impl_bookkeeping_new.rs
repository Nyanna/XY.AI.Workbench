use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::b::arena_state::ArenaState;
use crate::e::bookkeeping::Bookkeeping;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;

impl Bookkeeping {
    pub(crate) fn new(arenas: Arc<ArenaSet>) -> Self {
        Bookkeeping {
            arenas,
            state: Mutex::new(HashMap::new()),
        }
    }
}
