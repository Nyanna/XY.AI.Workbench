use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_options::OpenOptions;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::reader::reader;
use std::path::Path;

pub(crate) fn openIndexSave(path: &Path) -> LazyIndexFile {
    let (decoder, options) = reader();
    LazyIndexFile::new(path, decoder, options)
}
