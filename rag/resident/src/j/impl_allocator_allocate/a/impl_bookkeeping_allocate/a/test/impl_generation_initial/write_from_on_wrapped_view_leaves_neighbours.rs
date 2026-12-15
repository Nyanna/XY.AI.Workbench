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
use std::ops::IndexMut;
use std::option::Option::Some;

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
