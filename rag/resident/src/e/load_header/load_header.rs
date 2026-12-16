use crate::c::decode_error::DecodeError::Format;
use crate::c::decode_error::DecodeError;
use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::e::load_header::a::check_column_schema::check_column_schema;
use crate::d::load_metadata::load_metadata;
use parquet::arrow::arrow_reader::ArrowReaderMetadata;
use std::clone::Clone;
use std::convert::AsRef;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

pub(crate) fn load_header(bytes: &[u8]) -> Result<(ArrowReaderMetadata, IndexHeader), DecodeError> {
    let meta = load_metadata(bytes)?;
    let pairs: Vec<(String, String)> = meta
        .metadata()
        .file_metadata()
        .key_value_metadata()
        .map(|kvs| {
            kvs.iter()
                .filter_map(|kv| Some((kv.key.clone(), kv.value.clone()?)))
                .collect()
        })
        .unwrap_or_default();
    let header = IndexHeader::from_kv(&pairs).map_err(Format)?;
    check_column_schema(meta.schema().as_ref(), header.dimension).map_err(Format)?;
    Ok((meta, header))
}
