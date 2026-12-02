use crate::c::encode_meta_extended::encode_meta_extended;
use crate::c::encode_meta_parts::encode_meta_parts;

#[test]
fn empty_extension_matches_parts() {
    assert_eq!(encode_meta_extended("x/y", 4, 8, &[]), encode_meta_parts("x/y", 4, 8));
    assert!(encode_meta_extended("", 0, 0, &[]).is_empty());
}
