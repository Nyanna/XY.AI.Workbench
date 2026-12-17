use crate::a::source_file::SourceFile;
use crate::a::tree_filter::TreeFilter;
use crate::a::file_mtime::file_mtime;
use std::fs::File;
use std::io::Read;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::path::Path;
use std::path::PathBuf;
use std::string::String;
use std::vec::Vec;

pub(crate) fn read_source(
    abs_path: PathBuf,
    rel: &Path,
    filter: &TreeFilter,
) -> Option<(SourceFile, String)> {
    let rel_path = rel
        .components()
        .map(|part| part.as_os_str().to_str())
        .collect::<Option<Vec<_>>>()?
        .join("/");
    let file = File::open(&abs_path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.len() > filter.max_file_bytes {
        return None;
    }
    let mut reader = file.take(filter.max_file_bytes.saturating_add(1));
    let mut bytes = Vec::new();
    Read::by_ref(&mut reader)
        .take(BINARY_PROBE_BYTES as u64)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.contains(&0) {
        return None;
    }
    reader.read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > filter.max_file_bytes || bytes.len() as u64 != meta.len() {
        return None;
    }
    let text = String::from_utf8(bytes).ok()?;
    let (mtime_secs, mtime_nanos) = file_mtime(&meta)?;
    let source = SourceFile {
        rel_path,
        abs_path,
        len: meta.len(),
        mtime_secs,
        mtime_nanos,
    };
    Some((source, text))
}

pub(crate) const BINARY_PROBE_BYTES: usize = 8 * 1024;
