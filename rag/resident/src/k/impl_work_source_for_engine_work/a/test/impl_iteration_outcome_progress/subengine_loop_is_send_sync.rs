use crate::g::subengine_loop::SubengineLoop;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::test_handle::TestHandle;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::test_meta_subengine::TestMetaSubengine;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn subengine_loop_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<SubengineLoop<TestMetaSubengine, u32, TestHandle>>();
}
