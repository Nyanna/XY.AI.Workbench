use crate::h::gpu_lane_resource::GpuLaneResource;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::job_cuda::JobCuda;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::meta_cuda::MetaCuda;

pub(crate) type ResCuda = GpuLaneResource<MetaCuda, JobCuda>;
