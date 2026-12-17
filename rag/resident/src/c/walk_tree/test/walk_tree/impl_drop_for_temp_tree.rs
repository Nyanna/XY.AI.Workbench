use crate::c::walk_tree::walk_tree::tests::temp_tree::TempTree;
use std::fs::remove_dir_all;
use std::ops::Drop;

impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
