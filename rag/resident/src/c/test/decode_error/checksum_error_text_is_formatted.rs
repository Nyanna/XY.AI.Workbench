use crate::c::decode_error::DecodeError;
use std::string::ToString;

#[test]
fn checksum_error_text_is_formatted() {
    let e = DecodeError::Checksum {
        row: 3,
        entry_id: 40,
        stored: 0xab,
        computed: 0xcd,
    };
    assert_eq!(
        e.to_string(),
        "checksum mismatch at row 3 (entry 40): stored 00000000000000ab, computed 00000000000000cd"
    );
}
