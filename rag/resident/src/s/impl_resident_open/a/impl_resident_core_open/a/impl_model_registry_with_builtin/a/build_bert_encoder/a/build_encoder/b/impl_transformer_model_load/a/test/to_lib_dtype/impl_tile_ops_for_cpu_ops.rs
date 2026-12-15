use crate::a::adapter_error::AdapterError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::cpu_ops::CpuOps;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::dim_max::DIMMax;
use crate::a::d_type::DTypeD;
use crate::a::lib_tensor::LibTensor;
use crate::a::mask_value::MASK_VALUE;
use crate::b::tile_ops::TileOps;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::lib_::lib;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::to_lib_dtype;
use candle_core::D;
use candle_core::Device;
use candle_core::Tensor;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use candle_core::D::Minus1;
use candle_core::Device::Cpu;
use std::sync::atomic::Ordering::SeqCst;

impl TileOps for CpuOps {
    fn add_broadcast(
        &self,
        scores: &LibTensor,
        mask: &LibTensor,
    ) -> Result<LibTensor, AdapterError> {
        Ok(LibTensor::from_lib(scores.lib().broadcast_add(mask.lib()).map_err(lib)?))
    }

    fn doc_tile_t(
        &self,
        docs: &LibTensor,
        row_start: usize,
        rows: usize,
        tile: usize,
    ) -> Result<LibTensor, AdapterError> {
        let t = docs.lib().narrow(0, row_start, rows).map_err(lib)?;
        let t = if tile > rows {
            let pad = Tensor::zeros((tile - rows, DIMMax), t.dtype(), t.device())
                .map_err(lib)?;
            Tensor::cat(&[&t, &pad], 0).map_err(lib)?
        } else {
            t
        };
        Ok(LibTensor::from_lib(t.t().map_err(lib)?.contiguous().map_err(lib)?))
    }

    fn matmul(&self, a: &LibTensor, b: &LibTensor) -> Result<LibTensor, AdapterError> {
        let r = a.lib().matmul(b.lib()).map_err(lib)?;
        self.matmuls.fetch_add(1, SeqCst);
        self.max_elems.fetch_max(r.elem_count(), SeqCst);
        Ok(LibTensor::from_lib(r))
    }

    fn max_last_dim(&self, scores: &LibTensor) -> Result<LibTensor, AdapterError> {
        Ok(LibTensor::from_lib(scores.lib().max(Minus1).map_err(lib)?))
    }

    fn maximum(&self, a: &LibTensor, b: &LibTensor) -> Result<LibTensor, AdapterError> {
        Ok(LibTensor::from_lib(a.lib().maximum(b.lib()).map_err(lib)?))
    }

    fn sum_f32(&self, v: &LibTensor) -> Result<f32, AdapterError> {
        let s = v
            .lib()
            .to_dtype(candle_core::DType::F32)
            .map_err(lib)?
            .sum_all()
            .map_err(lib)?;
        s.to_scalar::<f32>().map_err(lib)
    }

    fn tile_mask(
        &self,
        valid: usize,
        tile: usize,
        dtype: DTypeD,
    ) -> Result<LibTensor, AdapterError> {
        let mut v = vec![0f32; valid];
        v.resize(tile, MASK_VALUE);
        let t = Tensor::from_vec(v, (1, tile), &Cpu).map_err(lib)?;
        Ok(LibTensor::from_lib(t.to_dtype(to_lib_dtype(dtype)).map_err(lib)?))
    }

    fn upload(
        &self,
        data: &[f32],
        rows: usize,
        cols: usize,
        dtype: DTypeD,
    ) -> Result<LibTensor, AdapterError> {
        let t = Tensor::from_slice(data, (rows, cols), &Cpu).map_err(lib)?;
        Ok(LibTensor::from_lib(t.to_dtype(to_lib_dtype(dtype)).map_err(lib)?))
    }
}
