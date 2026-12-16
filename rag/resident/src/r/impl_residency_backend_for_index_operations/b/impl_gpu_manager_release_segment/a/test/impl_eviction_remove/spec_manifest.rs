use crate::a::addr::Addr;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::region_manifest::regionManifest;

pub(crate) fn specManifest(id: u64, offset: u64, len: u64, seg_gen: u64) -> SegmentSpec {
    SegmentSpec::variable(
        SegmentId(id),
        Generation(seg_gen),
        regionManifest(offset, len, 0),
        Addr(0x1000 + offset),
        4,
    )
}
