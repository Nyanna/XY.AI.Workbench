use crate::a::copied_ranges::CopiedRanges;
use parquet::file::reader::Length;

impl Length for CopiedRanges {
    fn len(&self) -> u64 {
        self.file_len
    }
}
