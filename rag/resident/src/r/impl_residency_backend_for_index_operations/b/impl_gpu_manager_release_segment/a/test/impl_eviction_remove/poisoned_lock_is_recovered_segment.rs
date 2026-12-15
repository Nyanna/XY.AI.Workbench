use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::e::writer_state::WriterState;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::insert::insert;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::writer_segment::writerSegment;
use std::clone::Clone;
use std::sync::Arc;
use std::thread::spawn;

#[test]
fn poisoned_lock_is_recoveredSegment() {
    let w = Arc::new(writerSegment(4));
    let poisoner = {
        let w = Arc::clone(&w);
        spawn(move || {
            let _guard = w.state.lock().unwrap();
            panic!("poison");
        })
    };
    assert!(poisoner.join().is_err());
    let slot = insert(&w, 1, 1);
    assert!(w.states().is_valid(slot));
    assert_eq!(w.drain(), 0);
}
