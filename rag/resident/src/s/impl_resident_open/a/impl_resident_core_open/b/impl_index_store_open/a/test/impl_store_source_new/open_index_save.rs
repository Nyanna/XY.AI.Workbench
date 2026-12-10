use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_options::OpenOptions;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::reader::reader;
use std::path::Path;

pub(crate) fn openIndexSave(path: &Path) -> LazyIndexFile {
    let (decoder, options) = reader();
    LazyIndexFile::new(path, decoder, options)
}
