use crate::a::no_overflow::NO_OVERFLOW;
use crate::b::region_handle::RegionHandle;
use crate::a::state_snapshot::StateSnapshot;
use crate::c::write_result::WriteResult;
use crate::m::execute_embedding_batch::b::run_steps::a::impl_write_result_valid_len::tests::handle_write::handleWrite;

#[test]
fn from_snapshot_builds_complete_and_partial_results() {
    let region = handleWrite(100);
    let ok = StateSnapshot {
        ptr: 60,
        overflow_min: NO_OVERFLOW,
        capacity: 100,
        overflow: false,
    };
    let complete = WriteResult::from_snapshot(region, &ok);
    assert_eq!(complete, WriteResult::Complete { region, len : 60 });
    assert_eq!(complete.valid_len(), 60);
    let bad = StateSnapshot {
        ptr: 130,
        overflow_min: 90,
        capacity: 100,
        overflow: true,
    };
    let partial = WriteResult::from_snapshot(region, &bad);
    assert_eq!(
        partial, WriteResult::Partial { region, valid_len : 90, overflow_pos : 90 }
    );
    assert_eq!(partial.valid_len(), 90);
}
