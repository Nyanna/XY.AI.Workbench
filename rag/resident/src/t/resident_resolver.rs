use std::sync::atomic::AtomicU64;

/// Resolves resident tasks; hands out task ids that are unique per engine.
pub(crate) struct ResidentResolver {
    pub(crate) next: AtomicU64,
}
