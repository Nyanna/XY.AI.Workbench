use crate::a::resource_state::ResourceState;
use std::option::Option;
use std::sync::Arc;
use std::time::Instant;

pub(crate) struct InnerResource<H> {
    pub(crate) enabled: bool,
    pub(crate) state: ResourceState,
    pub(crate) handle: Option<Arc<H>>,
    pub(crate) backoff_until: Option<Instant>,
    pub(crate) last_used: Option<Instant>,
    pub(crate) in_use: usize,
    /// Incremented whenever a load starts or a failure is reported, so that a
    /// stale ticket cannot overwrite a newer state.
    pub(crate) epoch: u64,
}
