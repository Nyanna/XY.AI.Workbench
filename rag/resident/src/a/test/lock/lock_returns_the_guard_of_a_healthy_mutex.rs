use crate::a::lock::lock;
use std::ops::Deref;
use std::ops::DerefMut;
use std::sync::Mutex;

#[test]
fn lock_returns_the_guard_of_a_healthy_mutex() {
    let m = Mutex::new(5);
    *lock(&m) += 1;
    assert_eq!(*lock(&m), 6);
}
