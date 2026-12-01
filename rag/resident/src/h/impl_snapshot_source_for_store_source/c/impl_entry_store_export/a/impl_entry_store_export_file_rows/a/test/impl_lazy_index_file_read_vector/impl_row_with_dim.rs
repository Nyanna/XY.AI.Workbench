#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
use half::f16;
use std::iter::Iterator;
use std::option::Option::None;

impl Row {
    pub(crate) fn with_dim(id: u64, stamp: u64, dim: usize) -> Row {
        Row {
            id,
            stamp,
            vector: (0..dim as u64)
                .map(|i| f16::from_f32((id * 7 + i) as f32 * 0.25).to_bits())
                .collect(),
            file: format!("dir/file{id}.txt"),
            start: id * 10,
            end: id * 10 + 5,
            checksum: None,
        }
    }
}
