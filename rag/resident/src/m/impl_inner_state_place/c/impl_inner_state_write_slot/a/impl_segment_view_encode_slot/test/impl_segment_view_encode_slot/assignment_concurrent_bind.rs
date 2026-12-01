use crate::a::addr::Addr;
use crate::b::entry_ref::EntryRef;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::m::impl_inner_state_place::c::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::eref_slot::erefSlot;
#[cfg(test)]
use crate::m::impl_inner_state_place::c::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::view_slot::viewSlot;
use std::clone::Clone;
use std::convert::From;
use std::iter::Iterator;
use std::option::Option::Some;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn assignment_concurrent_bind() {
    let v = viewSlot(64, 64 * 512);
    let a = Arc::new(SlotAssignment::fixed(&v, Addr(0)).unwrap());
    let handles: Vec<_> = (0..8u32)
        .map(|t| {
            let a = Arc::clone(&a);
            std::thread::spawn(move || {
                for i in 0..8u32 {
                    let slot = SlotKernel(t * 8 + i);
                    a.bind(slot, erefSlot(u64::from(slot.0), 0)).unwrap();
                    assert_eq!(a.slot_of_entry(erefSlot(u64::from(slot.0), 0)), Some(slot));
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    for i in 0..64u32 {
        assert_eq!(a.lookup(SlotKernel(i)), Some(erefSlot(u64::from(i), 0)));
    }
    assert_eq!(a.spanning_range(), Some(4096..4096 + 64 * 512));
}
