use crate::m::execute_embedding_batch::a::batch_input::BatchInput;
use crate::m::execute_embedding_batch::a::batch_success::BatchSuccess;
use crate::m::execute_embedding_batch::a::exec_config::ExecConfig;
use crate::e::exec_error::ExecError;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncEmbeddingBatch() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<ExecConfig>();
    assert_send_sync::<BatchInput>();
    assert_send_sync::<BatchSuccess>();
    assert_send_sync::<ExecError>();
}
