#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::dim_entry::DIMEntry;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::bare::bare;
use std::option::Option::None;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;

#[test]
fn write_with_wrong_length_panics_without_effect() {
    let (s, _) = bare();
    for len in [0, 3, DIMEntry * 2 + 2] {
        let bad = vec![0u8; len];
        let result = catch_unwind(
            AssertUnwindSafe(|| {
                s.write(
                    EntryId(1),
                    PayloadRef {
                        vector: &bad,
                        meta: b"",
                    },
                )
            }),
        );
        assert!(result.is_err());
    }
    assert_eq!(s.change_seq(), 0);
    assert!(s.stamps().is_empty());
    assert_eq!(s.max_stamp(), None);
}
