use crate::a::lock::lock;
use std::boxed::Box;
use std::sync::Mutex;

#[test]
fn lock_accepts_unsized_contents() {
    let m: Box<Mutex<[u8]>> = Box::new(Mutex::new([1u8, 2, 3]));
    assert_eq!(lock(&m).len(), 3);
}
