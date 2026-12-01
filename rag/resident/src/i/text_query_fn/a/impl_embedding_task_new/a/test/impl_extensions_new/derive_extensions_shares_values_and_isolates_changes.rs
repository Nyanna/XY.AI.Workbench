use crate::a::extensions::Extensions;
use crate::b::derive_extensions::derive_extensions;
use std::option::Option::Some;
use std::string::String;
use std::string::ToString;

#[test]
fn derive_extensions_shares_values_and_isolates_changes() {
    let mut base = Extensions::new();
    base.insert(7u32);
    let derived = derive_extensions(&base, |e| e.insert("x".to_string()));
    assert!(base.get::< String > ().is_none());
    assert_eq!(derived.get::< String > ().map(String::as_str), Some("x"));
    assert!(
        std::ptr::eq(base.get::< u32 > ().unwrap(), derived.get::< u32 > ().unwrap())
    );
    let removed = derive_extensions(
        &base,
        |e| {
            e.remove::<u32>();
        },
    );
    assert!(removed.get::< u32 > ().is_none());
    assert_eq!(base.get::< u32 > (), Some(& 7));
}
