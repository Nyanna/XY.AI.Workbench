use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::log_embedding::LogEmbedding;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;

#[derive(Debug)]
pub(crate) struct FakeStreamEmbedding {
    pub(crate) ready: Arc<AtomicBool>,
    pub(crate) syncs: Arc<AtomicUsize>,
    pub(crate) fail_record: bool,
    pub(crate) log: LogEmbedding,
}
