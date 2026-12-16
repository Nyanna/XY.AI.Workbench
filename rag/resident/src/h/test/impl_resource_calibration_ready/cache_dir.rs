use std::env::temp_dir;
use std::path::PathBuf;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

pub(crate) fn cache_dir() -> PathBuf {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    temp_dir().join(format!("resident-calibration-{}-{now}", std::process::id()))
}
