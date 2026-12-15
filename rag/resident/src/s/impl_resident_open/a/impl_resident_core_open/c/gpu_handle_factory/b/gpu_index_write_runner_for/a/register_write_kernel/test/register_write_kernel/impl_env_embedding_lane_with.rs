use crate::a::device_handle::DeviceHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding::EnvEmbedding;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::fake_stream_embedding::FakeStreamEmbedding;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use std::boxed::Box;
use std::clone::Clone;
use std::option::Option::Some;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::lane_kind::LaneKind::Query;

impl EnvEmbedding {
    pub(crate) fn lane_with(&self, fail_record: bool) -> Lane {
        Lane::new(
            LaneConfig::preset(Query, GpuHandle(0)),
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
