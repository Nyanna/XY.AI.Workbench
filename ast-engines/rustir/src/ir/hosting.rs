use std::collections::{BTreeMap, BTreeSet};
use crate::ir::{dependents, Object, ObjectKind, ObjectTable};
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Hosting {
    pub hosts: BTreeMap<String, String>,
    pub edges: BTreeMap<String, BTreeSet<String>>,
}
pub fn requires_test(gate: &str) -> bool {
    let gate = gate.trim();
    if gate == "test" {
        return true;
    }
    gate.strip_prefix("all(")
        .and_then(|rest| rest.strip_suffix(')'))
        .is_some_and(|inner| split_top_level(inner).into_iter().any(requires_test))
}
fn split_top_level(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut quoted = false;
    let mut start = 0;
    for (position, symbol) in text.char_indices() {
        match symbol {
            '"' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => depth = depth.saturating_sub(1),
            ',' if !quoted && depth == 0 => {
                parts.push(&text[start..position]);
                start = position + 1;
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    parts
}
fn has_test_attribute(body: &str) -> bool {
    body.lines()
        .map(str::trim)
        .filter_map(|line| line.strip_prefix("#["))
        .map(|rest| rest.split(['(', ']', ' ']).next().unwrap_or_default())
        .any(|path| path == "test" || path.ends_with("::test"))
}
fn is_test(object: &Object, gate: Option<&String>) -> bool {
    object.kind != ObjectKind::Macro
        && (gate.is_some_and(|predicate| requires_test(predicate))
            || has_test_attribute(&object.body))
}
fn internal_edges(table: &ObjectTable) -> BTreeMap<String, BTreeSet<String>> {
    table
        .iter()
        .map(|object| {
            let deps = object
                .dependencies
                .iter()
                .filter(|name| **name != object.name && table.contains(name))
                .cloned()
                .collect();
            (object.name.clone(), deps)
        })
        .collect()
}
fn test_objects(
    table: &ObjectTable,
    gates: &BTreeMap<String, String>,
    users: &BTreeMap<String, BTreeSet<String>>,
) -> BTreeSet<String> {
    let mut tests: BTreeSet<String> = table
        .iter()
        .filter(|object| is_test(object, gates.get(&object.name)))
        .map(|object| object.name.clone())
        .collect();
    loop {
        let stray: Vec<String> = tests
            .iter()
            .filter(|name| {
                users
                    .get(*name)
                    .is_some_and(|set| set.iter().any(|user| !tests.contains(user)))
            })
            .cloned()
            .collect();
        if stray.is_empty() {
            return tests;
        }
        for name in stray {
            tests.remove(&name);
        }
    }
}
fn test_groups(
    tests: &BTreeSet<String>,
    edges: &BTreeMap<String, BTreeSet<String>>,
) -> Vec<BTreeSet<String>> {
    let mut linked: BTreeMap<&String, BTreeSet<&String>> = BTreeMap::new();
    for name in tests {
        linked.entry(name).or_default();
        for dependency in edges[name].iter().filter(|dep| tests.contains(*dep)) {
            linked.entry(name).or_default().insert(dependency);
            linked.entry(dependency).or_default().insert(name);
        }
    }
    let mut seen: BTreeSet<&String> = BTreeSet::new();
    let mut groups = Vec::new();
    for start in tests {
        if !seen.insert(start) {
            continue;
        }
        let mut group = BTreeSet::new();
        let mut pending = vec![start];
        while let Some(name) = pending.pop() {
            group.insert(name.clone());
            for next in linked[name].iter().copied() {
                if seen.insert(next) {
                    pending.push(next);
                }
            }
        }
        groups.push(group);
    }
    groups
}
struct Graph {
    names: Vec<String>,
    index: BTreeMap<String, usize>,
    deps: Vec<Vec<usize>>,
}
impl Graph {
    fn reach(&self, from: usize) -> Vec<bool> {
        let mut seen = vec![false; self.names.len()];
        let mut pending = vec![from];
        while let Some(node) = pending.pop() {
            for &next in &self.deps[node] {
                if !seen[next] {
                    seen[next] = true;
                    pending.push(next);
                }
            }
        }
        seen
    }
}
fn pick_host(
    table: &ObjectTable,
    graph: &Graph,
    used: &[usize],
    reach: &BTreeMap<usize, Vec<bool>>,
) -> Option<usize> {
    let size = |node: &usize| reach[node].iter().filter(|flag| **flag).count();
    used.iter()
        .copied()
        .filter(|node| {
            table.get(&graph.names[*node]).is_some_and(|o| o.kind != ObjectKind::Macro)
        })
        .filter(|node| {
            used.iter()
                .all(|other| {
                    other == node || !reach[other][*node] || reach[node][*other]
                })
        })
        .max_by(|left, right| {
            size(left)
                .cmp(&size(right))
                .then_with(|| graph.names[*right].cmp(&graph.names[*left]))
        })
}
pub fn host_tests(table: &ObjectTable, gates: &BTreeMap<String, String>) -> Hosting {
    let edges = internal_edges(table);
    let users = dependents(table);
    let tests = test_objects(table, gates, &users);
    let names: Vec<String> = edges
        .keys()
        .filter(|name| !tests.contains(*name))
        .cloned()
        .collect();
    let index: BTreeMap<String, usize> = names
        .iter()
        .enumerate()
        .map(|(position, name)| (name.clone(), position))
        .collect();
    let deps = names
        .iter()
        .map(|name| {
            edges[name].iter().filter_map(|dep| index.get(dep).copied()).collect()
        })
        .collect();
    let mut graph = Graph { names, index, deps };
    let mut hosts = BTreeMap::new();
    let mut unhosted: BTreeSet<String> = BTreeSet::new();
    for group in test_groups(&tests, &edges) {
        let used: Vec<usize> = group
            .iter()
            .flat_map(|test| edges[test].iter())
            .filter_map(|dep| graph.index.get(dep).copied())
            .collect::<BTreeSet<usize>>()
            .into_iter()
            .collect();
        let reach: BTreeMap<usize, Vec<bool>> = used
            .iter()
            .map(|node| (*node, graph.reach(*node)))
            .collect();
        let Some(host) = pick_host(table, &graph, &used, &reach) else {
            unhosted.extend(group);
            continue;
        };
        for other in used
            .iter()
            .filter(|other| **other != host && !reach[&host][**other])
        {
            graph.deps[host].push(*other);
        }
        for test in group {
            hosts.insert(test, graph.names[host].clone());
        }
    }
    let mut layout_edges: BTreeMap<String, BTreeSet<String>> = graph
        .names
        .iter()
        .zip(&graph.deps)
        .map(|(name, targets)| {
            (
                name.clone(),
                targets.iter().map(|target| graph.names[*target].clone()).collect(),
            )
        })
        .collect();
    for name in unhosted {
        let deps = edges[&name].clone();
        layout_edges.insert(name, deps);
    }
    Hosting {
        hosts,
        edges: layout_edges,
    }
}
#[cfg(test)]
#[path = "test/hosting.rs"]
mod tests;
