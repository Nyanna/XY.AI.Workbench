use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::f32_bytes_library::f32_bytesLibrary;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn sequence() -> Vec<u8> {
        f32_bytesLibrary(&(0..16).map(|x| x as f32).collect::<Vec<_>>())
    }
