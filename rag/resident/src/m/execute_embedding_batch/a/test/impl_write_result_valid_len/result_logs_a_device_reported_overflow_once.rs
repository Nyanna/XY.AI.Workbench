use crate::b::region_handle::RegionHandle;
use crate::c::write_pointer_region::WritePointerRegion;
use crate::c::write_result::WriteResult;
use crate::a::write_state::WriteState;
#[cfg(test)]
use crate::m::execute_embedding_batch::a::impl_write_result_valid_len::tests::capture_installed::capture_installed;
#[cfg(test)]
use crate::m::execute_embedding_batch::a::impl_write_result_valid_len::tests::captured::captured;
#[cfg(test)]
use crate::m::execute_embedding_batch::a::impl_write_result_valid_len::tests::handle_write::handleWrite;
use std::sync::atomic::Ordering;

#[test]
fn result_logs_a_device_reported_overflow_once() {
    const CAPACITY: u64 = 7_770_002;
    let installed = capture_installed();
    let region = WritePointerRegion::new(handleWrite(CAPACITY));
    region.result();
    assert_eq!(region.state().logged.load(Ordering::Relaxed), 0);
    region.state().overflow_flag.store(1, Ordering::Release);
    region.state().overflow_min.store(40, Ordering::Release);
    region.state().ptr.store(CAPACITY + 9, Ordering::Release);
    let first = region.result();
    let second = region.result();
    assert_eq!(first, second);
    assert_eq!(region.state().logged.load(Ordering::Relaxed), 1);
    if installed {
        assert_eq!(captured(CAPACITY), 1);
    }
}
