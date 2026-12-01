use crate::b::mutation_error::MutationError;
use crate::b::ptr_cell::PtrCell;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncMutation() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<PtrCell>();
    assert_send_sync::<MutationError>();
}
