use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::res_cuda::ResCuda;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct OnceLoaderCuda(pub(crate) Mutex<Option<Arc<ResCuda>>>);
