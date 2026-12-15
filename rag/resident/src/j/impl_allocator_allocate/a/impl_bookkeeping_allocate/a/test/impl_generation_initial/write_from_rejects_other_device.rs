use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::device_block::DeviceBlock;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::fixture_library::FixtureLibrary;
use crate::b::layout_layout::LayoutLayout;
use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::cpu_f32::cpu_f32;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::fixture_library_fn::fixtureLibrary;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::region_library::regionLibrary;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::sequence::sequence;
use crate::e::wrap_region::wrap_region::wrap_region;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
    fn write_from_rejects_other_device() {
        let bytes = sequence();
        let Some(fx) = fixtureLibrary(&bytes) else {
            return;
        };
        let layout = LayoutLayout::contiguous(&[2], DTypeD::F32);
        let w = unsafe { wrap_region(&fx.block, &regionLibrary(0, 8), &layout) }.unwrap();
        let host = cpu_f32(vec![1.0, 2.0], &[2]);
        assert!(matches!(w.write_from(& host), Err(AdapterError::Mismatch(_))));
        assert!(
            matches!(w.write_from(& fx.tensor(vec![1.0; 3], & [3])),
            Err(AdapterError::Mismatch(_)))
        );
        assert_eq!(fx.read(), bytes);
    }
