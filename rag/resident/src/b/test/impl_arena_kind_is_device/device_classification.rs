use crate::a::arena_kind::ArenaKind;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn device_classification() {
    let dev: Vec<_> = ArenaKind::ALL.iter().filter(|k| k.is_device()).collect();
    assert_eq!(
        dev, vec![& ArenaKind::Weights, & ArenaKind::IndexSegments, &
        ArenaKind::Workspace, & ArenaKind::ParameterBlock]
    );
    assert!(! ArenaKind::Staging.is_device());
    assert!(! ArenaKind::MappedHost.is_device());
}
