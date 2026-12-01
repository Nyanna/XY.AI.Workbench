use crate::a::arena_kind::ArenaKind;
use crate::b::arena_state::ArenaState;
use crate::e::bookkeeping::Bookkeeping;
use std::collections::HashMap;
use std::sync::MutexGuard;

impl Bookkeeping {
    pub(crate) fn lock(&self) -> MutexGuard<'_, HashMap<ArenaKind, ArenaState>> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}
