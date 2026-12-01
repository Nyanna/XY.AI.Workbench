use crate::a::blocking_error::BlockingError;
use crate::b::read_blocking::read_blocking;
use std::result::Result::Err;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn read_blocking_panic_is_error() {
    let res = read_blocking(|| -> u32 { panic!("boom") }).await;
    assert!(matches!(res, Err(BlockingError::Panicked)));
}
