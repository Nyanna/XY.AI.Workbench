use crate::c::entry_set::EntrySet;
use crate::d::scope::Scope;
use crate::a::scope_kind::ScopeKind;
use std::option::Option::None;

#[test]
fn scope_names_and_kinds() {
    let cases = [
        (Scope::All, "all"),
        (Scope::Range { start: 5, end: 1 }, "range"),
        (Scope::Set(EntrySet::empty()), "set"),
        (Scope::Subtree { root: 1 }, "subtree"),
        (Scope::Prefix { bytes: vec![] }, "prefix"),
        (
            Scope::Centroid {
                count: 3,
                radius: None,
            },
            "centroid",
        ),
    ];
    for (s, n) in cases {
        assert_eq!(s.name(), n);
        assert_eq!(s.kind().name(), n);
    }
    assert_eq!(
        Scope::Set(EntrySet::from_ids([1, 2])), Scope::Set(EntrySet::from_ranges([1..3]))
    );
}
