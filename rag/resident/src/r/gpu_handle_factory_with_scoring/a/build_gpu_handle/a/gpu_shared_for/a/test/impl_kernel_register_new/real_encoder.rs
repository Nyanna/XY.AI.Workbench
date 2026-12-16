use crate::d::loaded_encoder::LoadedEncoder;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::load_encoder::load_encoder;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::OnceLock;

pub(crate) fn real_encoder() -> Arc<LoadedEncoder> {
    static ENCODER: OnceLock<Arc<LoadedEncoder>> = OnceLock::new();
    Arc::clone(ENCODER.get_or_init(load_encoder))
}
