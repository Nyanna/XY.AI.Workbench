use crate::a::checksum_fn::ChecksumFn;
use crate::a::open_options_open::OpenOptionsOpen;
use crate::a::resident_error::ResidentError;
use crate::a::resident_error::ResidentError::Index;
use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::d::compute_checksum_parts::compute_checksum_parts;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::d::payload_checksums::PayloadChecksums;
use crate::e::entry_store::EntryStore;
use std::path::Path;
use std::sync::Arc;

pub(crate) fn open_entry_store(
    path: &Path,
    header: &IndexHeader,
    must_exist: bool,
) -> Result<Arc<EntryStore>, ResidentError> {
    let checksum: ChecksumFn = Arc::new(compute_checksum_parts);
    let decoder = Arc::new(ParquetDecoder::new(header.clone(), checksum));
    let checksums = Arc::new(PayloadChecksums::new(Arc::clone(&decoder)));
    let file = if must_exist || path.exists() {
        let file = LazyIndexFile::new(path, decoder, OpenOptionsOpen::default());
        file.ensure_open().map_err(|e| Index(format!("index {}: {e}", path.display())))?;
        Some(Arc::new(file))
    } else {
        None
    };
    Ok(Arc::new(EntryStore::new(header.clone(), file, checksums)))
}
