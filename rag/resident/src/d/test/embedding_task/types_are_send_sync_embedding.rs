use crate::a::backend_error_embedding::BackendErrorEmbedding;
use crate::b::embedding_error::EmbeddingError;
use crate::a::embedding_input::EmbeddingInput;
use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::b::entry_metadata::EntryMetadata;
use crate::a::precision::Precision;
use crate::a::target_error::TargetError;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncEmbedding() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<EmbeddingMode>();
    assert_send_sync::<Precision>();
    assert_send_sync::<EmbeddingInput>();
    assert_send_sync::<EntryMetadata>();
    assert_send_sync::<BackendErrorEmbedding>();
    assert_send_sync::<TargetError>();
    assert_send_sync::<EmbeddingTask>();
    assert_send_sync::<EmbeddingError>();
}
