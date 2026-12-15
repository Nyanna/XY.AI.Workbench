use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use crate::g::run_calibration::a::sort_values::sort_values;
use std::iter::Iterator;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;
use std::collections::BTreeSet;

#[test]
fn value_order_numeric_before_text() {
    let set: BTreeSet<ValueCapability> = ["10", "9", "abc", "2", "B"]
        .iter()
        .map(|s| ValueCapability::new(s))
        .collect();
    let sorted: Vec<String> = sort_values(&set)
        .iter()
        .map(|v| v.as_str().to_string())
        .collect();
    assert_eq!(sorted, vec!["2", "9", "10", "B", "abc"]);
}
