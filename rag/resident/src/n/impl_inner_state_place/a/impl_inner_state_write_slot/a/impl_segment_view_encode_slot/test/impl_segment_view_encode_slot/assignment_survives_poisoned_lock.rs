use crate::a::addr::Addr;
use crate::c::bindings::Bindings;
use crate::b::entry_ref::EntryRef;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::n::impl_inner_state_place::a::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::eref_slot::erefSlot;
#[cfg(test)]
use crate::n::impl_inner_state_place::a::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::view_slot::viewSlot;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::Arc;

#[test]
fn assignment_survives_poisoned_lock() {
    let v = viewSlot(2, 1024);
    let a = Arc::new(SlotAssignment::fixed(&v, Addr(0)).unwrap());
    let a2 = Arc::clone(&a);
    let _ = std::thread::spawn(move || {
            let _g = a2.bindings.write().unwrap();
            panic!("poison");
        })
        .join();
    a.bind(SlotKernel(0), erefSlot(1, 0)).unwrap();
    assert_eq!(a.lookup(SlotKernel(0)), Some(erefSlot(1, 0)));
}
