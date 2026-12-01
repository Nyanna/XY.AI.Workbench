use crate::c::gap::Gap;
use std::ops::Drop;

impl Drop for Gap<'_> {
    fn drop(&mut self) {
        if !self.closed && !std::thread::panicking() {
            panic!("doorbell gap dropped without close");
        }
    }
}
