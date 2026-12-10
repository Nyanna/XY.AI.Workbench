use crate::a::gpu_event_backend::GpuEventBackend;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_stream_fixture::MockStreamFixture;
use crate::b::stream_backend::StreamBackend;
use std::boxed::Box;
use std::result::Result::Err;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl StreamBackend for MockStreamFixture {
    fn record_event(
        &self,
    ) -> Result<
        Box<
            dyn crate::a::gpu_event_backend::GpuEventBackend,
        >,
        String,
    > {
        Err("mock stream records no events".to_string())
    }
}
