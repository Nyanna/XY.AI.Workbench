use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::a::stamp::Stamp;
use crate::c::encode_meta_parts::encode_meta_parts;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::vector_bytes::vector_bytes;

pub(crate) fn upsert(store: &EntryStore, id: u64) {
    let meta = crate::c::encode_meta_parts::encode_meta_parts(
        &format!("f/{id}.txt"),
        id * 10,
        id * 10 + 5,
    );
    store.upsert(EntryId(id), &vector_bytes(id), &meta).unwrap();
}
