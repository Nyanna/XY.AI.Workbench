use crate::a::d_type::DTypeD;
use crate::a::lane_kind::LaneKind;
use crate::c::launch_key::LaunchKey;
use crate::a::variant::Variant;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::key_of::key_of;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;
use crate::a::lane_kind::LaneKind::Insert;

#[test]
fn every_key_field_counts() {
    let base = key_of("op");
    let mut other = base.clone();
    other.operation = "other".to_string();
    assert_ne!(base, other);
    let mut other = base.clone();
    other.dtype = DTypeD::F16;
    assert_ne!(base, other);
    let mut other = base.clone();
    other.variant = Variant {
        dim: Some(384),
        tile: None,
    };
    assert_ne!(base, other);
    let mut other = base.clone();
    other.lane_class = Insert;
    assert_ne!(base, other);
}
