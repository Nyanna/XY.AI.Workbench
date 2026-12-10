#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::mock_io::MockIo;
use crate::b::region_handle::RegionHandle;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

impl MockIo {
    pub(crate) fn new(scores: Vec<f32>) -> Arc<MockIo> {
        Arc::new(MockIo {
            scores,
            next: AtomicUsize::new(1),
            uploads: AtomicUsize::new(0),
            alloc_bytes: Mutex::new(Vec::new()),
            released: Mutex::new(Vec::new()),
            fail_upload: false,
            fail_alloc: false,
        })
    }
}
