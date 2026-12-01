use crate::f::impl_default_for_gpu_config::a::default_headroom::DEFAULT_HEADROOM;

#[test]
fn default_headroom_value() {
    assert_eq!(DEFAULT_HEADROOM, 512 * 1024 * 1024);
}
