use crate::a::addr::Addr;
use crate::c::bindings::Bindings;
use crate::b::entry_ref::EntryRef;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::eref_slot::erefSlot;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::view_slot::viewSlot;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::Arc;
use std::thread::spawn;

#[test]
fn assignment_survives_poisoned_lock() {
    let v = viewSlot(2, 1024);
    let a = Arc::new(SlotAssignment::fixed(&v, Addr(0)).unwrap());
    let a2 = Arc::clone(&a);
    let _ = spawn(move || {
            let _g = a2.bindings.write().unwrap();
            panic!("poison");
        })
        .join();
    a.bind(SlotKernel(0), erefSlot(1, 0)).unwrap();
    assert_eq!(a.lookup(SlotKernel(0)), Some(erefSlot(1, 0)));
}
