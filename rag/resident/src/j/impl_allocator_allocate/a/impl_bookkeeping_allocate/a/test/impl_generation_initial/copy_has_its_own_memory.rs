use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::device_block::DeviceBlock;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::fixture_library::FixtureLibrary;
use crate::b::layout_layout::LayoutLayout;
use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::bytes_f32::bytes_f32;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::fixture_library_fn::fixtureLibrary;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::region_library::regionLibrary;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::sequence::sequence;
use crate::e::wrap_region::wrap_region::wrap_region;
use std::ops::Index;
use std::option::Option::Some;

#[test]
    fn copy_has_its_own_memory() {
        let bytes = sequence();
        let Some(mut fx) = fixtureLibrary(&bytes) else {
            return;
        };
        let layout = LayoutLayout::contiguous(&[2, 3], DTypeD::F32);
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
