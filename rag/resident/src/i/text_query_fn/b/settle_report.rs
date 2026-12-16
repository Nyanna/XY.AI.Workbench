use crate::b::addon_error::AddonError;
use crate::i::text_query_fn::a::addon_output::AddonOutput;
use crate::f::similarity_report::SimilarityReport;
use crate::a::stage_addons::StageAddons;
use crate::f::task::Task;
use crate::i::text_query_fn::a::settle_addons::settleAddons;
use crate::b::addon_error::AddonError::UnexpectedOutput;
use std::fmt::Debug;
use std::result::Result;

pub(crate) async fn settle_report<D, T, E>(
    task: &Task<D, T, E>,
    stage: StageAddons,
) -> Result<SimilarityReport, AddonError>
where
    T: AddonOutput,
    E: Debug,
{
    let output = settleAddons(task, stage).await?;
    output
        .similarity_report()
        .cloned()
        .ok_or(UnexpectedOutput {
            stage,
        })
}
