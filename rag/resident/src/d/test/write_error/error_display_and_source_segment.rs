use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::d::write_error::WriteError;
use std::convert::From;
use std::error::Error;
use std::string::ToString;
use crate::c::slot_error::SlotError::SlotOutOfRange;
use crate::d::write_error::WriteError::NotReserved;

#[test]
fn error_display_and_sourceSegment() {
    let e = NotReserved {
        slot: SlotKernel(3),
    };
    assert!(e.to_string().contains('3'));
    assert!(e.source().is_none());
    let s = WriteError::from(SlotOutOfRange {
        slot: 1,
        count: 1,
    });
    assert!(s.source().is_some());
    assert!(! WriteError::Busy.to_string().is_empty());
}
