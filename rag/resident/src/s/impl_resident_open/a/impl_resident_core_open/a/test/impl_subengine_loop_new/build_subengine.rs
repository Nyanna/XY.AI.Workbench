#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::enc::ENC;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::fixture_subengine_struct::FixtureSubengine;
use crate::e::init_starter::InitStarter;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::a::memory_class::MemoryClass;
use crate::a::pull_filter::PullFilter;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::q_subengine::QSubengine;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::d::resource_registry::ResourceRegistry;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::resource_slot::ResourceSlot;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::score_const::SCORE;
use crate::g::subengine_loop::SubengineLoop;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_handle::TestHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_loader::TestLoader;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_meta_subengine::TestMetaSubengine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::registry_fn::registry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::requirements_fn::requirements;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::resolver::resolver;
use parking_lot::Mutex;
use std::clone::Clone;
use std::option::Option::Some;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) fn buildSubengine(
    capacity: usize,
    fail: bool,
    with_slots: bool,
    filter: PullFilter<TestMetaSubengine>,
) -> FixtureSubengine {
    let own: Arc<QSubengine> = Arc::new(Queue::new());
    let shared: Arc<QSubengine> = Arc::new(Queue::new());
    let registry = registry();
    let log = Arc::new(Mutex::new(Vec::new()));
    for key in [ENC, SCORE] {
        let loader = Arc::new(TestLoader {
            capacity,
            fail,
            log: log.clone(),
        });
        registry.register(key.to_string(), MemoryClass::Ram, loader).unwrap();
    }
    let tickets: Arc<Mutex<Vec<LoadTicket<TestHandle>>>> = Arc::new(
        Mutex::new(Vec::new()),
    );
    let sink = tickets.clone();
    let init: InitStarter<TestHandle> = Arc::new(move |ticket| sink.lock().push(ticket));
    let slots = if with_slots {
        vec![
            ResourceSlot { key : ENC.to_string(), requirements :
            requirements(ResourceKind::Encoder) }
        ]
    } else {
        Vec::new()
    };
    let filter_calls = Arc::new(AtomicUsize::new(0));
    let engine = SubengineLoop::new(
        own.clone(),
        Some(shared.clone()),
        registry.clone(),
        slots,
        resolver(),
        filter,
        init,
    );
    FixtureSubengine {
        own,
        shared,
        registrySubengine: registry,
        log,
        tickets,
        filter_calls,
        engine,
    }
}
