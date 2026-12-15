use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_options_open::OpenOptionsOpen;
use crate::c::parquet_decoder::ParquetDecoder;
use std::path::PathBuf;
use std::sync::Arc;

pub(crate) fn openParquet(
    path: &PathBuf,
    d: ParquetDecoder,
    use_mmap: bool,
    verify: bool,
) -> LazyIndexFile {
    LazyIndexFile::new(path, Arc::new(d), OpenOptionsOpen { use_mmap, verify })
}
