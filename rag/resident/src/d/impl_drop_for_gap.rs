use crate::c::gap::Gap;
use std::ops::Drop;
use std::thread::panicking;

impl Drop for Gap<'_> {
    fn drop(&mut self) {
        if !self.closed && !panicking() {
            panic!("doorbell gap dropped without close");
        }
    }
}
