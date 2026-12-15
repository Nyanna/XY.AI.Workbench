use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DTypeD;
use crate::a::device_block::DeviceBlock;
use crate::tests::fixture_or_skip::a::fixture_library_fn::a::fixture_library::FixtureLibrary;
use crate::b::layout::LayoutLayout;
use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::fixtureLibrary;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::region_library::regionLibrary;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::sequence::sequence;
use crate::e::wrap_region::wrap_region::wrap_region;
use std::clone::Clone;
use std::iter::Iterator;
use std::mem::drop;
use std::ops::Index;
use std::vec::Vec;

#[test]
    fn dropping_tensor_keeps_block_intact() {
        let bytes = sequence();
        let Some(mut fx) = fixtureLibrary(&bytes) else {
            return;
        };
        let layout = LayoutLayout::contiguous(&[4], DTypeD::F32);
        let t = unsafe { wrap_region(&fx.block, &regionLibrary(8, 16), &layout) }.unwrap();
        let clone = t.clone();
        let view = t.lib().narrow(0, 1, 2).unwrap();
        drop(t);
        drop(clone);
        drop(view);
        assert_eq!(fx.read(), bytes);
        let fresh: Vec<u8> = (0u8..64).rev().collect();
        fx.write(&fresh);
        assert_eq!(fx.read(), fresh);
        let again = unsafe { wrap_region(&fx.block, &regionLibrary(8, 16), &layout) }.unwrap();
        assert_eq!(again.to_host_bytes().unwrap(), fresh[8..24].to_vec());
    }
