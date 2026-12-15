use crate::c::table_swap_error::TableSwapError;
use std::string::ToString;
use crate::c::table_swap_error::TableSwapError::StaleMapping;

#[test]
fn stale_mapping_display() {
    let e = StaleMapping {
        expected: 2,
        got: 1,
    };
    assert_eq!(e.to_string(), "stale Mapping");
}
