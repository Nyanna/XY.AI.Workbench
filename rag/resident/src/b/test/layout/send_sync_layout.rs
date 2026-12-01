use crate::a::d_type::DType;
use crate::b::layout::Layout;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn send_syncLayout() {
    fn check<T: Send + Sync>() {}
    check::<DType>();
    check::<Layout>();
}
