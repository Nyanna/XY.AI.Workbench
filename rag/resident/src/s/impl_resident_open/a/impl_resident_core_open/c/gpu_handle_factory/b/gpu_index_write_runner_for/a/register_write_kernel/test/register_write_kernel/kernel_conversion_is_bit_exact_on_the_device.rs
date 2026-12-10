use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::gpu_run::GpuRun;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::lcg_embedding::LcgEmbedding;
use crate::d::output_error::OutputError;
use crate::f::write_embeddings::a::encode_f32_slice::encode_f32_slice;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::f16_table_embedding::f16_tableEmbedding;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::gpu_run_fn::gpu_run;
use std::iter::Extend;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::vec::Vec;

#[test]
fn kernel_conversion_is_bit_exact_on_the_device() {
    let dim = 40usize;
    let Some(run) = gpu_run(dim as u32, "exact") else { return };
    let table = f16_tableEmbedding();
    let mut input: Vec<f32> = Vec::new();
    for lo in (0..0x7BFFusize).step_by(7) {
        let mid = ((table[lo] + table[lo + 1]) / 2.0) as f32;
        let b = mid.to_bits();
        input.extend([f32::from_bits(b - 1), mid, f32::from_bits(b + 1)]);
    }
    let mut rng = LcgEmbedding(99);
    for _ in 0..30_000 {
        input.push(f32::from_bits(rng.next()));
    }
    input
        .extend([
            0.0,
            -0.0,
            1.0,
            65504.0,
            65520.0,
            1e10,
            -1e10,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NAN,
            2f32.powi(-24),
            2f32.powi(-25),
            f32::MAX,
            f32::MIN_POSITIVE,
        ]);
    let signed: Vec<f32> = input.iter().flat_map(|x| [*x, -*x]).collect();
    input = signed;
    while input.len() % dim != 0 {
        input.push(0.5);
    }
    for dtype in [DType::F32, DType::F16, DType::BF16] {
        let Some(out) = run.run(&input, false, dtype) else { break };
        let want = encode_f32_slice(&input, dtype).unwrap();
        assert_eq!(& out[..3], & [0xCD; 3], "guard before");
        assert_eq!(& out[3..3 + want.len()], & want[..], "{dtype:?}");
        assert!(
            out[3 + want.len()..].iter().all(| b | * b == 0xCD), "guard after {dtype:?}"
        );
    }
    let _ = std::fs::remove_dir_all(&run.dir);
}
