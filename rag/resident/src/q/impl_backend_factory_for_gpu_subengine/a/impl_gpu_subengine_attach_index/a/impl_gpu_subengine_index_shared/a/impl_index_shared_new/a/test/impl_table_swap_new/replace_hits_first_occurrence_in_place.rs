use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_table::segTable;
use std::clone::Clone;

#[test]
fn replace_hits_first_occurrence_in_place() {
    let mut table = SegmentTable::new(1);
    table.add(segTable(0));
    table.add(segTable(64));
    table.add(segTable(0));
    assert!(table.replace(& segTable(0), segTable(128)));
    assert_eq!(table.segments(), & [segTable(128), segTable(64), segTable(0)]);
    let before = table.clone();
    assert!(! table.replace(& segTable(999), segTable(1)));
    assert_eq!(table, before);
}
