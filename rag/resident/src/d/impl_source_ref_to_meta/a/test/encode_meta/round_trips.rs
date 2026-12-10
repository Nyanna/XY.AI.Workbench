use crate::a::chunk_meta::ChunkMeta;
use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::c::decode_meta::decode_meta::decode_meta;
use crate::d::impl_source_ref_to_meta::a::encode_meta::encode_meta;
#[cfg(test)]
use crate::d::impl_source_ref_to_meta::a::encode_meta::tests::fields::fields;
use proptest::arbitrary::any;
use proptest::proptest;
use std::clone::Clone;
use std::result::Result::Ok;

#[test]
fn round_trips() {
    let cases = [
        fields("", 1, 0),
        fields("", 0, 5),
        fields("", u64::MAX, u64::MAX),
        fields("src/lib.rs", 0, 0),
        fields("src/lib.rs", 10, 20),
        fields("  padded name \n", 3, 4),
        fields("日本語/ファイル🦀.txt", 7, 9),
        fields("a\0b\0", 1, 2),
        fields("backwards", 100, 3),
    ];
    for f in cases {
        let bytes = encode_meta(&f);
        assert_eq!(decode_meta(&bytes), Ok(f.clone()), "{f:?}");
        assert_eq!(encode_meta(&decode_meta(&bytes).unwrap()), bytes);
    }
}
