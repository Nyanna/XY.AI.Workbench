use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DType;
use crate::a::device_block::DeviceBlock;
#[cfg(test)]
use crate::k::fixture_or_skip::a::fixture_library_fn::a::fixture_library::FixtureLibrary;
use crate::b::layout::Layout;
use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::bytes_f32::bytes_f32;
#[cfg(test)]
use crate::k::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::fixtureLibrary;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::region_library::regionLibrary;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::run_library::runLibrary;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::sequence::sequence;
use crate::e::wrap_region::wrap_region::wrap_region;
use std::clone::Clone;
use std::ops::Index;

#[test]
    fn kernels_on_wrapped_operands_return_owned_results() {
        let bytes = sequence();
        let fx = fixture_or_skip!(& bytes);
        let layout = Layout::contiguous(&[2, 2], DType::F32);
        let a = unsafe { wrap_region(&fx.block, &regionLibrary(0, 16), &layout) }.unwrap();
        let b = unsafe { wrap_region(&fx.block, &regionLibrary(16, 16), &layout) }.unwrap();
        let out = runLibrary("add", &[a.clone(), b.clone()]).unwrap();
        assert!(! out[0].is_borrowed());
        assert_eq!(
            bytes_f32(& out[0].to_host_bytes().unwrap()), vec![4.0, 6.0, 8.0, 10.0]
        );
        let out = runLibrary("matmul", &[a, b]).unwrap();
        assert!(! out[0].is_borrowed());
        assert_eq!(
            bytes_f32(& out[0].to_host_bytes().unwrap()), vec![6.0, 7.0, 26.0, 31.0]
        );
        assert_eq!(fx.read(), bytes);
    }
