use crate::c::segment_view::SegmentView;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_meta::SlotMeta;
use crate::a::slot_states::SlotStates;
#[cfg(test)]
use crate::n::impl_inner_state_place::a::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::view_slot::viewSlot;

#[test]
fn states_basic() {
    let v = viewSlot(70, 70 * 512);
    let s = SlotStates::new(&v);
    assert_eq!(s.slot_count(), 70);
    assert_eq!(s.valid_count(), 0);
    assert_eq!(s.snapshot_words(), vec![0, 0]);
    s.set_filled(SlotKernel(0), 5).unwrap();
    s.set_filled(SlotKernel(65), 0).unwrap();
    assert!(s.is_valid(SlotKernel(0)));
    assert!(s.is_valid(SlotKernel(65)));
    assert!(! s.is_valid(SlotKernel(1)));
    assert!(! s.is_valid(SlotKernel(70)));
    assert_eq!(s.valid_count(), 2);
    assert_eq!(s.snapshot_words(), vec![1, 2]);
    assert_eq!(s.meta(SlotKernel(0)).unwrap(), SlotMeta { valid : true, tokens : 5 });
    assert_eq!(s.meta(SlotKernel(65)).unwrap(), SlotMeta { valid : true, tokens : 0 });
    assert_eq!(s.meta(SlotKernel(2)).unwrap(), SlotMeta { valid : false, tokens : 0 });
    s.invalidate(SlotKernel(0)).unwrap();
    s.invalidate(SlotKernel(0)).unwrap();
    assert_eq!(s.meta(SlotKernel(0)).unwrap(), SlotMeta { valid : false, tokens : 0 });
    assert_eq!(s.valid_count(), 1);
}
