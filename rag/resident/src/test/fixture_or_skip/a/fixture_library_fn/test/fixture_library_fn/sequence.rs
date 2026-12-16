use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::tests::f32_bytes_library::f32_bytesLibrary;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn sequence() -> Vec<u8> {
        f32_bytesLibrary(&(0..16).map(|x| x as f32).collect::<Vec<_>>())
    }
