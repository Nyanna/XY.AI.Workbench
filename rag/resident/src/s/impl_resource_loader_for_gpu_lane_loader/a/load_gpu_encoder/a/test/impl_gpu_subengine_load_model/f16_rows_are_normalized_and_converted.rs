use crate::a::d_type_d::DTypeD;
use crate::a::normalization::Normalization;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::write_on_gpu::write_on_gpu;
use half::f16;
use std::iter::Iterator;
use std::ops::Div;
use std::ops::Mul;
use std::ops::Sub;
use std::vec::Vec;

#[test]
fn f16_rows_are_normalized_and_converted() {
    let dim = 384;
    let rows: Vec<f32> = (0..2 * dim).map(|i| ((i * 37 % 101) as f32 - 50.0) / 10.0).collect();
    let bytes = write_on_gpu(&rows, dim, Normalization::L2, DTypeD::F16);
    let got: Vec<f32> =
        bytes.chunks_exact(2).map(|c| f16::from_le_bytes([c[0], c[1]]).to_f32()).collect();
    for (row, written) in rows.chunks_exact(dim).zip(got.chunks_exact(dim)) {
        let norm = row.iter().map(|x| x * x).sum::<f32>().sqrt();
        for (x, y) in row.iter().zip(written) {
            let expected = f16::from_f32(x / norm).to_f32();
            assert!((expected - y).abs() <= 1e-3, "{expected} vs {y}");
        }
        let length = written.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((length - 1.0).abs() < 1e-2, "{length}");
    }
}
