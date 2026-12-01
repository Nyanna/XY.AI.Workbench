use crate::a::meta_error::MetaError;
use crate::a::source_ref::SourceRef;
use std::default::Default;

#[test]
fn default_source_is_empty() {
    let s = SourceRef::default();
    assert_eq!(s, SourceRef::new("", 0, 0));
    assert!(s.to_meta().is_empty());
    assert_eq!(SourceRef::from_meta(&[]).unwrap(), s);
}
