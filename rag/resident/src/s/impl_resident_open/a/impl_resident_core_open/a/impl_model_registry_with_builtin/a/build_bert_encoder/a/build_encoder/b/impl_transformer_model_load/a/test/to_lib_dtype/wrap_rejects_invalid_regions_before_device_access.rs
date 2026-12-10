use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DType;
use crate::a::device_block::DeviceBlock;
#[cfg(test)]
use crate::k::fixture_or_skip::a::fixture_library_fn::a::fixture_library::FixtureLibrary;
use crate::b::layout::Layout;
use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::k::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::fixtureLibrary;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::region_library::regionLibrary;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::sequence::sequence;
use crate::e::wrap_region::wrap_region::wrap_region;
use std::result::Result::Err;

#[test]
    fn wrap_rejects_invalid_regions_before_device_access() {
        let bytes = sequence();
        let fx = fixture_or_skip!(& bytes);
        let layout = Layout::contiguous(&[4], DType::F32);
        assert!(
            matches!(unsafe { wrap_region(& fx.block, & regionLibrary(56, 16), & layout) },
            Err(AdapterError::OutOfBounds { .. }))
        );
        assert!(
            matches!(unsafe { wrap_region(& fx.block, & regionLibrary(2, 16), & layout) },
            Err(AdapterError::Misaligned { .. }))
        );
    }
