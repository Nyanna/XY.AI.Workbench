use crate::c::check_file::b::change_check::ChangeCheck;
use crate::a::file_meta::FileMeta;
use crate::b::file_record::FileRecord;
use crate::c::check_file::a::racy_window::RACY_WINDOW;
use crate::a::stamp::Stamp;
use crate::c::check_file::a::format_time::format_time;
use crate::c::check_file::c::required_check::requiredCheck;
use crate::c::check_file::b::change_check::ChangeCheck::Unchanged;
use crate::c::check_file::a::check_reason::CheckReason::CtimeDiffers;
use crate::c::check_file::a::check_reason::CheckReason::MtimeDiffers;
use crate::c::check_file::a::check_reason::CheckReason::Racy;
use crate::c::check_file::a::check_reason::CheckReason::SizeDiffers;
use crate::c::check_file::a::check_reason::CheckReason::StampDiffers;
use std::borrow::ToOwned;
use std::cmp::PartialEq;
use std::option::Option::Some;
use std::option::Option;
use std::string::String;
use std::time::SystemTime;

/// Fallback chain without content hash. The first mismatch wins; an equal stamp alone
/// never yields `Unchanged`.
pub(crate) fn check_file(
    record: &FileRecord,
    current: &FileMeta,
    current_stamp: Option<Stamp>,
) -> ChangeCheck {
    if let (Some(recorded), Some(now)) = (record.stamp, current_stamp) {
        if recorded != now {
            return requiredCheck(
                StampDiffers,
                format!(
                    "Change-Stamp abweichend: aufgezeichnet={}, aktuell={}", recorded.0,
                    now.0
                ),
            );
        }
    }
    let recorded = &record.meta;
    if recorded.size != current.size {
        return requiredCheck(
            SizeDiffers,
            format!(
                "Größe abweichend: aufgezeichnet={} Byte, aktuell={} Byte", recorded
                .size, current.size
            ),
        );
    }
    if recorded.mtime != current.mtime {
        return requiredCheck(
            MtimeDiffers,
            format!(
                "Änderungszeit (mtime) abweichend: aufgezeichnet={}, aktuell={}",
                format_time(recorded.mtime), format_time(current.mtime)
            ),
        );
    }
    if recorded.ctime != current.ctime {
        return requiredCheck(
            CtimeDiffers,
            format!(
                "Statuszeit (ctime) abweichend: aufgezeichnet={}, aktuell={}",
                format_optional_time(recorded.ctime), format_optional_time(current.ctime)
            ),
        );
    }
    if record.is_racy() {
        return requiredCheck(
            Racy,
            format!(
                "Racy-Aufzeichnung: mtime={}, ctime={}, Referenzzeitpunkt={}, Fenster={}s",
                format_time(recorded.mtime), format_optional_time(recorded.ctime),
                format_time(record.reference), RACY_WINDOW.as_secs()
            ),
        );
    }
    Unchanged
}

pub(crate) const NO_VALUE: &str = "keine";

pub(crate) fn format_optional_time(t: Option<SystemTime>) -> String {
    t.map_or_else(|| NO_VALUE.to_owned(), format_time)
}
