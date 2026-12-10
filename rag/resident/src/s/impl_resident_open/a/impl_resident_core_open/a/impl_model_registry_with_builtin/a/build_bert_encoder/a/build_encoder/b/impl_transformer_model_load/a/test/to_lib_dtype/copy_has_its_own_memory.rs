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
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::sequence::sequence;
use crate::e::wrap_region::wrap_region::wrap_region;
use std::ops::Index;

#[test]
    fn copy_has_its_own_memory() {
        let bytes = sequence();
        let mut fx = fixture_or_skip!(& bytes);
        let layout = Layout::contiguous(&[2, 3], DType::F32);
        let w = unsafe { wrap_region(&fx.block, &regionLibrary(16, 24), &layout) }.unwrap();
        let c = w.to_owned_copy().unwrap();
        assert!(! c.is_borrowed());
        assert_eq!(c.to_host_bytes().unwrap(), bytes[16..40].to_vec());
        fx.write(&vec![0u8; 64]);
        assert_eq!(c.to_host_bytes().unwrap(), bytes[16..40].to_vec());
        assert_eq!(w.to_host_bytes().unwrap(), vec![0u8; 24]);
        c.write_from(&fx.tensor(vec![7.0; 6], &[2, 3])).unwrap();
        assert_eq!(fx.read(), vec![0u8; 64]);
        assert_eq!(bytes_f32(& c.to_host_bytes().unwrap()), vec![7.0; 6]);
    }
