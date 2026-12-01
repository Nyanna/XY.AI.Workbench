use crate::f::collector_load::CollectorLoad;
use std::default::Default;

#[test]
fn collector_default_is_empty() {
    let c: CollectorLoad<u32> = CollectorLoad::default();
    assert_eq!(c.len(), 0);
}
