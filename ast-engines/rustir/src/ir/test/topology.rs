use super::*;
fn edges(entries: &[(&str, &[&str])]) -> BTreeMap<String, BTreeSet<String>> {
    entries
        .iter()
        .map(|(name, deps)| {
            (name.to_string(), deps.iter().map(|dep| dep.to_string()).collect())
        })
        .collect()
}
fn layer_names(scope: &Scope) -> Vec<Vec<String>> {
    scope
        .layers
        .iter()
        .map(|layer| layer.iter().flat_map(|node| node.members.clone()).collect())
        .collect()
}
fn names(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}
#[test]
fn an_empty_graph_has_no_layers() {
    assert!(arrange(& BTreeMap::new()).layers.is_empty());
}
#[test]
fn objects_without_dependencies_form_the_lowest_layer() {
    let scope = arrange(&edges(&[("A", &[]), ("B", &[]), ("C", &[])]));
    assert_eq!(layer_names(& scope), vec![names(& ["A", "B", "C"])]);
}
#[test]
fn shared_dependencies_sit_below_all_their_users() {
    let scope = arrange(
        &edges(
            &[
                ("Top", &["Left", "Right"]),
                ("Left", &["Base"]),
                ("Right", &["Base"]),
                ("Base", &[]),
            ],
        ),
    );
    assert_eq!(layer_names(& scope).len(), 1);
    let top = &scope.layers[0][0];
    assert_eq!(top.members, names(& ["Top"]));
    assert_eq!(
        layer_names(& top.inner), vec![names(& ["Base"]), names(& ["Left", "Right"])]
    );
}
#[test]
fn a_dependency_with_a_single_user_moves_into_that_user() {
    let scope = arrange(&edges(&[("Alpha", &["Beta"]), ("Beta", &[]), ("Other", &[])]));
    assert_eq!(layer_names(& scope), vec![names(& ["Alpha", "Other"])]);
    let alpha = &scope.layers[0][0];
    assert_eq!(layer_names(& alpha.inner), vec![names(& ["Beta"])]);
    assert!(scope.layers[0] [1].inner.layers.is_empty());
}
#[test]
fn dependencies_shared_by_unrelated_users_stay_in_the_common_scope() {
    let scope = arrange(
        &edges(&[("A", &["Shared"]), ("B", &["Shared"]), ("Shared", &[])]),
    );
    assert_eq!(layer_names(& scope), vec![names(& ["Shared"]), names(& ["A", "B"])]);
}
#[test]
fn exclusive_chains_nest_level_by_level() {
    let scope = arrange(&edges(&[("A", &["B"]), ("B", &["C"]), ("C", &[])]));
    let a = &scope.layers[0][0];
    let b = &a.inner.layers[0][0];
    let c = &b.inner.layers[0][0];
    assert_eq!(
        (a.members.clone(), b.members.clone(), c.members.clone()), (names(& ["A"]),
        names(& ["B"]), names(& ["C"]))
    );
}
#[test]
fn a_user_deeper_in_a_scope_keeps_its_dependency_in_a_lower_layer() {
    let scope = arrange(
        &edges(
            &[
                ("Top", &["Mid", "Base"]),
                ("Mid", &["Leaf", "Base"]),
                ("Leaf", &[]),
                ("Base", &[]),
            ],
        ),
    );
    let top = &scope.layers[0][0];
    assert_eq!(top.members, names(& ["Top"]));
    assert_eq!(layer_names(& top.inner), vec![names(& ["Base"]), names(& ["Mid"])]);
    let mid = &top.inner.layers[1][0];
    assert_eq!(layer_names(& mid.inner), vec![names(& ["Leaf"])]);
}
#[test]
fn cycles_share_one_node() {
    let scope = arrange(&edges(&[("A", &["B"]), ("B", &["A"]), ("C", &["A"])]));
    assert_eq!(layer_names(& scope), vec![names(& ["C"])]);
    let c = &scope.layers[0][0];
    assert_eq!(layer_names(& c.inner), vec![names(& ["A", "B"])]);
}
#[test]
fn self_and_unknown_edges_are_ignored() {
    let scope = arrange(&edges(&[("A", &["A", "Missing"])]));
    assert_eq!(layer_names(& scope), vec![names(& ["A"])]);
}
#[test]
fn long_exclusive_chains_nest_without_overflowing() {
    let count = 2000;
    let entries: BTreeMap<String, BTreeSet<String>> = (0..count)
        .map(|number| {
            let deps = if number + 1 < count {
                BTreeSet::from([format!("n{:05}", number + 1)])
            } else {
                BTreeSet::new()
            };
            (format!("n{number:05}"), deps)
        })
        .collect();
    let scope = arrange(&entries);
    let mut depth = 0;
    let mut current = &scope;
    while let Some(node) = current.layers.first().and_then(|layer| layer.first()) {
        depth += 1;
        current = &node.inner;
    }
    assert_eq!(depth, count);
}
