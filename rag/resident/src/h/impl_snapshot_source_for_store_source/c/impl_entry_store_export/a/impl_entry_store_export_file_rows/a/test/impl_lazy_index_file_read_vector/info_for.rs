use crate::a::file_info::FileInfo;
use std::option::Option::None;
use std::string::String;

pub(crate) fn info_for(rows: u64) -> FileInfo {
    FileInfo {
        schema_version: 1,
        model_id: String::new(),
        model_revision: String::new(),
        row_groups: 0,
        rows,
        stored_max_stamp: None,
    }
}
