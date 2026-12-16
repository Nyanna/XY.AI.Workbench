use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::device_block::DeviceBlock;
use crate::tests::fixture_or_skip::a::fixture_library_fn::a::fixture_library::FixtureLibrary;
use crate::b::layout_layout::LayoutLayout;
use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::fixtureLibrary;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::tests::region_library::regionLibrary;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::tests::sequence::sequence;
use crate::e::wrap_region::wrap_region::wrap_region;
use std::result::Result::Err;

#[test]
    fn wrap_rejects_invalid_regions_before_device_access() {
        let bytes = sequence();
        let Some(fx) = fixtureLibrary(&bytes) else { return };
        let layout = LayoutLayout::contiguous(&[4], DTypeD::F32);
        assert!(
            matches!(unsafe { wrap_region(& fx.block, & regionLibrary(56, 16), & layout) },
            Err(AdapterError::OutOfBounds { .. }))
        );
        assert!(
            matches!(unsafe { wrap_region(& fx.block, & regionLibrary(2, 16), & layout) },
            Err(AdapterError::Misaligned { .. }))
        );
    }
