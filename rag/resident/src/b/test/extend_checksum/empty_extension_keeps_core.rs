use crate::b::extend_checksum::extend_checksum;

#[test]
fn empty_extension_keeps_core() {
    assert_eq!(extend_checksum(0x1234_5678_9abc_def0, &[]), 0x1234_5678_9abc_def0);
}
