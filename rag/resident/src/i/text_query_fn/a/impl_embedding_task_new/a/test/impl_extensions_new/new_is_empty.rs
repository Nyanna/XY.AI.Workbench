use crate::a::extensions::Extensions;
use std::default::Default;

#[test]
fn new_is_empty() {
    let e = Extensions::new();
    assert_eq!(e.len(), 0);
    assert!(e.is_empty());
    assert!(Extensions::default().is_empty());
}
