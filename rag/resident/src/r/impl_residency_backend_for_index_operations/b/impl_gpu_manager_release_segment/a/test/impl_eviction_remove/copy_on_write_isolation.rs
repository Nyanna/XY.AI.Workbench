use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::b::map_error::MapError;
use crate::a::segment_id::SegmentId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::entry_at_address::entry_atAddress;
use std::clone::Clone;

#[test]
fn copy_on_write_isolation() {
    let mut m = AddressMap::new(0);
    m.add(entry_atAddress(1, 0, 2)).unwrap();
    let snap = m.clone();
    m.add(entry_atAddress(2, 1024, 2)).unwrap();
    assert_eq!(snap.len(), 1);
    assert_eq!(m.len(), 2);
    let mut s2 = m.successor().unwrap();
    s2.remove(SegmentId(1));
    assert_eq!(m.len(), 2);
    assert_eq!(s2.len(), 1);
}
