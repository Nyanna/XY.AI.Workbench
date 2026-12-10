use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::bytes_of::bytes_of;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::file_meta_fn::file_meta;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::vec_of::vec_of;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::with_file::with_file;

#[test]
fn write_keeps_existing_meta() {
    let (s, _) = with_file(&[(1, 5)], "write_meta");
    let stamp = s
        .write(
            EntryId(1),
            PayloadRef {
                vector: &vec_of(9),
                meta: b"ignored",
            },
        )
        .unwrap();
    assert_eq!(stamp, Stamp(6));
    let p = s.read(EntryId(1));
    assert_eq!(bytes_of(& p.vector), vec_of(9));
    assert_eq!(bytes_of(& p.meta), file_meta(1));
    s.upsert(EntryId(1), &vec_of(8), b"own").unwrap();
    s.write(
            EntryId(1),
            PayloadRef {
                vector: &vec_of(7),
                meta: b"ignored",
            },
        )
        .unwrap();
    assert_eq!(bytes_of(& s.read(EntryId(1)).meta), b"own".to_vec());
    s.write(
            EntryId(2),
            PayloadRef {
                vector: &vec_of(2),
                meta: b"ignored",
            },
        )
        .unwrap();
    assert!(s.read(EntryId(2)).meta.is_empty());
    assert!(s.delete(EntryId(1)).unwrap().is_some());
    s.write(
            EntryId(1),
            PayloadRef {
                vector: &vec_of(1),
                meta: b"ignored",
            },
        )
        .unwrap();
    assert!(s.read(EntryId(1)).meta.is_empty());
}
