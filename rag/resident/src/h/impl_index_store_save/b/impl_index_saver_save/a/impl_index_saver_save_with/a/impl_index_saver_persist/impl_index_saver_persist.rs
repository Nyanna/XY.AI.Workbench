use crate::a::col_vector::COL_VECTOR;
use crate::b::entry_data::EntryData;
use crate::a::entry_id::EntryId;
use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::f::index_saver::IndexSaver;
use crate::c::save_config::SaveConfig;
use crate::a::save_outcome::SaveOutcome;
use crate::a::shared_bytes::SharedBytes;
use crate::d::snapshot::Snapshot;
use crate::c::snapshot_entry::SnapshotEntry;
use crate::a::source_ref::SourceRef;
use crate::a::stamp::Stamp;
use crate::h::impl_index_store_save::b::impl_index_saver_save::a::impl_index_saver_save_with::a::impl_index_saver_persist::a::vector_leaf_path::vector_leaf_path;
use arrow::array::ArrayRef;
use arrow::array::BinaryArray;
use arrow::array::FixedSizeListArray;
use arrow::array::Float16Array;
use arrow::array::RecordBatch;
use arrow::array::StringArray;
use arrow::array::UInt64Array;
use arrow::datatypes::DataType;
use arrow::datatypes::Schema;
use arrow::datatypes::SchemaRef;
use half::f16;
use parquet::arrow::ArrowWriter;
use parquet::basic::Compression;
use parquet::file::metadata::KeyValue;
use parquet::file::properties::EnabledStatistics;
use parquet::file::properties::WriterProperties;
use std::borrow::ToOwned;
use std::clone::Clone;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::cmp::PartialOrd;
use std::convert::From;
use std::convert::TryFrom;
use std::fs::OpenOptions;
use std::fs;
use std::io;
use std::iter::Extend;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::path::Path;
use std::path::PathBuf;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::vec::Vec;
use tracing::warn;
use arrow::datatypes::DataType::FixedSizeList;
use crate::a::save_outcome::SaveOutcome::Written;
use parquet::file::properties::EnabledStatistics::Page;
use std::fs::remove_file;
use std::fs::rename;
use std::io::ErrorKind::NotFound;

impl IndexSaver {
    pub(crate) fn persist(
        &self,
        snapshot: &Snapshot,
        sync_dir: &dyn Fn(&Path) -> io::Result<()>,
    ) -> Result<SaveOutcome, String> {
        let config = &self.config;
        if config.row_group_rows == 0 {
            return Err("row_group_rows must be at least 1".to_owned());
        }
        let schema: SchemaRef = Arc::new(
            config.header.column_schema().map_err(|e| e.to_string())?,
        );
        validateIndex(snapshot, &config.header)?;
        let props = writer_properties(config, snapshot, &schema)?;
        let tmp = temp_pathIndex(&config.path)?;
        let (rows, row_groups) = match write_tempIndex(
            &tmp,
            &schema,
            props,
            config,
            snapshot,
        ) {
            Ok(done) => done,
            Err(cause) => {
                remove_temp(&tmp);
                return Err(cause);
            }
        };
        if let Err(e) = rename(&tmp, &config.path) {
            remove_temp(&tmp);
            return Err(format!("rename failed: {e}"));
        }
        sync_dir(parent_dir(&config.path))
            .map_err(|e| format!("directory fsync failed: {e}"))?;
        Ok(Written {
            rows,
            row_groups,
        })
    }
}

pub(crate) const BATCH_ROWSIndexSave: usize = 4096;

pub(crate) fn build_batch(
    schema: &SchemaRef,
    chunk: &[SnapshotEntry],
    dimension: usize,
) -> Result<RecordBatch, String> {
    let item = match schema.field_with_name(COL_VECTOR).map(|f| f.data_type()) {
        Ok(FixedSizeList(item, _)) => item.clone(),
        _ => return Err(format!("column {COL_VECTOR} is not a fixed size list")),
    };
    let size = i32::try_from(dimension)
        .map_err(|_| format!("dimension {dimension} too large"))?;
    let mut values: Vec<f16> = Vec::with_capacity(chunk.len() * dimension);
    for entry in chunk {
        values
            .extend(
                entry
                    .data
                    .vector
                    .chunks_exact(2)
                    .map(|b| f16::from_le_bytes([b[0], b[1]])),
            );
    }
    let vectors = FixedSizeListArray::try_new(
            item,
            size,
            Arc::new(Float16Array::from(values)),
            None,
        )
        .map_err(|e| format!("cannot build vector column: {e}"))?;
    let columns: Vec<ArrayRef> = vec![
        Arc::new(UInt64Array::from_iter_values(chunk.iter().map(| e | e.id.0))),
        Arc::new(UInt64Array::from_iter_values(chunk.iter().map(| e | e.stamp.0))),
        Arc::new(vectors), Arc::new(StringArray::from_iter_values(chunk.iter().map(| e |
        e.data.source.target_file.as_str()),)),
        Arc::new(UInt64Array::from_iter_values(chunk.iter().map(| e | e.data.source
        .char_start))), Arc::new(UInt64Array::from_iter_values(chunk.iter().map(| e | e
        .data.source.char_end))), Arc::new(UInt64Array::from_iter_values(chunk.iter()
        .map(| e | e.data.checksum()))), Arc::new(BinaryArray::from_iter_values(chunk
        .iter().map(| e | e.data.source.extension.as_slice()))),
    ];
    RecordBatch::try_new(schema.clone(), columns)
        .map_err(|e| format!("cannot build batch: {e}"))
}

