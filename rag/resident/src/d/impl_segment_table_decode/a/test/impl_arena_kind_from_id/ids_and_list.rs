use crate::a::arena_kind::ArenaKind;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn ids_and_list() {
    assert_eq!(ArenaKind::ALL.len(), 6);
    for (i, k) in ArenaKind::ALL.iter().enumerate() {
        assert_eq!(k.id(), i as u32);
        assert_eq!(ArenaKind::from_id(k.id()), Some(* k));
    }
    assert_eq!(ArenaKind::ALL[0], ArenaKind::Weights);
    assert_eq!(ArenaKind::ALL[5], ArenaKind::MappedHost);
    assert_eq!(ArenaKind::from_id(6), None);
    assert_eq!(ArenaKind::from_id(u32::MAX), None);
}
