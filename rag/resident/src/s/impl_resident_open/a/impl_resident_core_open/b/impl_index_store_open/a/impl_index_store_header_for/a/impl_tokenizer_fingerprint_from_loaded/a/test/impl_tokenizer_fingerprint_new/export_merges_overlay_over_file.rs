use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::h::impl_snapshot_source_for_store_source::a::export_error::ExportError;
use crate::h::impl_snapshot_source_for_store_source::b::exported::Exported;
use crate::h::impl_snapshot_source_for_store_source::a::exported_entry::ExportedEntry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::file_meta_fn::file_meta;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mix::mix;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::vec_of::vec_of;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::with_file::with_file;
use std::convert::Into;
use std::default::Default;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn export_merges_overlay_over_file() {
    let (s, checks) = with_file(&[(1, 5), (2, 6), (3, 7)], "export_merge");
    checks.set(1, 0xdead);
    assert_eq!(s.upsert(EntryId(2), & vec_of(20), b"new"), Ok(Stamp(8)));
    assert_eq!(s.remove(EntryId(3)), Ok(Some(Stamp(9))));
    assert_eq!(s.upsert(EntryId(4), & vec_of(40), b""), Ok(Stamp(10)));
    let exported = s.export().unwrap().unwrap();
    assert_eq!(exported.seq, 3);
    assert_eq!(exported.max_stamp, 10);
    assert_eq!(
        exported.entries, vec![ExportedEntry { id : EntryId(1), stamp : Stamp(5), vector
        : vec_of(1).into(), meta : file_meta(1).into(), checksum : 0xdead, },
        ExportedEntry { id : EntryId(2), stamp : Stamp(8), vector : vec_of(20).into(),
        meta : b"new".to_vec().into(), checksum : mix(EntryId(2), & vec_of(20), b"new"),
        }, ExportedEntry { id : EntryId(4), stamp : Stamp(10), vector : vec_of(40)
        .into(), meta : SharedBytes::default(), checksum : mix(EntryId(4), & vec_of(40),
        b""), },]
    );
}
