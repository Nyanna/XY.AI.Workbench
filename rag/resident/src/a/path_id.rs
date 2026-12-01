use std::path::Path;
use std::string::String;

pub(crate) fn path_id(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}
