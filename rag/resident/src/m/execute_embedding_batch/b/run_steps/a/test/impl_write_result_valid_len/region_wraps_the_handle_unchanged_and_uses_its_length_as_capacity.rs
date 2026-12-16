use crate::d::impl_write_state_claim::a::claim_write::ClaimWrite;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::a::state_snapshot::StateSnapshot;
use crate::c::write_pointer_region::WritePointerRegion;
use crate::c::write_result::WriteResult;
use crate::a::write_state::WriteState;
use crate::m::execute_embedding_batch::b::run_steps::a::impl_write_result_valid_len::tests::handle_write::handleWrite;

#[test]
fn region_wraps_the_handle_unchanged_and_uses_its_length_as_capacity() {
    let h = handleWrite(256);
    let region = WritePointerRegion::new(h);
    assert_eq!(region.region(), h);
    assert_eq!(region.region().generation(), Generation(3));
    assert_eq!(region.state().snapshot().capacity, 256);
    assert_eq!(region.result(), WriteResult::Complete { region : h, len : 0 });
    assert_eq!(region.state().claim(200), ClaimWrite::Ok { offset : 0 });
    assert_eq!(region.state().claim(100), ClaimWrite::Invalid);
    assert_eq!(
        region.result(), WriteResult::Partial { region : h, valid_len : 200, overflow_pos
        : 200 }
    );
}
