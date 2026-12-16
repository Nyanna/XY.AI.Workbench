use crate::d::bench_error::BenchError::CannotBuildUnique;
use crate::d::bench_error::BenchError;
use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;
use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::a::shape_error::ShapeError;
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::split_mix64::SplitMix64;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::l2_normalize::l2_normalize;
use std::collections::HashSet;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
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

pub(crate) const MAX_CONSECUTIVE_REJECTIONS: usize = 1000;

pub(crate) fn draw_unique_set(
    rng: &mut SplitMix64,
    count: usize,
    dim: usize,
    what: &'static str,
) -> Result<Vec<Vec<f32>>, BenchError> {
    let mut accepted: Vec<Vec<f32>> = Vec::with_capacity(count);
    let mut seen: HashSet<Vec<u32>> = HashSet::with_capacity(count);
    let mut rejections = 0usize;
    while accepted.len() < count {
        let mut v: Vec<f32> = (0..dim).map(|_| rng.next_component()).collect();
        l2_normalize(&mut v);
        let zero = v.iter().all(|x| *x == 0.0);
        let bits: Vec<u32> = v.iter().map(|x| x.to_bits()).collect();
        if zero || seen.contains(&bits) {
            rejections += 1;
            if rejections >= MAX_CONSECUTIVE_REJECTIONS {
                return Err(CannotBuildUnique { what });
            }
            continue;
        }
        rejections = 0;
        seen.insert(bits);
        accepted.push(v);
    }
    Ok(accepted)
}
