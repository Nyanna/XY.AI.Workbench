use crate::d::loaded_encoder::LoadedEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::load_encoder::load_encoder;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::OnceLock;

pub(crate) fn real_encoder() -> Arc<LoadedEncoder> {
    static ENCODER: OnceLock<Arc<LoadedEncoder>> = OnceLock::new();
    Arc::clone(ENCODER.get_or_init(load_encoder))
}
