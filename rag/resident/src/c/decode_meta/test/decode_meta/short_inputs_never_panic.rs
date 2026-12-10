use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::c::decode_meta::decode_meta::decode_meta;
use std::iter::Iterator;
use std::ops::Index;
use std::result::Result::Err;
use std::vec::Vec;

#[test]
fn short_inputs_never_panic() {
    for len in 1..8 {
        let bytes = vec![0xffu8; len];
        assert!(matches!(
            decode_meta(&bytes),
            Err(MetaError::Truncated { .. })
        ));
    }
    for seed in 0u8..=255 {
        let bytes: Vec<u8> = (0..40u8).map(|i| i.wrapping_mul(seed).wrapping_add(seed)).collect();
        for len in 0..bytes.len() {
            let _ = decode_meta(&bytes[..len]);
        }
    }
}
