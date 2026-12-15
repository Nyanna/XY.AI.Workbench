use crate::d::load_ticket::LoadTicket;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::q_subengine::QSubengine;
use crate::d::resource_registry::ResourceRegistry;
use crate::g::subengine_loop::SubengineLoop;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::test_handle::TestHandle;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::test_meta_subengine::TestMetaSubengine;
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
