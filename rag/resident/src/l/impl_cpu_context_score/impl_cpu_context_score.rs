use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::i::cpu_manager::CpuManager;
use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::l::impl_cpu_context_score::a::cpu_score_request::CpuScoreRequest;
use crate::l::impl_cpu_context_score::b::cpu_score_result::CpuScoreResult;
use crate::l::impl_cpu_context_score::a::cpu_scored::CpuScored;
use crate::j::cpu_subengine::CpuSubengine;
use crate::a::d_type::DType;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::a::kernel_error::KernelError;
use crate::a::metric::Metric;
use crate::b::payload_index::PayloadIndex;
use crate::l::impl_cpu_context_score::a::score_block_rows::SCORE_BLOCK_ROWS;
use crate::a::shared_bytes::SharedBytes;
use half::f16;
use log::warn;
use std::clone::Clone;
use std::cmp::Ord;
use std::collections::HashSet;
use std::default::Default;
use std::iter::Extend;
use std::iter::Iterator;
use std::ops::FnMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::time::Instant;
use std::vec::Vec;

impl<'a> CpuContext<'a> {
    pub(crate) fn score(&self, req: &CpuScoreRequest<'_>) -> Result<CpuScoreResult, CpuError> {
        let manager = &self.sub.manager;
        let index = manager.index(req.index)?;
        let row_bytes = manager
            .vector_bytes(req.index)
            .ok_or_else(|| CpuError::UnknownIndex(req.index.clone()))?;
        let dim = req.query.len();
        if dim == 0 || dim * 2 != row_bytes {
            return Err(CpuError::QueryDimMismatch {
                query: dim,
                row_bytes,
            });
        }
        let kernel = self
            .sub
            .kernels
            .request_at(req.metric.kernel_name(), DType::F32, Instant::now())
            .map_err(CpuError::Kernel)?;
        let block = SCORE_BLOCK_ROWS.min(req.entries.len().max(1));
        let mut seen: HashSet<EntryId> = HashSet::with_capacity(req.entries.len());
        let mut result = CpuScoreResult::default();
        let mut ids: Vec<EntryId> = Vec::with_capacity(block);
        let mut rows: Vec<f32> = Vec::with_capacity(block * dim);
        let mut out: Vec<f32> = Vec::with_capacity(block);
        let mut flush = |
            ids: &mut Vec<EntryId>,
            rows: &mut Vec<f32>,
            result: &mut CpuScoreResult|
        {
            if ids.is_empty() {
                return;
            }
            out.clear();
            out.resize(ids.len(), 0.0);
            kernel.score(req.query, rows, dim, &mut out);
            result
                .scored
                .extend(
                    ids
                        .iter()
                        .zip(out.iter())
                        .map(|(&entry, &score)| CpuScored { entry, score }),
                );
            ids.clear();
            rows.clear();
        };
        for &id in req.entries {
            if !seen.insert(id) {
                continue;
            }
            let payload = index.read(id);
            let vector: &[u8] = &payload.vector;
            if vector.is_empty() {
                result.absent.push(id);
                continue;
            }
            if vector.len() != row_bytes {
                warn!(
                    "entry {} of index {}: vector has {} bytes, expected {}", id.0, req
                    .index, vector.len(), row_bytes
                );
                result.malformed.push(id);
                continue;
            }
            append_f16_row(&mut rows, vector);
            ids.push(id);
            if ids.len() == SCORE_BLOCK_ROWS {
                flush(&mut ids, &mut rows, &mut result);
            }
        }
        flush(&mut ids, &mut rows, &mut result);
        Ok(result)
    }
}

pub(crate) fn append_f16_row(dst: &mut Vec<f32>, bytes: &[u8]) {
    dst.extend(bytes.chunks_exact(2).map(|c| f16::from_le_bytes([c[0], c[1]]).to_f32()));
}
