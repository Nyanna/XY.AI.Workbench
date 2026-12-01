use crate::c::state_arenas::StateArenas;
use std::sync::Mutex;

/// Thread-safe arena set; arenas are created lazily and exactly once.
pub(crate) struct ArenaSet {
    pub(crate) state: Mutex<StateArenas>,
}

#[cfg(test)]
#[path = "test/arena_set.rs"]
mod tests;
