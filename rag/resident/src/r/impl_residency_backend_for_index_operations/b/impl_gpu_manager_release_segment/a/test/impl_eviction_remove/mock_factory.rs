use crate::a::index_id::IndexId;
use crate::b::index_spec::IndexSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_backend_residency::MockBackendResidency;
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
