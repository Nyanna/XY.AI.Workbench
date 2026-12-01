#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::journal::Journal;
use crate::b::region_handle::RegionHandle;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::vec::Vec;

pub(crate) struct FakeSink {
    pub(crate) journal: Arc<Journal>,
    pub(crate) fail: AtomicBool,
    pub(crate) panic_next: AtomicBool,
    pub(crate) written: Mutex<HashMap<u64, Vec<u8>>>,
    pub(crate) regions: Mutex<Vec<RegionHandle>>,
}
