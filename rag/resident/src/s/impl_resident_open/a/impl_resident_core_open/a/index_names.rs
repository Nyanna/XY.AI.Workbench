use crate::a::resident_error::ResidentError;
use std::borrow::ToOwned;
use std::cmp::PartialEq;
use std::ffi::OsStr;
use std::fs;
use std::option::Option::Some;
use std::path::Path;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;
use crate::a::resident_error::ResidentError::Io;
use std::fs::read_dir;

/// Names of the indexes to open: every `<dir>/<name>.parquet` plus `listed`, sorted and unique.
pub(crate) fn index_names(dir: &Path, listed: &[String]) -> Result<Vec<String>, ResidentError> {
    let io = |source| Io { path: dir.to_path_buf(), source };
    let mut names = listed.to_vec();
    if dir.is_dir() {
        for entry in read_dir(dir).map_err(io)? {
            let path = entry.map_err(io)?.path();
            if !path.is_file() || path.extension() != Some(OsStr::new("parquet")) {
                continue;
            }
            if let Some(stem) = path.file_stem().and_then(OsStr::to_str) {
                names.push(stem.to_owned());
            }
        }
    }
    names.sort();
    names.dedup();
    Ok(names)
}
