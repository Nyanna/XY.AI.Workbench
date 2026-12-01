use crate::a::file_meta::FileMeta;
use crate::b::file_record::FileRecord;
use crate::c::check_file::a::racy_window::RACY_WINDOW;
use std::cmp::Ord;
use std::cmp::PartialOrd;
use std::option::Option::None;
use std::option::Option::Some;

impl FileRecord {
    /// A recording is racy when its latest timestamp lies within `RACY_WINDOW` before the
    /// reference time, or at or after it. A time underflow counts as not racy.
    pub(crate) fn is_racy(&self) -> bool {
        let latest = match self.meta.ctime {
            Some(ctime) => self.meta.mtime.max(ctime),
            None => self.meta.mtime,
        };
        match self.reference.checked_sub(RACY_WINDOW) {
            Some(threshold) => latest >= threshold,
            None => false,
        }
    }
}
