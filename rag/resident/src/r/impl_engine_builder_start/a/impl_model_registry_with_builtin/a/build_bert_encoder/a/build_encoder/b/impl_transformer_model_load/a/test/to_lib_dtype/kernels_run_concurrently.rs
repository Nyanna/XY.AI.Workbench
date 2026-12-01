use crate::a::adapter_error::AdapterError;
use crate::c::lib_kernel_entry::LibKernelEntry;
use crate::a::lib_tensor::LibTensor;
use crate::d::library_kernel_source::LibraryKernelSource;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::bytes_f32::bytes_f32;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::cpu_f32::cpu_f32;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use std::clone::Clone;
use std::ops::Fn;
use std::ops::Index;

#[test]
fn kernels_run_concurrently() {
    let source = library_kernel_source();
    std::thread::scope(|s| {
        for i in 0..8 {
            let source = source.clone();
            s.spawn(move || {
                let a = cpu_f32(vec![i as f32; 4], &[2, 2]);
                let b = cpu_f32(vec![1.0; 4], &[2, 2]);
                let out = (source.get("add").unwrap().run)(&[a, b]).unwrap();
                assert_eq!(
                    bytes_f32(& out[0].to_host_bytes().unwrap()), vec![i as f32 + 1.0; 4]
                );
            });
        }
    });
}
