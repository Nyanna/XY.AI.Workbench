use crate::a::extensions::Extensions;
use std::convert::From;
use std::option::Option::Some;
use std::string::String;

#[test]
fn insert_get_replace() {
    let mut e = Extensions::new();
    e.insert(5u32);
    assert_eq!(e.get::< u32 > (), Some(& 5));
    e.insert(6u32);
    assert_eq!(e.get::< u32 > (), Some(& 6));
    assert_eq!(e.len(), 1);
    e.insert(7u64);
    e.insert(String::from("a"));
    e.insert("b");
    assert_eq!(e.len(), 4);
    assert_eq!(e.get::< u64 > (), Some(& 7));
    assert_eq!(e.get::<&'static str > (), Some(& "b"));
    assert!(e.get::< i8 > ().is_none());
}
