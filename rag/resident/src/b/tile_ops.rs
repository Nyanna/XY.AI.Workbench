use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::lib_tensor::LibTensor;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;

pub(crate) trait TileOps: Send + Sync {
    fn upload(
        &self,
        data: &[f32],
        rows: usize,
        cols: usize,
        dtype: DTypeD,
    ) -> Result<LibTensor, AdapterError>;
    fn doc_tile_t(
        &self,
        docs: &LibTensor,
        row_start: usize,
        rows: usize,
        tile: usize,
    ) -> Result<LibTensor, AdapterError>;
    fn tile_mask(
        &self,
        valid: usize,
        tile: usize,
        dtype: DTypeD,
    ) -> Result<LibTensor, AdapterError>;
    fn matmul(&self, a: &LibTensor, b: &LibTensor) -> Result<LibTensor, AdapterError>;
    fn add_broadcast(
        &self,
        scores: &LibTensor,
        mask: &LibTensor,
    ) -> Result<LibTensor, AdapterError>;
    fn max_last_dim(&self, scores: &LibTensor) -> Result<LibTensor, AdapterError>;
    fn maximum(&self, a: &LibTensor, b: &LibTensor) -> Result<LibTensor, AdapterError>;
    fn sum_f32(&self, v: &LibTensor) -> Result<f32, AdapterError>;
}
