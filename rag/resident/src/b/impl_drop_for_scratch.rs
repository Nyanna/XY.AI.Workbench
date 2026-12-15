use crate::a::scratch::Scratch;
use std::ops::Drop;
use std::fs::remove_file;

impl Drop for Scratch {
    fn drop(&mut self) {
        for path in &self.0 {
            let _ = remove_file(path);
        }
    }
}
