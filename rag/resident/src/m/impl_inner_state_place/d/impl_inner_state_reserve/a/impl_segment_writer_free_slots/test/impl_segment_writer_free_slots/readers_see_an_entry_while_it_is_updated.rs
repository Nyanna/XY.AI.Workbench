use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::done_fn::done;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::eref_segment::erefSegment;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::insert::insert;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::writer_segment::writerSegment;
use std::clone::Clone;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn readers_see_an_entry_while_it_is_updated() {
    let w = Arc::new(writerSegment(200));
    insert(&w, 1, 1);
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let reader = {
        let w = Arc::clone(&w);
        let stop = Arc::clone(&stop);
        std::thread::spawn(move || {
            let asg = w.assignment();
            while !stop.load(Ordering::Relaxed) {
                assert!(
                    asg.slot_of_entry(erefSegment(1)).is_some() || w.states().valid_count() >= 1
                );
            }
        })
    };
    for _ in 0..150 {
        let res = w.reserve(erefSegment(1), 1, None).unwrap();
        w.commit(&res, &done()).unwrap();
        assert_eq!(w.states().valid_count(), 1);
    }
    stop.store(true, Ordering::Relaxed);
    reader.join().unwrap();
}
