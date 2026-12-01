use crate::a::extensions::Extensions;

#[test]
fn remove_works() {
    let mut e = Extensions::new();
    e.insert(1u8);
    assert!(! e.remove::< u16 > ());
    assert_eq!(e.len(), 1);
    assert!(e.remove::< u8 > ());
    assert!(e.get::< u8 > ().is_none());
    assert!(e.is_empty());
}
