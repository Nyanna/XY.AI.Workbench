use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::device_block::DeviceBlock;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::fixture_library::FixtureLibrary;
use crate::b::layout_layout::LayoutLayout;
use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::fixture_library_fn::fixtureLibrary;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::region_library::regionLibrary;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::sequence::sequence;
use crate::e::wrap_region::wrap_region::wrap_region;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
    fn wrap_rejects_invalid_regions_before_device_access() {
        let bytes = sequence();
        let Some(fx) = fixtureLibrary(&bytes) else {
            return;
        };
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
