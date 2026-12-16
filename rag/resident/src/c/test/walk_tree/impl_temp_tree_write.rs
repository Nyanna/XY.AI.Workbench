use std::fs::write as write_file;
use crate::c::walk_tree::tests::temp_tree::TempTree;
use std::fs::create_dir_all;
use std::fs;

impl TempTree {
    pub(crate) fn write(&self, path: &str, bytes: &[u8]) {
        let file = self.0.join(path);
        create_dir_all(file.parent().unwrap()).unwrap();
        write_file(file, bytes).unwrap();
    }
}
