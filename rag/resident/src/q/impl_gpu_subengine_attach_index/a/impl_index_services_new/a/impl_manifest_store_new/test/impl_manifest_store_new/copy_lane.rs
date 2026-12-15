use crate::a::device_handle::DeviceHandle;
use crate::q::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::fake_stream_manifest::FakeStreamManifest;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use std::boxed::Box;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::lane_kind::LaneKind::CopyH2D;

pub(crate) fn copy_lane(ready: &Arc<AtomicBool>) -> Lane {
    let cfg = LaneConfig::preset(CopyH2D, GpuHandle(0));
    Lane::new(
        cfg,
        Some(
            Box::new(FakeStreamManifest {
                ready: Arc::clone(ready),
            }),
        ),
    )
}
