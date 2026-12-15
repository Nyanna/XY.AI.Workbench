use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DTypeD;
use crate::a::device_block::DeviceBlock;
use crate::tests::fixture_or_skip::a::fixture_library_fn::a::fixture_library::FixtureLibrary;
use crate::b::layout::LayoutLayout;
use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::f32_bytes_library::f32_bytesLibrary;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::fixtureLibrary;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::region_library::regionLibrary;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::sequence::sequence;
use crate::e::wrap_region::wrap_region::wrap_region;
use std::clone::Clone;
use std::ops::IndexMut;

#[test]
    fn write_from_on_wrapped_view_leaves_neighbours() {
        let bytes = sequence();
        let Some(fx) = fixtureLibrary(&bytes) else {
            return;
        };
        let layout = LayoutLayout::contiguous(&[16], DTypeD::F32);
        let w = unsafe { wrap_region(&fx.block, &regionLibrary(0, 64), &layout) }.unwrap();
        let part = LibTensor::from_lib(w.lib().narrow(0, 5, 2).unwrap());
        part.write_from(&fx.tensor(vec![- 1.0, - 2.0], &[2])).unwrap();
        let mut expected = bytes.clone();
        expected[20..28].copy_from_slice(&f32_bytesLibrary(&[-1.0, -2.0]));
        assert_eq!(fx.read(), expected);
    }
