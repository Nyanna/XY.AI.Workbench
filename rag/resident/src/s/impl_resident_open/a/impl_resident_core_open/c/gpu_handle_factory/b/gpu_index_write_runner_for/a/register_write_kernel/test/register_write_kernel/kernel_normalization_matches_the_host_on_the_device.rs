use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::gpu_run::GpuRun;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::lcg_embedding::LcgEmbedding;
use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::bf16_to_f32_embedding::bf16_to_f32Embedding;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::f16_to_f32_embedding::f16_to_f32Embedding;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::gpu_run_fn::gpu_run;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::pn_embedding::pnEmbedding;
use std::clone::Clone;
use std::convert::TryInto;
use std::iter::Extend;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::IndexMut;
use std::ops::Sub;
use std::option::Option::Some;
use std::vec::Vec;

#[test]
fn kernel_normalization_matches_the_host_on_the_device() {
    let dim = 33usize;
    let Some(run) = gpu_run(dim as u32, "norm") else { return };
    let mut rng = LcgEmbedding(5);
    let mut input: Vec<f32> = Vec::new();
    for _ in 0..40 {
        let scale = [1e-3f32, 1.0, 50.0][(rng.next() % 3) as usize];
        input.extend((0..dim).map(|_| rng.unit() * scale));
    }
    input.extend(vec![0.0; dim]);
    let mut with_nan = vec![1.0f32; dim];
    with_nan[3] = f32::NAN;
    input.extend(with_nan);
    input.extend((0..dim).map(|i| if i == 0 { 1e-20 } else { 0.0 }));
    let n = input.len() / dim;
    let norm = pnEmbedding(Normalization::L2, dim);
    let mut host = input.clone();
    norm.normalize(&mut host).unwrap();
    for dtype in [DType::F32, DType::F16, DType::BF16] {
        let Some(out) = run.run(&input, true, dtype) else { break };
        let es = dtype.size_in_bytes();
        let body = &out[3..3 + n * dim * es];
        assert!(out[3 + n * dim * es..].iter().all(| b | * b == 0xCD));
        for (i, h) in host.iter().enumerate() {
            let c = &body[i * es..i * es + es];
            let got = match dtype {
                DType::F32 => f32::from_le_bytes(c.try_into().unwrap()),
                DType::F16 => f16_to_f32Embedding(u16::from_le_bytes(c.try_into().unwrap())),
                _ => bf16_to_f32Embedding(u16::from_le_bytes(c.try_into().unwrap())),
            };
            if h.is_nan() {
                assert!(got.is_nan(), "{dtype:?} #{i}");
                continue;
            }
            let tol = match dtype {
                DType::F32 => 1e-6,
                DType::F16 => 2e-3,
                _ => 1.6e-2,
            };
            assert!(
                (got - h).abs() <= tol * h.abs() + 1e-6,
                "{dtype:?} #{i}: device {got} host {h}"
            );
        }
    }
    let _ = std::fs::remove_dir_all(&run.dir);
}
