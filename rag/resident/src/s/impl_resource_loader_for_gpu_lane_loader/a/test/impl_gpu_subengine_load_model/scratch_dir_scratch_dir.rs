use std::fs;
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;
use std::env::temp_dir;
use std::fs::remove_dir_all;

/// Fresh, not yet existing directory below the system temp dir; callers remove it.
pub(crate) fn scratch_dirScratchDir(tag: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let dir = temp_dir().join(format!(
        "xy-resident-{tag}-{}-{nanos}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = remove_dir_all(&dir);
    dir
}
