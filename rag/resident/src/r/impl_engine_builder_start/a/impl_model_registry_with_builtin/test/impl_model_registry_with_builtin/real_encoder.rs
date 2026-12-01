use crate::d::loaded_encoder::LoadedEncoder;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::load_encoder::load_encoder;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::OnceLock;

pub(crate) fn real_encoder() -> Arc<LoadedEncoder> {
    static ENCODER: OnceLock<Arc<LoadedEncoder>> = OnceLock::new();
    Arc::clone(ENCODER.get_or_init(load_encoder))
}
