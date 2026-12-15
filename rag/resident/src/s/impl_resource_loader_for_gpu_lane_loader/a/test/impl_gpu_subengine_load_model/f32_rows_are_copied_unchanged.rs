use crate::a::d_type::DTypeD;
use crate::a::normalization::Normalization;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::write_on_gpu::write_on_gpu;
use std::iter::Iterator;
use std::vec::Vec;
use crate::a::normalization::Normalization::None;

#[test]
fn f32_rows_are_copied_unchanged() {
    let dim = 64;
    let rows: Vec<f32> = (0..3 * dim).map(|i| i as f32 * 0.25 - 7.0).collect();
    let bytes = write_on_gpu(&rows, dim, None, DTypeD::F32);
    let got: Vec<f32> =
        bytes.chunks_exact(4).map(|c| f32::from_ne_bytes([c[0], c[1], c[2], c[3]])).collect();
    assert_eq!(got, rows);
}
