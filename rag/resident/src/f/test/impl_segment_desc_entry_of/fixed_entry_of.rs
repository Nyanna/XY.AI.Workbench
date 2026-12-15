use crate::d::segment_desc::SegmentDesc;
use crate::c::segment_layout::SegmentLayout;
use std::option::Option::None;
use std::option::Option::Some;
use crate::c::segment_layout::SegmentLayout::Fixed;

#[test]
fn fixed_entry_of() {
    let d = SegmentDesc { base: 100, entries: 4, layout: Fixed { stride: 10 } };
    assert_eq!(d.entry_of(99, &[]), None);
    assert_eq!(d.entry_of(100, &[]), Some(0));
    assert_eq!(d.entry_of(109, &[]), Some(0));
    assert_eq!(d.entry_of(110, &[]), Some(1));
    assert_eq!(d.entry_of(139, &[]), Some(3));
    assert_eq!(d.entry_of(140, &[]), None);
    assert_eq!(d.entry_of(u64::MAX, &[]), None);
    assert!(d.offsets_valid(&[]));
    let zero = SegmentDesc { layout: Fixed { stride: 0 }, ..d };
    assert_eq!(zero.entry_of(100, &[]), None);
    let empty = SegmentDesc { entries: 0, ..d };
    assert_eq!(empty.entry_of(100, &[]), None);
}
