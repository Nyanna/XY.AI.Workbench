use crate::a::lock::lock;
use std::clone::Clone;
use std::ops::Deref;
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;

#[test]
fn lock_recovers_a_poisoned_mutex() {
    let m = Arc::new(Mutex::new(1));
    let m2 = Arc::clone(&m);
    let _ = thread::spawn(move || {
        let _guard = m2.lock().unwrap();
        panic!("poison");
    })
    .join();
    assert!(m.is_poisoned());
    assert_eq!(*lock(&m), 1);
}
