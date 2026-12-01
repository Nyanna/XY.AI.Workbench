use std::path::Path;
use std::path::PathBuf;
use std::string::String;

pub(crate) fn record_path(dir: &Path, subengine: &str, model_id: &str) -> PathBuf {
    dir.join(
        format!(
            "{}__{}{FILE_SUFFIX}", path_component(subengine), path_component(model_id)
        ),
    )
}

pub(crate) const FILE_SUFFIX: &str = ".calib.txt";

pub(crate) fn path_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}
