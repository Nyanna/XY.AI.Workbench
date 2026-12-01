#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::fixed_embedding::FixedEmbedding;
use crate::b::region_handle::RegionHandle;
use crate::m::execute_embedding_batch::a::step_progress::StepProgress;
use crate::c::write_result::WriteResult;
use std::ops::Deref;
use std::ops::DerefMut;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl StepProgress for FixedEmbedding {
    fn write_result(&self, range: RegionHandle) -> Result<WriteResult, String> {
        let mut at = self.1.lock().unwrap();
        let v = self.0.get(*at).cloned().unwrap_or(Ok(0));
        *at += 1;
        v.map(|len| WriteResult::Complete {
            region: range,
            len,
        })
    }
}
