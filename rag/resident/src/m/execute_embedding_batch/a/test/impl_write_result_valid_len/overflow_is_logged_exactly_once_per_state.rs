use crate::a::claim_error_write::ClaimErrorWrite;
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
use std::thread;

#[test]
fn overflow_is_logged_exactly_once_per_state() {
    const CAPACITY: u64 = 7_770_001;
    let installed = capture_installed();
    let region = WritePointerRegion::new(handleWrite(CAPACITY));
    thread::scope(|scope| {
        for _ in 0..4 {
            scope
                .spawn(|| {
                    for _ in 0..50 {
                        region.state().claim(CAPACITY);
                    }
                });
        }
    });
    let mut out = [0u64; 2];
    region.state().claim_group(&[1, 2], &mut out).unwrap();
    region.result();
    region.result();
    assert_eq!(region.state().logged.load(Ordering::Relaxed), 1);
    if installed {
        assert_eq!(captured(CAPACITY), 1);
    }
}
