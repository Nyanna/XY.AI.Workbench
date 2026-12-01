use crate::d::arena_set::ArenaSet;
use crate::c::state_arenas::StateArenas;
use std::sync::MutexGuard;

impl ArenaSet {
    pub(crate) fn lock(&self) -> MutexGuard<'_, StateArenas> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}
