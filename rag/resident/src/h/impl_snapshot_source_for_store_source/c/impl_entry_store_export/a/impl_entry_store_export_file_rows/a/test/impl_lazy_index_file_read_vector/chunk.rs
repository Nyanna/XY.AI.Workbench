use parquet::file::metadata::ParquetMetaDataReader;
use std::ops::Range;
use tokio_util::bytes::Bytes;

pub(crate) fn chunk(bytes: &[u8], group: usize, root: usize) -> Range<usize> {
    let meta = ParquetMetaDataReader::new()
        .parse_and_finish(&Bytes::copy_from_slice(bytes))
        .unwrap();
    let (start, length) = meta.row_group(group).column(root).byte_range();
    start as usize..(start + length) as usize
}
