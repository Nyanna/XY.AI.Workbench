use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::device_block::DeviceBlock;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::fixture_library::FixtureLibrary;
use crate::b::layout_layout::LayoutLayout;
use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::f32_bytes_library::f32_bytesLibrary;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::fixture_library_fn::fixtureLibrary;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::region_library::regionLibrary;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::sequence::sequence;
use crate::e::wrap_region::wrap_region::wrap_region;
use std::clone::Clone;
use std::ops::Index;
use std::option::Option::Some;

#[test]
    fn write_from_hits_only_the_subrange() {
        let bytes = sequence();
        let Some(fx) = fixtureLibrary(&bytes) else {
            return;
        };
        let layout = LayoutLayout::contiguous(&[2, 3], DTypeD::F32);
        let w = unsafe { wrap_region(&fx.block, &regionLibrary(16, 24), &layout) }.unwrap();
        let new = vec![100.0f32, 101.0, 102.0, 103.0, 104.0, 105.0];
        w.write_from(&fx.tensor(new.clone(), &[2, 3])).unwrap();
        let after = fx.read();
        assert_eq!(after[..16], bytes[..16]);
        assert_eq!(after[40..], bytes[40..]);
        assert_eq!(after[16..40].to_vec(), f32_bytesLibrary(& new));
        assert_eq!(w.to_host_bytes().unwrap(), f32_bytesLibrary(& new));
    }
