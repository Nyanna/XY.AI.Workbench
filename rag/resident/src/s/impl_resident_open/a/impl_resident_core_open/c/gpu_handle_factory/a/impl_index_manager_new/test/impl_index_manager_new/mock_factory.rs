use crate::a::index_id::IndexId;
use crate::b::index_spec::IndexSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_backend_residency::MockBackendResidency;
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
