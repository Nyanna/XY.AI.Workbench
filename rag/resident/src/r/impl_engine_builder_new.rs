use crate::a::abort_step::AbortStep;
use crate::b::batch_info::BatchInfo;
use crate::g::chain_input::ChainInput;
use crate::q::engine_builder::EngineBuilder;
use crate::a::index_id::IndexId;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::h::planned_operation::PlannedOperation;
use crate::a::pool_config::PoolConfig;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::p::subengine_spec::SubengineSpec;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::None;
use std::vec::Vec;

impl<D, T, E, V, R, OE> EngineBuilder<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    pub(crate) fn new() -> Self {
        Self {
            registry: None,
            models: Vec::new(),
            default_model: None,
            resolver: None,
            values: None,
            plan_error: None,
            batch_probe: None,
            subengines: Vec::new(),
            indexes: Vec::new(),
            workers: None,
        }
    }
}
