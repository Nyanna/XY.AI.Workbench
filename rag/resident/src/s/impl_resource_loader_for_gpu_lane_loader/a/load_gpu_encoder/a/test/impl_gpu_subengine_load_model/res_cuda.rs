use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::job_cuda::JobCuda;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::meta_cuda::MetaCuda;

pub(crate) type ResCuda = GpuLaneResource<MetaCuda, JobCuda>;
