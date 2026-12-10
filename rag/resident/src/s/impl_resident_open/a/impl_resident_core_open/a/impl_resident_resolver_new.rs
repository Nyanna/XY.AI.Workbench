use crate::a::resident_resolver::ResidentResolver;
use std::sync::atomic::AtomicU64;

impl ResidentResolver {
    pub(crate) fn new() -> Self {
        Self { next: AtomicU64::new(1) }
    }
}
