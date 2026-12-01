use crate::b::complete_error::CompleteError;
use crate::f::task::Task;
#[cfg(test)]
use crate::i::fail_batch::tests::test_task_resource::TestTaskResource;
use crate::i::fail_batch::fail_batch;
use std::string::ToString;
use std::vec::Vec;

#[test]
fn fail_batch_empty_returns_empty() {
    let batch: Vec<(u64, TestTaskResource)> = Vec::new();
    assert!(fail_batch(& batch, "x", | reason | reason.to_string()).is_empty());
}
