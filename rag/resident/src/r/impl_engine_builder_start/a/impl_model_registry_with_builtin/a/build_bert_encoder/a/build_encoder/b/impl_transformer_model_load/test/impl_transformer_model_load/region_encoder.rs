use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::mem_backend_encoder::MemBackendEncoder;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) fn regionEncoder(len: usize) -> AccessRegion {
    AccessRegion::new(Arc::new(MemBackendEncoder(Mutex::new(vec![0; len]))))
}
