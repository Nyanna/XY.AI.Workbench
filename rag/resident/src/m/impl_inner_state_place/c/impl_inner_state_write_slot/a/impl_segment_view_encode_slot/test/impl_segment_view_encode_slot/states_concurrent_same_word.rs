use crate::c::segment_view::SegmentView;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_meta::SlotMeta;
use crate::a::slot_states::SlotStates;
#[cfg(test)]
use crate::m::impl_inner_state_place::c::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::view_slot::viewSlot;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn states_concurrent_same_word() {
    let v = viewSlot(64, 64 * 512);
    let s = Arc::new(SlotStates::new(&v));
    let handles: Vec<_> = (0..8u32)
        .map(|t| {
            let s = Arc::clone(&s);
            std::thread::spawn(move || {
                for round in 0..200u32 {
                    for i in 0..8u32 {
                        let slot = SlotKernel(t * 8 + i);
                        s.set_filled(slot, (round % 32) + 1).unwrap();
                        if round % 2 == 0 {
                            s.invalidate(slot).unwrap();
                        }
                    }
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(s.valid_count(), 64);
    for i in 0..64 {
        assert_eq!(s.meta(SlotKernel(i)).unwrap(), SlotMeta { valid : true, tokens : 8 });
    }
}
