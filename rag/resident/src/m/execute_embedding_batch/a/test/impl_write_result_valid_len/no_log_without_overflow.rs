use crate::d::impl_write_state_claim::a::claim_write::ClaimWrite;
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
fn no_log_without_overflow() {
    const CAPACITY: u64 = 7_770_003;
    let installed = capture_installed();
    let region = WritePointerRegion::new(handleWrite(CAPACITY));
    region.state().claim(CAPACITY);
    region.result();
    assert_eq!(region.state().logged.load(Ordering::Relaxed), 0);
    if installed {
        assert_eq!(captured(CAPACITY), 0);
    }
}
