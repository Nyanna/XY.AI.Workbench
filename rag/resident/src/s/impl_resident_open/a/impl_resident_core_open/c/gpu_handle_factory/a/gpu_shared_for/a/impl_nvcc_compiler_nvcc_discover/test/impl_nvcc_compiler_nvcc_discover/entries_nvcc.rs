use std::iter::Iterator;
use std::path::Path;
use std::fs::read_dir;

pub(crate) fn entriesNvcc(dir: &Path) -> usize {
    read_dir(dir).unwrap().count()
}
