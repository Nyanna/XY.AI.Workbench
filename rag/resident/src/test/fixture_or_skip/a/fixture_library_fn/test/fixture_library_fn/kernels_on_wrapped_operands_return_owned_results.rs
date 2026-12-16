use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::device_block::DeviceBlock;
use crate::tests::fixture_or_skip::a::fixture_library_fn::a::fixture_library::FixtureLibrary;
use crate::b::layout_layout::LayoutLayout;
use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::tests::bytes_f32::bytes_f32;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::fixtureLibrary;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::tests::region_library::regionLibrary;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::tests::run_library::runLibrary;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::tests::sequence::sequence;
use crate::e::wrap_region::wrap_region::wrap_region;
use std::clone::Clone;
use std::ops::Index;

#[test]
    fn kernels_on_wrapped_operands_return_owned_results() {
        let bytes = sequence();
        let Some(fx) = fixtureLibrary(&bytes) else { return };
        let layout = LayoutLayout::contiguous(&[2, 2], DTypeD::F32);
        let a = unsafe { wrap_region(&fx.block, &regionLibrary(0, 16), &layout) }.unwrap();
        let b = unsafe { wrap_region(&fx.block, &regionLibrary(16, 16), &layout) }.unwrap();
        let out = runLibrary("add", &[a.clone(), b.clone()]).unwrap();
        assert!(! out[0].is_borrowed());
        assert_eq!(
            bytes_f32(& out[0].to_host_bytes().unwrap()), vec![4.0, 6.0, 8.0, 10.0]
        );
        let out = runLibrary("matmul", &[a, b]).unwrap();
        assert!(! out[0].is_borrowed());
        assert_eq!(
            bytes_f32(& out[0].to_host_bytes().unwrap()), vec![6.0, 7.0, 26.0, 31.0]
        );
        assert_eq!(fx.read(), bytes);
    }
