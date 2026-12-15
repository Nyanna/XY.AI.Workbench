use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::mock_io::MockIo;
use crate::b::region_handle::RegionHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::region_max::regionMax;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl MockIo {
    pub(crate) fn fresh(&self) -> RegionHandle {
        regionMax(self.next.fetch_add(1, SeqCst) as u64 + 20, 16)
    }
}
