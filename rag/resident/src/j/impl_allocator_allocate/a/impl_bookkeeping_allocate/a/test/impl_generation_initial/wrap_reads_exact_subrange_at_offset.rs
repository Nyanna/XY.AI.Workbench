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
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
    fn wrap_reads_exact_subrange_at_offset() {
        let bytes = sequence();
        let Some(fx) = fixtureLibrary(&bytes) else {
            return;
        };
        let layout = LayoutLayout::contiguous(&[2, 3], DTypeD::F32);
        let t = unsafe { wrap_region(&fx.block, &regionLibrary(16, 24), &layout) }.unwrap();
        assert!(t.is_borrowed());
        assert_eq!(t.dims(), & [2, 3]);
        assert_eq!(t.dtype(), Ok(DTypeD::F32));
        assert!(t.lib().device().is_cuda());
        assert_eq!(t.to_host_bytes().unwrap(), bytes[16..40].to_vec());
    }
