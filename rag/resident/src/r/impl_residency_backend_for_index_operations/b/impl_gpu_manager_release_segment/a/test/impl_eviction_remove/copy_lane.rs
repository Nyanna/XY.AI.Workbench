use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fake_stream_manifest::FakeStreamManifest;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::device_handle::DeviceHandle::Gpu;
use crate::a::lane_kind::LaneKind::CopyH2D;
use std::boxed::Box;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub(crate) fn copy_lane(ready: &Arc<AtomicBool>) -> Lane {
    let cfg = LaneConfig::preset(CopyH2D, Gpu(0));
    Lane::new(
        cfg,
        Some(
            Box::new(FakeStreamManifest {
                ready: Arc::clone(ready),
            }),
        ),
    )
}
