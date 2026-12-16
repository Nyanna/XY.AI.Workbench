use crate::d::bench_error::BenchError;
use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;
use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::a::shape_error::ShapeError;
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::split_mix64::SplitMix64;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::b::draw_unique_set::draw_unique_set::draw_unique_set;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl Workload {
    pub(crate) fn build(cfg: WorkloadConfig) -> Result<Workload, BenchError> {
        cfg.validate()?;
        let dim32 = cfg.dim as u32;
        let mut rng = SplitMix64 { state: cfg.seed };
        let docs = draw_unique_set(&mut rng, cfg.docs, cfg.dim, "documents")?;
        let query_vecs = draw_unique_set(&mut rng, cfg.max_queries, cfg.dim, "queries")?;

        let mut source = RamSource::new(dim32)?;
        source.insert_segment(SegmentId(0), docs.into_iter().map(Some).collect())?;

        let mut queries = Vec::with_capacity(query_vecs.len());
        for v in query_vecs {
            queries.push(Query::new(dim32, v)?);
        }
        let queries = QueryBatch::from_queries(dim32, queries)?;

        Ok(Workload { config: cfg, source, queries })
    }
}
