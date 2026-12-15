use crate::b::batch_info::BatchInfo;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::k::planner_builder::PlannerBuilder;
use crate::a::planner_config_error::PlannerConfigError;
use crate::a::resource_kind::ResourceKind;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::g::task_spec::TaskSpec;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::builder::builder;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_log_planner::new_logPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::trio_planner::trioPlanner;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::string::ToString;
use std::vec::Vec;
use crate::a::resource_kind::ResourceKind::Normalizer;
use crate::a::resource_kind::ResourceKind::Tokenizer;

#[test]
fn offers_only_grow_and_keep_early_additions() {
    let log = new_logPlanner();
    let engines = trioPlanner(&log);
    let values = ChainBuilder::new(None);
    let planner = builder(&engines, &values).build();
    assert_eq!(planner.offers("gpu"), Some(Vec::new()));
    planner.add_offer("gpu", Normalizer).unwrap();
    planner.start().unwrap();
    let offers = planner.offers("gpu").unwrap();
    assert!(offers.contains(& ResourceKind::Normalizer));
    assert!(offers.contains(& ResourceKind::Encoder));
    planner.add_offer("gpu", Normalizer).unwrap();
    planner.add_offer("gpu", Tokenizer).unwrap();
    let grown = planner.offers("gpu").unwrap();
    assert_eq!(grown.len(), offers.len() + 1);
    assert!(offers.iter().all(| k | grown.contains(k)));
    assert_eq!(
        planner.add_offer("missing", ResourceKind::Encoder),
        Err(PlannerConfigError::UnknownSubengine("missing".to_string()))
    );
    assert_eq!(planner.offers("missing"), None);
}