pub(crate) fn parent_dir(path: &Path) -> &Path {
    match path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    }
}

pub(crate) fn remove_temp(tmp: &Path) {
    match remove_file(tmp) {
        Ok(()) => {}
        Err(e) if e.kind() == NotFound => {}
        Err(e) => {
            warn!(path = % tmp.display(), error = % e, "cannot remove temporary file")
        }
    }
}

pub(crate) fn temp_pathIndex(path: &Path) -> Result<PathBuf, String> {
    let name = path
        .file_name()
        .ok_or_else(|| "target path has no file name".to_owned())?;
    let mut tmp_name = name.to_os_string();
    tmp_name.push(".tmp");
    Ok(path.with_file_name(tmp_name))
}

pub(crate) fn validateIndex(
    snapshot: &Snapshot,
    header: &IndexHeader,
) -> Result<(), String> {
    let expected = header.vector_bytes();
    let mut previous: Option<EntryId> = None;
    for entry in &snapshot.entries {
        if let Some(prev) = previous {
            if entry.id <= prev {
                return Err(
                    format!(
                        "entries not strictly ascending: id {} follows id {}", entry.id
                        .0, prev.0
                    ),
                );
            }
        }
        previous = Some(entry.id);
        let stamp = entry.stamp.0;
        if stamp == 0 || stamp > snapshot.max_stamp {
            return Err(
                format!(
                    "entry {}: stamp {} outside 1..={}", entry.id.0, stamp, snapshot
                    .max_stamp
                ),
            );
        }
        let len = entry.data.vector.len();
        if len != expected {
            return Err(
                format!(
                    "entry {}: vector has {} bytes, expected {}", entry.id.0, len,
                    expected
                ),
            );
        }
    }
    Ok(())
}

pub(crate) fn write_tempIndex(
    tmp: &Path,
    schema: &SchemaRef,
    props: WriterProperties,
    config: &SaveConfig,
    snapshot: &Snapshot,
) -> Result<(u64, usize), String> {
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(tmp)
        .map_err(|e| format!("cannot create temporary file {}: {e}", tmp.display()))?;
    let mut writer = ArrowWriter::try_new(&file, schema.clone(), Some(props))
        .map_err(|e| format!("cannot start parquet writer: {e}"))?;
    let batch_rows = config.row_group_rows.min(BATCH_ROWSIndexSave);
    for chunk in snapshot.entries.chunks(batch_rows) {
        let batch = build_batch(schema, chunk, config.header.dimension)?;
        writer.write(&batch).map_err(|e| format!("cannot write rows: {e}"))?;
    }
    let metadata = writer
        .close()
        .map_err(|e| format!("cannot finish parquet file: {e}"))?;
    file.sync_all().map_err(|e| format!("fsync failed: {e}"))?;
    Ok((snapshot.entries.len() as u64, metadata.num_row_groups()))
}

pub(crate) fn writer_properties(
    config: &SaveConfig,
    snapshot: &Snapshot,
    schema: &Schema,
) -> Result<WriterProperties, String> {
    let kv: Vec<KeyValue> = config
        .header
        .with_max_stamp(snapshot.max_stamp)
        .to_kv()
        .into_iter()
        .map(|(key, value)| KeyValue::new(key, value))
        .collect();
    Ok(
        WriterProperties::builder()
            .set_compression(Compression::UNCOMPRESSED)
            .set_statistics_enabled(Page)
            .set_column_dictionary_enabled(vector_leaf_path(schema)?, false)
            .set_max_row_group_row_count(Some(config.row_group_rows))
            .set_max_row_group_bytes(None)
            .set_key_value_metadata(Some(kv))
            .build(),
    )
}
