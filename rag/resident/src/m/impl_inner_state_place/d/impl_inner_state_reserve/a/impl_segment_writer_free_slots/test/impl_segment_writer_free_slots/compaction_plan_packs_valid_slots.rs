use crate::a::centroid_id::CentroidId;
use crate::d::compaction_plan::CompactionPlan;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_kernel::SlotKernel;
use crate::c::slot_move::SlotMove;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::done_fn::done;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::eref_segment::erefSegment;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::writer_segment::writerSegment;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn compaction_plan_packs_valid_slots() {
    let w = writerSegment(6);
    for id in 1..=4 {
        let res = w
            .reserve(erefSegment(id), id as u32, Some(CentroidId(id as u32 * 10)))
            .unwrap();
        w.commit(&res, &done()).unwrap();
    }
    w.reserve(erefSegment(5), 1, None).unwrap();
    assert!(w.tombstone(erefSegment(2)));
    let plan = w.compaction_plan();
    assert_eq!(plan.reclaimed_slots, 2);
    assert_eq!(
        plan.moves, vec![SlotMove { from : SlotKernel(0), to : SlotKernel(0), entry : erefSegment(1),
        tokens : 1, centroid : Some(CentroidId(10)), }, SlotMove { from : SlotKernel(2), to :
        SlotKernel(1), entry : erefSegment(3), tokens : 3, centroid : Some(CentroidId(30)), },
                         SlotMove { from : SlotKernel(3), to : SlotKernel(2), entry : erefSegment(4), tokens : 4, centroid
        : Some(CentroidId(40)), },]
    );
    assert_eq!(w.states().valid_count(), 3);
}
