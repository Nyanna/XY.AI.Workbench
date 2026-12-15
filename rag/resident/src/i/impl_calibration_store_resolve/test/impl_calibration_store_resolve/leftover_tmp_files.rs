use std::fs::read_dir;
use std::iter::Iterator;
use std::path::Path;

pub(crate) fn leftover_tmp_files(dir: &Path) -> usize {
    read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter(|e| e.file_name().to_string_lossy().contains(".tmp."))
                .count()
        })
        .unwrap_or(0)
}
