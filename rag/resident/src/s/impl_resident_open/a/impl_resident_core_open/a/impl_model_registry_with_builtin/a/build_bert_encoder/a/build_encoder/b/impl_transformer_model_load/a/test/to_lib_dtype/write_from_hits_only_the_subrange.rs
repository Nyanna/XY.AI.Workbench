use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DType;
use crate::a::device_block::DeviceBlock;
#[cfg(test)]
use crate::k::fixture_or_skip::a::fixture_library_fn::a::fixture_library::FixtureLibrary;
use crate::b::layout::Layout;
use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::f32_bytes_library::f32_bytesLibrary;
#[cfg(test)]
use crate::k::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::fixtureLibrary;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::region_library::regionLibrary;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::sequence::sequence;
use crate::e::wrap_region::wrap_region::wrap_region;
use std::clone::Clone;
use std::ops::Index;

#[test]
    fn write_from_hits_only_the_subrange() {
        let bytes = sequence();
        let fx = fixture_or_skip!(& bytes);
        let layout = Layout::contiguous(&[2, 3], DType::F32);
        let w = unsafe { wrap_region(&fx.block, &regionLibrary(16, 24), &layout) }.unwrap();
        let new = vec![100.0f32, 101.0, 102.0, 103.0, 104.0, 105.0];
        w.write_from(&fx.tensor(new.clone(), &[2, 3])).unwrap();
        let after = fx.read();
        assert_eq!(after[..16], bytes[..16]);
        assert_eq!(after[40..], bytes[40..]);
        assert_eq!(after[16..40].to_vec(), f32_bytesLibrary(& new));
        assert_eq!(w.to_host_bytes().unwrap(), f32_bytesLibrary(& new));
    }
