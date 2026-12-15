use crate::c::compare_content::a::content_check::ContentCheck;
use crate::b::file_record::FileRecord;
use crate::b::index_header::IndexHeader;
use crate::c::compare_content::a::hash_matches_header::hash_matches_header;
use std::option::Option::Some;
use crate::c::compare_content::a::content_check::ContentCheck::Changed;
use crate::c::compare_content::a::content_check::ContentCheck::NoComparableHash;
use crate::c::compare_content::a::content_check::ContentCheck::Unchanged;

/// Compares a freshly computed hash with the recorded one. Without a comparable hash the
/// caller must treat the file as changed.
pub(crate) fn compare_content(
    record: &FileRecord,
    header: &IndexHeader,
    new_hash: u64,
) -> ContentCheck {
    match record.content_hash {
        Some(recorded) if hash_matches_header(header) => {
            if recorded == new_hash {
                Unchanged
            } else {
                Changed
            }
        }
        _ => NoComparableHash,
    }
}
