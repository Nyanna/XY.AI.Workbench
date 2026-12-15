use crate::c::walk_tree::tests::temp_tree::TempTree;
use std::fs;
use std::fs::create_dir_all;

impl TempTree {
    pub(crate) fn write(&self, path: &str, bytes: &[u8]) {
        let file = self.0.join(path);
        create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, bytes).unwrap();
    }
}
