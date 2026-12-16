use crate::c::table_swap_error::TableSwapError::StaleMapping;
use std::string::ToString;

#[test]
fn stale_mapping_display() {
    let e = StaleMapping {
        expected: 2,
        got: 1,
    };
    assert_eq!(e.to_string(), "stale Mapping");
}
