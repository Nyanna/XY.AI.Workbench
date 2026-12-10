use crate::d::embedding_task::EmbeddingTask;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_target::MockTarget;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::task_fn::task;
use std::default::Default;
use std::sync::Arc;

#[test]
fn debug_shows_target_presence_only() {
    let tg = Arc::new(MockTarget::default());
    let s = format!("{:?}", task("a").with_target(tg));
    assert!(s.contains("target: true"));
    assert!(format!("{:?}", task("a")) .contains("target: false"));
}
