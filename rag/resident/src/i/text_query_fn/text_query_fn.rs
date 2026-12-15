use crate::b::addon_error::AddonError;
use crate::i::text_query_fn::a::addon_output::AddonOutput;
use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::g::enqueue::Enqueue;
use crate::a::enqueue_error::EnqueueError;
use crate::a::extensions::Extensions;
use crate::a::model_id::ModelId;
use crate::a::scoring::Scoring;
use crate::i::text_query_fn::a::similarity_job::SimilarityJob;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_report::SimilarityReport;
use crate::a::stage_addons::StageAddons;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use crate::i::text_query_fn::a::text_query::text_query::TextQuery;
use crate::i::text_query_fn::a::text_query_outcome::TextQueryOutcome;
use crate::i::text_query_fn::b::rerank_job::rerank_job;
use crate::i::text_query_fn::a::settle_addons::settleAddons;
use std::clone::Clone;
use std::convert::AsRef;
use std::convert::From;
use std::fmt;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::embedding_mode::EmbeddingMode::Query;
use crate::a::stage_addons::StageAddons::Embedding;
use crate::a::stage_addons::StageAddons::Rerank;
use crate::a::stage_addons::StageAddons::Similarity;
use crate::b::addon_error::AddonError::NoQueryVectors;
use crate::b::addon_error::AddonError::UnexpectedOutput;
use std::fmt::Debug;

/// Embedding in Query mode, then similarity over the result vectors, then optional rerank.
pub(crate) async fn text_query<D, T, E>(
    q: &dyn Enqueue<D, T, E>,
    query: TextQuery,
) -> Result<TextQueryOutcome<D, T, E>, AddonError>
where
    D: From<EmbeddingTask> + From<SimilarityJob>,
    T: AddonOutput,
    E: Debug,
{
    let TextQuery {
        text,
        model,
        embed_extensions,
        search,
        embed_task_params,
        search_task_params,
        rerank_task_params,
        rerank,
    } = query;
    let embed_job = EmbeddingTask::new(text, model, Query)
        .with_extensions(embed_extensions);
    let embedding = q.enqueue(D::from(embed_job), embed_task_params)?;
    let vectors: Vec<Vec<f32>> = {
        let output = settleAddons(&embedding, Embedding).await?;
        let vectors = output
            .embeddings()
            .ok_or(UnexpectedOutput {
                stage: Embedding,
            })?;
        if vectors.is_empty() {
            return Err(NoQueryVectors);
        }
        vectors.to_vec()
    };
    let (search_queries, rerank_queries) = if rerank.is_some() {
        (vectors.clone(), Some(vectors))
    } else {
        (vectors, None)
    };
    let search_job = SimilarityJob {
        queries: search_queries,
        params: search,
    };
    let similarity = q.enqueue(D::from(search_job), search_task_params)?;
    let mut report = settle_report(&similarity, Similarity).await?;
    let mut rerank_task = None;
    if let (Some(policy), Some(queries)) = (rerank.as_ref(), rerank_queries) {
        if let Some(scoring) = (policy.as_ref())(&report) {
            let job = rerank_job(queries, &report, scoring);
            let task = q.enqueue(D::from(job), rerank_task_params)?;
            report = settle_report(&task, Rerank).await?;
            rerank_task = Some(task);
        }
    }
    Ok(TextQueryOutcome {
        embedding,
        similarity,
        rerank: rerank_task,
        report,
    })
}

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
