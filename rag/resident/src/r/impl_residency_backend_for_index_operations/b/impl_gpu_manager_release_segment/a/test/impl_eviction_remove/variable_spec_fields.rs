use crate::a::addr::Addr;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::region_manifest::regionManifest;

#[test]
fn variable_spec_fields() {
    let sp = SegmentSpec::variable(
        SegmentId(4),
        Generation(2),
        regionManifest(8, 77, 1),
        Addr(5),
        3,
    );
    assert_eq!(sp.slot_stride(), 0);
    assert_eq!(sp.bytes(), 77);
    assert_eq!(sp.slot_count(), 3);
    assert_eq!(sp.id(), SegmentId(4));
}
