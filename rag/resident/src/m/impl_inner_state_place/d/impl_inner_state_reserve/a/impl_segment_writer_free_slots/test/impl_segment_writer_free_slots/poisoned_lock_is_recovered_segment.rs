use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::e::writer_state::WriterState;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::insert::insert;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::writer_segment::writerSegment;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn poisoned_lock_is_recoveredSegment() {
    let w = Arc::new(writerSegment(4));
    let poisoner = {
        let w = Arc::clone(&w);
        std::thread::spawn(move || {
            let _guard = w.state.lock().unwrap();
            panic!("poison");
        })
    };
    assert!(poisoner.join().is_err());
    let slot = insert(&w, 1, 1);
    assert!(w.states().is_valid(slot));
    assert_eq!(w.drain(), 0);
}
