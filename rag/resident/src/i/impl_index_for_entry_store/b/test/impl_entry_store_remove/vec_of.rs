#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::dim_entry::DIMEntry;
use std::vec::Vec;

pub(crate) fn vec_of(b: u8) -> Vec<u8> {
    vec![b; DIMEntry * 2]
}
