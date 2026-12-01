use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::h::impl_segment_writer_slot_info::a::slot_info::SlotInfo;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::done_fn::done;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::eref_segment::erefSegment;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::writer_segment::writerSegment;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::None;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn concurrent_reservations_get_distinct_slots() {
    let w = Arc::new(writerSegment(64));
    let mut handles = Vec::new();
    for t in 0..8u64 {
        let w = Arc::clone(&w);
        handles
            .push(
                std::thread::spawn(move || {
                    (0..8u64)
                        .map(|i| {
                            let res = w.reserve(erefSegment(t * 100 + i), 1, None).unwrap();
                            w.commit(&res, &done()).unwrap();
                            res.slot.0
                        })
                        .collect::<Vec<_>>()
                }),
            );
    }
    let mut slots: Vec<u32> = handles
        .into_iter()
        .flat_map(|h| h.join().unwrap())
        .collect();
    slots.sort_unstable();
    assert_eq!(slots, (0..64).collect::< Vec < _ >> ());
    assert_eq!(w.states().valid_count(), 64);
    assert_eq!(w.free_slots(), 0);
    let mut write_nos: Vec<u64> = (0..64)
        .map(|s| w.slot_info(SlotKernel(s)).unwrap().write_no)
        .collect();
    write_nos.sort_unstable();
    assert_eq!(write_nos, (1..= 64).collect::< Vec < _ >> ());
}
