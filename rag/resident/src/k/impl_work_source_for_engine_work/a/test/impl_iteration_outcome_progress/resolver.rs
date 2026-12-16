use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::enc::ENC;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::resource_resolver::ResourceResolver;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::score_const::SCORE;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;
use std::sync::Arc;

pub(crate) fn resolver() -> ResourceResolver {
    Arc::new(|req: &ResourceRequirements| match req.kind() {
        ResourceKind::Encoder => Some(ENC.to_string()),
        ResourceKind::Scorer => Some(SCORE.to_string()),
        ResourceKind::Index => Some("ghost".to_string()),
        _ => None,
    })
}
