use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::a::stamp::Stamp;
use crate::d::encode_meta_parts::encode_meta_parts;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::vector_bytes::vector_bytes;

pub(crate) fn upsert(store: &EntryStore, id: u64) {
    let meta = crate::d::encode_meta_parts::encode_meta_parts(
        &format!("f/{id}.txt"),
        id * 10,
        id * 10 + 5,
    );
    store.upsert(EntryId(id), &vector_bytes(id), &meta).unwrap();
}
