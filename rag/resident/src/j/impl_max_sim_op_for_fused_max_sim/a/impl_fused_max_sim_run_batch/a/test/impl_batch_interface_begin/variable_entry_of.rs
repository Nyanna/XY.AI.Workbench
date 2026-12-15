use crate::b::region_handle::RegionHandle;
use crate::d::segment_desc::SegmentDesc;
use crate::c::segment_layout::SegmentLayout;
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::region_kernel::regionKernel;
use std::option::Option::None;
use std::option::Option::Some;
use crate::c::segment_layout::SegmentLayout::Variable;

#[test]
fn variable_entry_of() {
    let d = SegmentDesc {
        base: 100,
        entries: 4,
        layout: Variable { offsets: regionKernel(0, 40) },
    };
    let offsets = [0u64, 10, 10, 25, 40];
    assert!(d.offsets_valid(&offsets));
    assert_eq!(d.entry_of(99, &offsets), None);
    assert_eq!(d.entry_of(100, &offsets), Some(0));
    assert_eq!(d.entry_of(109, &offsets), Some(0));
    assert_eq!(d.entry_of(110, &offsets), Some(2));
    assert_eq!(d.entry_of(124, &offsets), Some(2));
    assert_eq!(d.entry_of(125, &offsets), Some(3));
    assert_eq!(d.entry_of(139, &offsets), Some(3));
    assert_eq!(d.entry_of(140, &offsets), None);

    assert!(!d.offsets_valid(&[0, 10, 5, 25, 40]));
    assert_eq!(d.entry_of(100, &[0, 10, 5, 25, 40]), None);
    assert!(!d.offsets_valid(&[0, 10, 20]));
    assert_eq!(d.entry_of(100, &[0, 10, 20]), None);

    let shifted = SegmentDesc { entries: 1, ..d };
    assert_eq!(shifted.entry_of(104, &[5, 10]), None);
    assert_eq!(shifted.entry_of(105, &[5, 10]), Some(0));
    let empty = SegmentDesc { entries: 0, ..d };
    assert_eq!(empty.entry_of(100, &[0]), None);
    let huge = SegmentDesc { entries: u64::MAX, ..d };
    assert!(!huge.offsets_valid(&offsets));
    assert_eq!(huge.entry_of(100, &offsets), None);
}
