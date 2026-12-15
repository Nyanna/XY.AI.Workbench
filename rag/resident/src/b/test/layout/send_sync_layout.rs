use crate::a::d_type::DTypeD;
use crate::b::layout::LayoutLayout;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn send_syncLayout() {
    fn check<T: Send + Sync>() {}
    check::<DTypeD>();
    check::<LayoutLayout>();
}
