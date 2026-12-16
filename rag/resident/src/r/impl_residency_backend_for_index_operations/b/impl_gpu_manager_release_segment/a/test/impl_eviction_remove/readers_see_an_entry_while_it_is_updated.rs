use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::done_fn::done;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::eref_segment::erefSegment;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::insert::insert;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::writer_segment::writerSegment;
use std::clone::Clone;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::Relaxed;
use std::thread::spawn;

#[test]
fn readers_see_an_entry_while_it_is_updated() {
    let w = Arc::new(writerSegment(200));
    insert(&w, 1, 1);
    let stop = Arc::new(AtomicBool::new(false));
    let reader = {
        let w = Arc::clone(&w);
        let stop = Arc::clone(&stop);
        spawn(move || {
            let asg = w.assignment();
            while !stop.load(Relaxed) {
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
    stop.store(true, Relaxed);
    reader.join().unwrap();
}
