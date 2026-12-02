use crate::a::d_type::DType;
use crate::a::entry_id::EntryId;
use crate::a::payload_ref::PayloadRef;
use crate::d::index::Index;
use crate::d::reference_index::ReferenceIndex;
use crate::t::check_entry_owner::check_entry_owner;
use crate::t::resident_error::ResidentError;
use crate::t::resident_fixtures::sample_meta::sample_meta;
#[test]
fn absent_entry_is_free() {
    let index = ReferenceIndex::new(DType::F16);
    assert!(check_entry_owner(& index, EntryId(1), & sample_meta()).is_ok());
}
#[test]
fn same_path_and_chunk_may_be_replaced() {
    let index = ReferenceIndex::new(DType::F16);
    let stored = sample_meta();
    let meta = stored.encode();
    index
        .write(
            EntryId(1),
            PayloadRef {
                vector: &[0, 0],
                meta: &meta,
            },
        )
        .unwrap();
    let mut update = stored.clone();
    update.byte_end += 10;
    assert!(check_entry_owner(& index, EntryId(1), & update).is_ok());
}
#[test]
fn other_path_or_chunk_is_a_collision() {
    let index = ReferenceIndex::new(DType::F16);
    let stored = sample_meta();
    let meta = stored.encode();
    index
        .write(
            EntryId(1),
            PayloadRef {
                vector: &[0, 0],
                meta: &meta,
            },
        )
        .unwrap();
    let mut other_path = stored.clone();
    other_path.path = "other.rs".into();
    let mut other_chunk = stored.clone();
    other_chunk.chunk += 1;
    for meta in [other_path, other_chunk] {
        assert!(
            matches!(check_entry_owner(& index, EntryId(1), & meta),
            Err(ResidentError::Index(_)))
        );
    }
}
#[test]
fn unreadable_stored_meta_is_an_index_error() {
    let index = ReferenceIndex::new(DType::F16);
    index
        .write(
            EntryId(1),
            PayloadRef {
                vector: &[0, 0],
                meta: &[1, 2, 3],
            },
        )
        .unwrap();
    assert!(
        matches!(check_entry_owner(& index, EntryId(1), & sample_meta()),
        Err(ResidentError::Index(_)))
    );
}
