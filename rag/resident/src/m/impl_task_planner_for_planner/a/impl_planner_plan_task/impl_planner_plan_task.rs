use crate::b::batch_info::BatchInfo;
use crate::c::capability_set::CapabilitySet;
use crate::b::claim_error_task::ClaimErrorTask;
use crate::g::engine_view::EngineView;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::i::expander::Expander;
use crate::e::expansion_context::ExpansionContext;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::i::plan_step::PlanStep;
use crate::b::planned_op::PlannedOp;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::similarity_spec::SimilaritySpec;
use crate::f::subengine::Subengine;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::a::task_kind_tag::TaskKindTag;
use crate::a::task_params::TaskParams;
use crate::h::task_resolver::TaskResolver;
use crate::g::task_spec::TaskSpec;
use crate::j::value_builder::ValueBuilder;
use crate::h::view::View;
use crate::a::lock::lock;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::requested_model::requested_model;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::with_model::with_model;
use log::debug;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;
use crate::b::expand_error_expander::ExpandErrorExpander::ForeignTaskKind;
use crate::c::plan_error::PlanError::Activation;
use crate::c::plan_error::PlanError::EmptyChain;
use crate::c::plan_error::PlanError::Expand;
use crate::c::plan_error::PlanError::NotStarted;
use crate::c::plan_error::PlanError::TaskNotClaimable;
use crate::c::plan_error::PlanError::UnknownModel;
use crate::g::task_spec::TaskSpec::Other;

impl<D, T, E, V> Planner<D, T, E, V> {
    pub(crate) fn plan_task(
        &self,
        task: &Task<D, T, E>,
    ) -> Result<Vec<PlannedOp<OpMeta, V>>, PlanError> {
        let view = self.view();
        if !view.started {
            return Err(NotStarted);
        }
        let data = task.claim().map_err(TaskNotClaimable)?;
        let (task_id, spec) = self.resolver.resolve(task, &data);
        let tag = match &spec {
            TaskSpec::Embedding { .. } => TaskKindTag::Embedding,
            TaskSpec::Similarity(_) => TaskKindTag::Similarity,
            Other { kind } => {
                return Err(
                    Expand(ForeignTaskKind {
                        expected: EXPECTED_TASK_KINDSPlanner.to_string(),
                        got: kind.clone(),
                    }),
                );
            }
        };
        let Some(model_id) = self.default_model.clone() else {
            return Err(UnknownModel {
                model: requested_model(&spec),
            });
        };
        let unknown = || UnknownModel {
            model: model_id.clone(),
        };
        let descriptor = self.models.get(&model_id).ok_or_else(unknown)?;
        let expander = self
            .expanders
            .get(&(model_id.clone(), tag))
            .ok_or_else(unknown)?
            .clone();
        let spec = with_model(spec, &model_id);
        let idle = lock(&self.idle).clone();
        let offers: Vec<(String, Vec<ResourceKind>)> = view
            .engines
            .iter()
            .map(|e| (e.name.clone(), e.offers.clone()))
            .collect();
        let ctx = ExpansionContext {
            model: descriptor,
            models: &self.models,
            capabilities: &view.capabilities,
            offers: &offers,
            idle: &idle,
        };
        let chain = expander.expand(&spec, &ctx).map_err(Expand)?;
        if chain.is_empty() {
            return Err(EmptyChain);
        }
        let priority = task.params().priority;
        let steps = Self::plan_steps(&view, chain, task_id, priority)?;
        let targets = view
            .announce(steps.iter().map(|s| (s.meta.queue, s.meta.resource())));
        for (name, engine) in &targets {
            engine
                .activate()
                .map_err(|reason| Activation {
                    subengine: name.clone(),
                    reason,
                })?;
        }
        let (values, batch) = self.values.build(task, data, &spec, &steps);
        let mut meta = steps[0].meta.clone();
        meta.batch = batch;
        debug!(
            "planned task {}: {} operations, first on {:?}", task_id.0, steps.len(), meta
            .queue
        );
        Ok(vec![PlannedOp { kind : meta.queue, meta, values }])
    }
}

pub(crate) const EXPECTED_TASK_KINDSPlanner: &str = "Embedding/Similarity";
