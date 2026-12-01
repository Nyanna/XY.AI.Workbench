use std::sync::atomic::AtomicU64;

/// Per-index stamp counter holding the last issued raw value (0 = empty).
#[derive(Debug)]
pub(crate) struct StampCounter {
    pub(crate) last: AtomicU64,
}

#[cfg(test)]
#[path = "test/stamp_counter.rs"]
mod tests;
