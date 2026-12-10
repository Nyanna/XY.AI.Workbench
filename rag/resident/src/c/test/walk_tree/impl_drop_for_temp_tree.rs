#[cfg(test)]
use crate::c::walk_tree::tests::temp_tree::TempTree;
use std::fs;
use std::ops::Drop;

impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
