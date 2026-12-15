use crate::d::background_pool::BackgroundPool;
use crate::a::job_error::JobError;
use crate::d::job_future::JobFuture;
use crate::a::pool_error::PoolError;
use std::clone::Clone;
use std::convert::From;
use std::iter::Iterator;
use std::ops::Deref;
use std::option::Option::Some;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;
use std::vec::Vec;
use std::thread::current;

#[test]
fn single_thread_preserves_order_and_names_thread() {
    let pool = BackgroundPool::new("ord", 1).unwrap();
    let log = Arc::new(Mutex::new(Vec::new()));
    let futs: Vec<_> = (0..20)
        .map(|i| {
            let l = Arc::clone(&log);
            pool.submit(move || l.lock().unwrap().push(i)).unwrap()
        })
        .collect();
    for f in futs {
        f.wait().unwrap();
    }
    assert_eq!(*log.lock().unwrap(), (0..20).collect::<Vec<_>>());
    let name = pool
        .submit(|| current().name().map(String::from))
        .unwrap()
        .wait()
        .unwrap();
    assert_eq!(name.as_deref(), Some("ord-0"));
}
