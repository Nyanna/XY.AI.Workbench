use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::i::expander::Expander;
use crate::e::expansion_context::ExpansionContext;
use crate::e::operation_config::OperationConfig;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::require_expander::RequireExpander;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::a::standard_expander::StandardExpander;
use crate::g::task_spec::TaskSpec;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::resource_kind::ResourceKind::Encoder;

impl Expander for RequireExpander {
    fn expand(
        &self,
        spec: &TaskSpec,
        ctx: &ExpansionContext<'_>,
    ) -> Result<Vec<PlannedOperation>, ExpandErrorExpander> {
        let chain = StandardExpander.expand(spec, ctx)?;
        Ok(
            chain
                .into_iter()
                .map(|op| {
                    if op.resource().kind() != Encoder {
                        return op;
                    }
                    let resource = op
                        .resource()
                        .clone()
                        .with_capability("operands", "fp16");
                    let params = op
                        .descriptor()
                        .params()
                        .clone()
                        .with_requirements(resource);
                    PlannedOperation::new(
                        OperationDescriptor::new(op.kind(), params),
                        op.config().clone(),
                    )
                })
                .collect(),
        )
    }
}
