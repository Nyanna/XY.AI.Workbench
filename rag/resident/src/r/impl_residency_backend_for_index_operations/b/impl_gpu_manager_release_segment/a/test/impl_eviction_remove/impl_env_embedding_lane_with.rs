use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_embedding::EnvEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fake_stream_embedding::FakeStreamEmbedding;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::device_handle::DeviceHandle::Gpu;
use crate::a::lane_kind::LaneKind::Query;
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
