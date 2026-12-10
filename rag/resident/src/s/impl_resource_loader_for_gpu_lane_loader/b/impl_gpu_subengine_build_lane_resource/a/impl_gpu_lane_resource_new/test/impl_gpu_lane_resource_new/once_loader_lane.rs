#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::res_lane::ResLane;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct OnceLoaderLane(pub(crate) Mutex<Option<Arc<ResLane>>>);
