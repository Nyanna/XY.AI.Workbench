use crate::d::queue::Queue;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_meta_subengine::TestMetaSubengine;

pub(crate) type QSubengine = Queue<TestMetaSubengine, u32, (), ()>;
