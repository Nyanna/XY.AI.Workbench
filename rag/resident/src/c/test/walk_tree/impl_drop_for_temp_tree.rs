use crate::c::walk_tree::tests::temp_tree::TempTree;
use std::fs;
use std::ops::Drop;
use std::fs::remove_dir_all;

impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
