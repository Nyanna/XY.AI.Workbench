use crate::b::batch_info::BatchInfo;
use crate::c::capability_set::CapabilitySet;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
use crate::d::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::model_descriptors::ModelDescriptors;
use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::b::scorer_choice::ScorerChoice;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::g::task_spec::TaskSpec;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::descriptor_planner::descriptorPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::embedding_spec_planner::embedding_specPlanner;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_log_planner::new_logPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::similarity_spec_planner::similarity_specPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::started_planner::startedPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::trio_planner::trioPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::vector_spec::vector_spec;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::with_model::with_model;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;
use crate::a::resource_kind::ResourceKind::Scorer;
use crate::a::resource_kind::ResourceKind::Tokenizer;
use crate::b::scorer_choice::ScorerChoice::CrossEncoder;
use crate::g::task_spec::TaskSpec::Other;

#[test]
fn first_resource_kind_matches_the_first_planned_operation() {
    let log = new_logPlanner();
    let engines = trioPlanner(&log);
    let values = ChainBuilder::new(None);
    let planner = startedPlanner(&engines, &values);
    let specs = [
        (embedding_specPlanner("m", None), Some(Tokenizer)),
        (embedding_specPlanner("m", Some("idx")), Some(Tokenizer)),
        (vector_spec(), Some(Scorer)),
        (
            similarity_specPlanner(CrossEncoder("minilm".to_string()), 3),
            Some(Tokenizer),
        ),
        (
            Other {
                kind: "x".to_string(),
            },
            None,
        ),
    ];
    let caps = CapabilitySet::new().with("cross_encoder", "minilm");
    let mut models = ModelDescriptors::new();
    models.insert(E5_SMALL_MODEL_ID.to_string(), descriptorPlanner());
    for (spec, expected) in specs {
        assert_eq!(planner.first_resource_kind(& spec), expected);
        if expected.is_some() {
            let spec = with_model(spec, E5_SMALL_MODEL_ID);
            let chain = expand(&spec, &models, &caps, None).unwrap();
            assert_eq!(Some(chain[0].resource().kind()), expected);
        }
    }
}
