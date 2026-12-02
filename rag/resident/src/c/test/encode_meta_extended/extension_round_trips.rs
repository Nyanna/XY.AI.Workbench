use crate::a::meta_fields::MetaFields;
use crate::c::decode_meta::decode_meta;
use crate::c::encode_meta_extended::encode_meta_extended;
use proptest::prelude::any;
use proptest::prelude::proptest;
use proptest::collection::vec;

proptest! {
    #[test]
    fn extension_round_trips(
        name in ".{0,24}",
        start in any::<u64>(),
        end in any::<u64>(),
        extension in vec(any::<u8>(), 0..64),
    ) {
        let bytes = encode_meta_extended(&name, start, end, &extension);
        let expected = MetaFields {
            target_file: name.clone(),
            char_start: start,
            char_end: end,
            extension: extension.clone(),
        };
        assert_eq!(decode_meta(&bytes), Ok(expected));
    }
}

#[test]
fn extension_alone_is_not_the_zero_form() {
    let bytes = encode_meta_extended("", 0, 0, &[7]);
    assert!(!bytes.is_empty());
    assert_eq!(decode_meta(&bytes).unwrap().extension, vec![7]);
}
