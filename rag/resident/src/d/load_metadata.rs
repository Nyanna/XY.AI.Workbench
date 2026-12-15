use crate::c::decode_error::DecodeError;
use crate::a::slice_source::SliceSource;
use parquet::arrow::arrow_reader::ArrowReaderMetadata;
use parquet::arrow::arrow_reader::ArrowReaderOptions;
use std::result::Result;
use std::string::ToString;
use crate::c::decode_error::DecodeError::Footer;

pub(crate) fn load_metadata(bytes: &[u8]) -> Result<ArrowReaderMetadata, DecodeError> {
    ArrowReaderMetadata::load(&SliceSource(bytes), ArrowReaderOptions::new())
        .map_err(|e| Footer(e.to_string()))
}
