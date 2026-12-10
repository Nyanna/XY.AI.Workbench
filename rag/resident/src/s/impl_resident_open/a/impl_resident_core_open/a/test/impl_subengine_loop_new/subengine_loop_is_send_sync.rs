use crate::g::subengine_loop::SubengineLoop;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_handle::TestHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_meta_subengine::TestMetaSubengine;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn subengine_loop_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<SubengineLoop<TestMetaSubengine, u32, TestHandle>>();
}
