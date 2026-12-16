use std::iter::Iterator;
use std::path::Path;

pub(crate) fn entriesNvcc(dir: &Path) -> usize {
    std::fs::read_dir(dir).unwrap().count()
}
