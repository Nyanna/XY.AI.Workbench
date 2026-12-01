use crate::c::range_cursor::RangeCursor;
use crate::a::range_full::RangeFull;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::region_kernel::regionKernel;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn cursor_advance() {
    let mut c = RangeCursor::new(regionKernel(0, 10));
    assert_eq!((c.used(), c.remaining()), (0, 10));
    assert_eq!(c.advance(4), Ok(0));
    assert_eq!(c.advance(6), Ok(4));
    assert_eq!(c.advance(1), Err(RangeFull { requested: 1, remaining: 0 }));
    assert_eq!(c.advance(0), Ok(10));
    assert_eq!(c.used(), 10);

    let mut c = RangeCursor::new(regionKernel(0, 10));
    assert_eq!(c.advance(3), Ok(0));
    assert_eq!(c.advance(u64::MAX), Err(RangeFull { requested: u64::MAX, remaining: 7 }));
    assert_eq!(c.used(), 3);
    assert_eq!(c.region(), regionKernel(0, 10));
}
