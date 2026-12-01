use crate::c::advice_slot::AdviceSlot;
use crate::a::checksum_fn::ChecksumFn;
use crate::e::entry_store::EntryStore;
use crate::f::file_lazy_index::FileLazyIndex;
use crate::d::index::Index;
use crate::b::index_header::IndexHeader;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_error::OpenError;
use crate::a::open_options::OpenOptions;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::d::payload_checksums::PayloadChecksums;
use crate::b::compute_checksum_parts::compute_checksum_parts::compute_checksum_parts;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;

impl FileLazyIndex {
    pub(crate) fn build(&self) -> Result<Arc<dyn Index>, String> {
        let checksum: ChecksumFn = Arc::new(compute_checksum_parts);
        let decoder = Arc::new(ParquetDecoder::new(self.header.clone(), checksum));
        let checksums = Arc::new(PayloadChecksums::new(Arc::clone(&decoder)));
        let file = if self.path.exists() {
            let file = LazyIndexFile::new(&self.path, decoder, self.open.clone())
                .with_advice_slot(Arc::clone(&self.advice));
            file.ensure_open().map_err(|e| e.to_string())?;
            Some(Arc::new(file))
        } else {
            None
        };
        Ok(Arc::new(EntryStore::new(self.header.clone(), file, checksums)))
    }
}
