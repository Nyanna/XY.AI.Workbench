use crate::b::embedding_error::EmbeddingError;
use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::entry_id::EntryId;
use crate::b::entry_metadata::EntryMetadata;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_backend_embedding::MockBackendEmbedding;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_target::MockTarget;
use crate::a::model_id::ModelId;
use crate::c::task_result::TaskResult;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::task_fn::task;
use std::clone::Clone;
use std::default::Default;
use std::ops::Index;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn target_returns_entry_refs_with_metadata() {
    let b = MockBackendEmbedding::new();
    let tg = Arc::new(MockTarget::default());
    let t = task(vec!["x".to_string(), "y".to_string()]).with_target(tg.clone());
    let r = t.run(&b).unwrap();
    assert_eq!(r.as_entry_refs().unwrap(), & [EntryId(100), EntryId(101)]);
    let seen = tg.seen.lock().unwrap();
    assert_eq!(seen[1].text, "y");
    assert_eq!(seen[0].model, ModelId::new("m"));
    assert_eq!(seen[0].mode, EmbeddingMode::Passage);
    assert_eq!(tg.calls.load(Ordering::SeqCst), 1);
}
