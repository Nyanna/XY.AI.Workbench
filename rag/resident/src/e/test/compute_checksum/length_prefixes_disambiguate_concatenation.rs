use crate::a::source_ref::SourceRef;
use crate::e::compute_checksum::compute_checksum;

#[test]
fn length_prefixes_disambiguate_concatenation() {
    let a = compute_checksum(&[1, 2], &SourceRef::new("a", 0, 0));
    let b = compute_checksum(&[1], &SourceRef::new("\x02a", 0, 0));
    assert_ne!(a, b);
}
