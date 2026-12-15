use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn send_syncLayout() {
    fn check<T: Send + Sync>() {}
    check::<DTypeD>();
    check::<LayoutLayout>();
}
