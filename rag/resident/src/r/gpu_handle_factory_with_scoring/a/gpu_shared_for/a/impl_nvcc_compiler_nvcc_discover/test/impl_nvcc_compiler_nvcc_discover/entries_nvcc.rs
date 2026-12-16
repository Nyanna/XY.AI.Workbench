use std::fs::read_dir;
use std::iter::Iterator;
use std::path::Path;

pub(crate) fn entriesNvcc(dir: &Path) -> usize {
    read_dir(dir).unwrap().count()
}
