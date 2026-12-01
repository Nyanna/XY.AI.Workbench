use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::g::managed_index::ManagedIndex;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn index_operation_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<IndexOpError>();
    check::<ManagedIndex>();
    check::<IndexOperations>();
}
