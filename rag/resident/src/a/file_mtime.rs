use std::convert::From;
use std::convert::TryFrom;
use std::fs::Metadata;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::time::UNIX_EPOCH;

pub(crate) fn file_mtime(meta: &Metadata) -> Option<(i64, u32)> {
    match meta.modified().ok()?.duration_since(UNIX_EPOCH) {
        Ok(elapsed) => Some((i64::try_from(elapsed.as_secs()).ok()?, elapsed.subsec_nanos())),
        Err(error) => {
            let elapsed = error.duration();
            let nanos = elapsed.subsec_nanos();
            let secs = -i128::from(elapsed.as_secs()) - i128::from(nanos != 0);
            let fraction = if nanos == 0 { 0 } else { 1_000_000_000 - nanos };
            Some((i64::try_from(secs).ok()?, fraction))
        }
    }
}
