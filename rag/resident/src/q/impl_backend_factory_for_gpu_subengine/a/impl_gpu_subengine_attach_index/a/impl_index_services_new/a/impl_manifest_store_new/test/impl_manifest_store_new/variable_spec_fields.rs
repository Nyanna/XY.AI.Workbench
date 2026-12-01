use crate::a::addr::Addr;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::region_manifest::regionManifest;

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
