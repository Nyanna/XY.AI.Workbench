use crate::a::index_id::IndexId;
use crate::b::index_spec::IndexSpec;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::mock_backend_residency::MockBackendResidency;
use std::collections::HashMap;
use std::default::Default;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;

#[derive(Default)]
pub(crate) struct MockFactory {
    pub(crate) backends: Mutex<HashMap<IndexId, Arc<MockBackendResidency>>>,
    pub(crate) create_calls: AtomicUsize,
    pub(crate) fail_remaining: AtomicUsize,
    pub(crate) last_spec: Mutex<Option<IndexSpec>>,
}
