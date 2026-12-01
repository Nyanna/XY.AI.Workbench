use crate::a::slice_source::SliceSource;
use parquet::file::reader::Length;

impl Length for SliceSource<'_> {
    fn len(&self) -> u64 {
        self.0.len() as u64
    }
}
