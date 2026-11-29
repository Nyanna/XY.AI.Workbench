use super::*;
#[test]
fn types_are_send_syncSimilarity() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<IndexId>();
    assert_send_sync::<Scoring>();
    assert_send_sync::<Precision>();
    assert_send_sync::<SimilarityParams>();
    assert_send_sync::<CandidateSimilarity>();
    assert_send_sync::<SourceErrorSimilarity>();
    assert_send_sync::<SimilarityOutput>();
    assert_send_sync::<SimilarityError>();
}
struct FixedSimilarity(Vec<CandidateSimilarity>);
impl CandidateSource for FixedSimilarity {
    fn candidates(
        &self,
        _: &IndexId,
        _: &Scope,
        _: Precision,
        _: &Extensions,
    ) -> Result<Vec<CandidateSimilarity>, SourceErrorSimilarity> {
        Ok(self.0.clone())
    }
}
struct FailingSimilarity;
impl CandidateSource for FailingSimilarity {
    fn candidates(
        &self,
        _: &IndexId,
        _: &Scope,
        _: Precision,
        _: &Extensions,
    ) -> Result<Vec<CandidateSimilarity>, SourceErrorSimilarity> {
        Err(SourceErrorSimilarity("boom".into()))
    }
}
fn candSimilarity(id: u64, v: &[f32], stale: bool) -> CandidateSimilarity {
    CandidateSimilarity {
        id: EntryId(id),
        vector: v.to_vec(),
        stale,
    }
}
fn paramsSimilarity() -> SimilarityParams {
    SimilarityParams::new(IndexId::new("1"))
}
#[test]
fn defaults() {
    let p = paramsSimilarity();
    assert_eq!(p.top_k, 10);
    assert_eq!(p.scoring, Scoring::Cosine);
    assert_eq!(p.precision, Precision::F32);
    assert_eq!(p.scope, Scope::All);
}
#[test]
fn empty_queries_ok() {
    let out = run_similarity(&FailingSimilarity, &[], &paramsSimilarity()).unwrap();
    assert!(out.per_query.is_empty());
}
#[test]
fn empty_query_vector_errors_before_source() {
    let r = run_similarity(&FailingSimilarity, &[vec![1.0], vec![]], &paramsSimilarity());
    assert_eq!(r.unwrap_err(), SimilarityError::EmptyQueryVector { query : 1 });
}
#[test]
fn source_error_propagates() {
    let r = run_similarity(&FailingSimilarity, &[vec![1.0]], &paramsSimilarity());
    assert_eq!(r.unwrap_err(), SimilarityError::Source(SourceErrorSimilarity("boom".into())));
}
#[test]
fn ranking_ties_stale_and_dimension() {
    let src = FixedSimilarity(
        vec![
            candSimilarity(3, & [1.0, 0.0], false), candSimilarity(2, & [1.0, 0.0], true), candSimilarity(1, & [0.0,
            1.0], false), candSimilarity(9, & [1.0], false), candSimilarity(2, & [0.0, 1.0], false),
        ],
    );
    let out = run_similarity(&src, &[vec![1.0, 0.0]], &paramsSimilarity().with_top_k(2)).unwrap();
    let h = &out.per_query[0];
    assert_eq!(h.len(), 2);
    assert_eq!(h[0].id, EntryId(2));
    assert!(h[0].stale);
    assert_eq!(h[1].id, EntryId(3));
}
#[test]
fn scoring_variants() {
    let src = FixedSimilarity(vec![candSimilarity(1, & [3.0, 4.0], false)]);
    let q = vec![vec![0.0, 0.0]];
    let s = |sc| {
        run_similarity(&src, &q, &paramsSimilarity().with_scoring(sc))
            .unwrap()
            .per_query[0][0]
            .score
    };
    assert_eq!(s(Scoring::Cosine), 0.0);
    assert_eq!(s(Scoring::DotProduct), 0.0);
    assert_eq!(s(Scoring::NegEuclidean), - 5.0);
}
#[test]
fn nan_last_and_top_k_zero() {
    let src = FixedSimilarity(vec![candSimilarity(1, & [f32::NAN], false), candSimilarity(2, & [1.0], false)]);
    let out = run_similarity(
        &src,
        &[vec![1.0]],
        &paramsSimilarity().with_scoring(Scoring::DotProduct),
        )
        .unwrap();
    assert_eq!(out.per_query[0] [0].id, EntryId(2));
    assert_eq!(out.per_query[0] [1].id, EntryId(1));
    let out = run_similarity(&src, &[vec![1.0]], &paramsSimilarity().with_top_k(0)).unwrap();
    assert!(out.per_query[0].is_empty());
}
#[test]
fn rerank_and_task_result() {
    let src = FixedSimilarity(vec![candSimilarity(1, & [1.0], false), candSimilarity(2, & [2.0], true)]);
    let p = paramsSimilarity();
    let out = run_similarity(&src, &[vec![1.0], vec![1.0]], &p).unwrap();
    let r = p.rerank(&out, Scoring::DotProduct);
    assert_eq!(r.scoring, Scoring::DotProduct);
    assert_eq!(p.scoring, Scoring::Cosine);
    assert!(matches!(r.scope, Scope::Set(_)));
    match out.into_task_result() {
        TaskResult::Hits(h) => assert_eq!(h.len(), 4),
        _ => panic!("expected hits"),
    }
}
