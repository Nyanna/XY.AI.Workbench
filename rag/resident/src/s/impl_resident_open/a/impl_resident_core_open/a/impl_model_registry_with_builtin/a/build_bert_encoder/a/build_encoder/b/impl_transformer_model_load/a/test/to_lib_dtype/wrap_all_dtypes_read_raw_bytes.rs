use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::all_dtypes::ALL_DTYPES;
use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DTypeD;
use crate::a::device_block::DeviceBlock;
use crate::tests::fixture_or_skip::a::fixture_library_fn::a::fixture_library::FixtureLibrary;
use crate::b::layout::LayoutLayout;
use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::fixtureLibrary;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::region_library::regionLibrary;
use crate::e::wrap_region::wrap_region::wrap_region;
use std::iter::Iterator;
use std::ops::Index;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
    fn wrap_all_dtypes_read_raw_bytes() {
        let bytes: Vec<u8> = (0u8..64).collect();
        let Some(fx) = fixtureLibrary(&bytes) else {
            return;
        };
        for d in ALL_DTYPES {
            let size = d.size_in_bytes() as u64;
            let layout = LayoutLayout::contiguous(&[3], d);
            let t = unsafe {
                wrap_region(&fx.block, &regionLibrary(size * 2, size * 3), &layout)
            }
                .unwrap();
            assert_eq!(t.dtype(), Ok(d));
            let from = (size * 2) as usize;
            assert_eq!(
                t.to_host_bytes().unwrap(), bytes[from..from + (size * 3) as usize]
                .to_vec()
            );
        }
    }
