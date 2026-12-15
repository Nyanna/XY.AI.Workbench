use crate::a::blocking_error::BlockingError;
use crate::b::read_blocking::read_blocking;
use tokio::runtime::Builder;
use tokio::test;
use std::thread::current;

#[tokio::test]
async fn read_blocking_runs_off_thread_and_returns_value() {
    let caller = current().id();
    let (id, v) = read_blocking(|| (current().id(), 42)).await.unwrap();
    assert_ne!(id, caller);
    assert_eq!(v, 42);
}
