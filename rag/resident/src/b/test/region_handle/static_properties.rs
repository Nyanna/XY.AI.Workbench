use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::b::region_handle::tests::assert_send_sync_region::assert_send_syncRegion;

#[test]
fn static_properties() {
    assert_send_syncRegion::<RegionHandle>();
    assert_send_syncRegion::<Generation>();
    assert!(std::mem::size_of::<RegionHandle>() <= 32);
}
