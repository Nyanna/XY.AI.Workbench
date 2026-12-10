use crate::o::engine::Engine;
use crate::l::engine_step::EngineStep;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::a::queue_kind::QueueKind;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::release_on_drop::ReleaseOnDrop;
use crate::a::resource_kind::ResourceKind;
use crate::f::step_output::StepOutput;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::test_engine::TestEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::new_log_engine::new_logEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::start_with::start_with;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::trio_engine::trioEngine;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn blocked_fixture() -> (TestEngine, Arc<Probe>, ReleaseOnDrop) {
    let log = new_logEngine();
    let [cpu, gpu, shared] = trioEngine(&log);
    let cpu = Arc::new(
        Probe::new("cpu", QueueKind::Cpu, &cpu.offers.clone(), &log).blocking(),
    );
    let engine = start_with(&[cpu.clone(), gpu, shared]);
    let guard = ReleaseOnDrop(cpu.clone());
    (engine, cpu, guard)
}
