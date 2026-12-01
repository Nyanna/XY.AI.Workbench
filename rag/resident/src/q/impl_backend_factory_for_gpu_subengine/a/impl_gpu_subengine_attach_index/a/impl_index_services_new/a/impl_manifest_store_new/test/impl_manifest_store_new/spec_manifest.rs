use crate::a::addr::Addr;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::region_manifest::regionManifest;

pub(crate) fn specManifest(id: u64, offset: u64, len: u64, seg_gen: u64) -> SegmentSpec {
    SegmentSpec::variable(
        SegmentId(id),
        Generation(seg_gen),
        regionManifest(offset, len, 0),
        Addr(0x1000 + offset),
        4,
    )
}
