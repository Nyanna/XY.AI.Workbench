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
use std::ops::Index;

#[test]
    fn concurrent_wrapping() {
        let bytes = sequence();
        let fx = fixture_or_skip!(& bytes);
        let block = &fx.block;
        let expected = &bytes;
        std::thread::scope(|s| {
            for i in 0..8u64 {
                s.spawn(move || {
                    let layout = Layout::contiguous(&[2], DType::F32);
                    let off = (i % 4) * 8;
                    let t = unsafe { wrap_region(block, &regionLibrary(off, 8), &layout) }
                        .unwrap();
                    let from = off as usize;
                    assert_eq!(
                        t.to_host_bytes().unwrap(), expected[from..from + 8].to_vec()
                    );
                });
            }
        });
    }
