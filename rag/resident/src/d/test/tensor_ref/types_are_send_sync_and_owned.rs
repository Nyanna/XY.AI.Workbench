use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_sync_and_owned() {
    fn assert_send_sync<T: Send + Sync>() {}
    fn assert_static<T: 'static>() {}
    assert_send_sync::<AccessRegion>();
    assert_send_sync::<TensorRef>();
    assert_send_sync::<AccessError>();
    assert_send_sync::<TensorRefError>();
    assert_static::<AccessRegion>();
    assert_static::<TensorRef>();
    assert_static::<AccessError>();
}
