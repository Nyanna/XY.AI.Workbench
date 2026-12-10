use crate::a::closed_gate::ClosedGate;
use crate::d::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
use crate::l::engine_step::EngineStep;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::engine_values::EngineValues;
use crate::n::expansion::Expansion;
use crate::h::expansion_control::ExpansionControl;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::fixed_resolver_engine::FixedResolverEngine;
use crate::l::late_sink::LateSink;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::c::notification_topology::NotificationTopology;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::k::planner::Planner;
use crate::k::planner_builder::PlannerBuilder;
use crate::a::planner_config_error::PlannerConfigError;
use crate::l::planner_handle::PlannerHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::m::proc::Proc;
use crate::i::processor::Processor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::step_engine::StepEngine;
use crate::f::step_output::StepOutput;
use crate::g::task_spec::TaskSpec;
use crate::a::wake::Wake;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::descriptor_engine::descriptorEngine;
use std::clone::Clone;
use std::string::String;
use std::sync::Arc;

pub(crate) fn expansion_parts(
    probes: &[Arc<Probe>],
    started: bool,
) -> (
    Expansion<TaskSpec, StepOutput, String, StepEngine, (), ()>,
    Arc<Proc<TaskSpec, StepOutput, String, StepEngine, (), ()>>,
    Arc<ExpansionControl>,
    Arc<ClosedGate>,
) {
    let late = LateSink::new();
    let mut builder = PlannerBuilder::new(
        Arc::new(ModelRegistry::with_builtin()),
        Arc::new(FixedResolverEngine),
        Arc::new(EngineValues { late }),
        )
        .model(descriptorEngine())
        .unwrap()
        .default_model(E5_SMALL_MODEL_ID)
        .unwrap();
    for probe in probes {
        builder = builder.subengine(probe.clone()).unwrap();
    }
    let planner = Arc::new(builder.build());
    if started {
        planner.start().unwrap();
    }
    let processor: Arc<Proc<TaskSpec, StepOutput, String, StepEngine, (), ()>> = Processor::new(
        PlannerHandle(planner),
    );
    let wake: Wake = Arc::new(|| {});
    let control = Arc::new(ExpansionControl::new());
    let gate = Arc::new(ClosedGate::new());
    let expansion = Expansion {
        processor: Arc::downgrade(&processor),
        topology: Arc::new(NotificationTopology::new(1, wake)),
        control: Arc::clone(&control),
        gate: Arc::clone(&gate),
        plan_error: Arc::new(|e: &PlanError| format!("plan:{e}")),
    };
    (expansion, processor, control, gate)
}
