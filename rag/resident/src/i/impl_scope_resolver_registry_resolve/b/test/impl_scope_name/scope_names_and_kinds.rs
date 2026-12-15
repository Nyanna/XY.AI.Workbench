use crate::c::entry_set::EntrySet;
use crate::d::scope::Scope;
use crate::a::scope_kind::ScopeKind;
use std::option::Option::None;
use crate::d::scope::Scope::All;
use crate::d::scope::Scope::Centroid;
use crate::d::scope::Scope::Prefix;
use crate::d::scope::Scope::Range;
use crate::d::scope::Scope::Set;
use crate::d::scope::Scope::Subtree;

#[test]
fn scope_names_and_kinds() {
    let cases = [
        (All, "all"),
        (Range { start: 5, end: 1 }, "range"),
        (Set(EntrySet::empty()), "set"),
        (Subtree { root: 1 }, "subtree"),
        (Prefix { bytes: vec![] }, "prefix"),
        (
            Centroid {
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
