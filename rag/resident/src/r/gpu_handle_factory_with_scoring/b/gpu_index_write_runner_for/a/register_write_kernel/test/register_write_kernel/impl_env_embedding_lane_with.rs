use crate::a::device_handle::DeviceHandle::Gpu;
use crate::a::lane_kind::LaneKind::Query;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding::EnvEmbedding;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::fake_stream_embedding::FakeStreamEmbedding;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use std::boxed::Box;
use std::clone::Clone;
use std::option::Option::Some;

impl EnvEmbedding {
    pub(crate) fn lane_with(&self, fail_record: bool) -> Lane {
        Lane::new(
            LaneConfig::preset(Query, Gpu(0)),
            Some(
                Box::new(FakeStreamEmbedding {
                    ready: self.ready.clone(),
                    syncs: self.syncs.clone(),
                    fail_record,
                    log: self.log.clone(),
                }),
            ),
        )
    }
}
