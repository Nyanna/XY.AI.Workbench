use crate::a::ring::Ring;
use std::ops::Drop;

impl<T> Drop for Ring<T> {
    fn drop(&mut self) {
        let head = *self.head.get_mut();
        let tail = *self.tail.get_mut();
        let cap = self.buf.len();
        for i in head..tail {
            unsafe { self.buf[i % cap].get_mut().assume_init_drop() };
        }
    }
}
