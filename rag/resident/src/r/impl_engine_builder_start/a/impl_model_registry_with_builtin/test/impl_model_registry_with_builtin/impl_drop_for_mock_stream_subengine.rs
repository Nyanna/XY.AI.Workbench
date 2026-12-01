#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::mock_stream_subengine::MockStreamSubengine;
use std::ops::Drop;
use std::sync::atomic::Ordering;

impl Drop for MockStreamSubengine {
    fn drop(&mut self) {
        self.live.fetch_sub(1, Ordering::SeqCst);
    }
}
