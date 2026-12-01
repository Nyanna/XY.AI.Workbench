use crate::o::engine::Engine;
use crate::q::engine_builder::EngineBuilder;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::engine_values::EngineValues;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::fixed_resolver_engine::FixedResolverEngine;
use crate::l::late_sink::LateSink;
use crate::c::model_descriptor::ModelDescriptor;
use crate::f::step_output::StepOutput;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::test_builder_engine::TestBuilderEngine;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::descriptor_engine::descriptorEngine;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::start_error::start_error;
use std::clone::Clone;
use std::string::ToString;
use std::sync::Arc;

#[test]
fn required_fields_are_checked_in_order() {
    let late = LateSink::new();
    let e = start_error(TestBuilderEngine::new().start());
    assert_eq!(e, EngineError::Config { field : "model" });
    assert!(e.to_string().contains("model"));
    let e = start_error(TestBuilderEngine::new().model(descriptorEngine()).start());
    assert_eq!(e, EngineError::Config { field : "task_resolver" });
    let e = start_error(
        TestBuilderEngine::new()
            .model(descriptorEngine())
            .task_resolver(Arc::new(FixedResolverEngine))
            .start(),
    );
    assert_eq!(e, EngineError::Config { field : "value_builder" });
    let e = start_error(
        TestBuilderEngine::new()
            .model(descriptorEngine())
            .task_resolver(Arc::new(FixedResolverEngine))
            .value_builder(Arc::new(EngineValues { late: late.clone() }))
            .start(),
    );
    assert_eq!(e, EngineError::Config { field : "plan_error" });
}
