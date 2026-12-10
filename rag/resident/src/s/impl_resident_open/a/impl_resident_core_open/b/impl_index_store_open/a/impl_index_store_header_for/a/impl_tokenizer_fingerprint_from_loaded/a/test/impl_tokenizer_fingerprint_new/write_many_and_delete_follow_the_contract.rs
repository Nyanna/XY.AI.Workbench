use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::bare::bare;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::vec_of::vec_of;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn write_many_and_delete_follow_the_contract() {
    let (s, _) = bare();
    let a = vec_of(1);
    let b = vec_of(2);
    let stamps = s
        .write_many(
            &[
                (
                    EntryId(1),
                    PayloadRef {
                        vector: &a,
                        meta: b"",
                    },
                ),
                (
                    EntryId(2),
                    PayloadRef {
                        vector: &b,
                        meta: b"",
                    },
                ),
            ],
        )
        .unwrap();
    assert_eq!(stamps, vec![(EntryId(1), Stamp(1)), (EntryId(2), Stamp(2))]);
    assert_eq!(s.delete(EntryId(2)), Ok(Some(Stamp(3))));
    assert_eq!(s.delete(EntryId(2)), Ok(None));
}
