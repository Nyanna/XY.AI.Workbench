use crate::d::load_ticket::LoadTicket;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::q_subengine::QSubengine;
use crate::d::resource_registry::ResourceRegistry;
use crate::g::subengine_loop::SubengineLoop;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_handle::TestHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_meta_subengine::TestMetaSubengine;
use parking_lot::Mutex;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) struct FixtureSubengine {
    pub(crate) own: Arc<QSubengine>,
    pub(crate) shared: Arc<QSubengine>,
    pub(crate) registrySubengine: Arc<ResourceRegistry<TestHandle>>,
    pub(crate) log: Arc<Mutex<Vec<u32>>>,
    pub(crate) tickets: Arc<Mutex<Vec<LoadTicket<TestHandle>>>>,
    pub(crate) filter_calls: Arc<AtomicUsize>,
    pub(crate) engine: SubengineLoop<TestMetaSubengine, u32, TestHandle>,
}
