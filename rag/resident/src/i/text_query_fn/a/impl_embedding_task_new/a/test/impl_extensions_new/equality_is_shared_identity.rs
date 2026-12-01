use crate::a::extensions::Extensions;
use std::clone::Clone;

#[test]
fn equality_is_shared_identity() {
    let mut a = Extensions::new();
    assert_eq!(a, Extensions::new());
    a.insert(5u32);
    let b = a.clone();
    assert_eq!(a, b);
    let mut c = Extensions::new();
    c.insert(5u32);
    assert_ne!(a, c);
    let mut d = a.clone();
    d.insert(1u8);
    assert_ne!(a, d);
    assert!(d.remove::< u8 > ());
    assert_eq!(a, d);
}
