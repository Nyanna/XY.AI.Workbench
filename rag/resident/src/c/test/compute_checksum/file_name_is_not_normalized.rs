use crate::a::source_ref::SourceRef;
use crate::c::compute_checksum::compute_checksum;

#[test]
fn file_name_is_not_normalized() {
    let a = compute_checksum(&[], &SourceRef::new("a", 0, 0));
    assert_ne!(a, compute_checksum(&[], &SourceRef::new(" a", 0, 0)));
    assert_ne!(a, compute_checksum(&[], &SourceRef::new("a ", 0, 0)));
    assert_ne!(a, compute_checksum(&[], &SourceRef::new("A", 0, 0)));
}
