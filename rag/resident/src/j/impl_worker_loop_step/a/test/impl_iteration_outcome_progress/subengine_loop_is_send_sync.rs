use crate::g::subengine_loop::SubengineLoop;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::test_handle::TestHandle;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::test_meta_subengine::TestMetaSubengine;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn subengine_loop_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<SubengineLoop<TestMetaSubengine, u32, TestHandle>>();
}
