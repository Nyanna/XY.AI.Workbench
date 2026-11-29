use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Scope {
    pub layers: Vec<Vec<Node>>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Node {
    pub members: Vec<String>,
    pub inner: Scope,
}

struct Condensed {
    members: Vec<Vec<usize>>,
    deps: Vec<BTreeSet<usize>>,
    dependents: Vec<BTreeSet<usize>>,
}

pub fn arrange(edges: &BTreeMap<String, BTreeSet<String>>) -> Scope {
    let names: Vec<&String> = edges.keys().collect();
    let index: BTreeMap<&str, usize> = names
        .iter()
        .enumerate()
        .map(|(position, name)| (name.as_str(), position))
        .collect();
    let deps: Vec<Vec<usize>> = names
        .iter()
        .enumerate()
        .map(|(position, name)| {
            edges[*name]
                .iter()
                .filter_map(|target| index.get(target.as_str()).copied())
                .filter(|target| *target != position)
                .collect()
        })
        .collect();
    let graph = condense(&deps);
    let order = dependents_first(&graph);
    let parent = dominators(&graph, &order);
    let layer = layer_numbers(&graph, &parent, &order);
    let mut children = vec![Vec::new(); graph.members.len()];
    let mut top = Vec::new();
    for component in 0..graph.members.len() {
        match parent[component] {
            Some(owner) => children[owner].push(component),
            None => top.push(component),
        }
    }
    build(&top, &children, &layer, &graph, &names)
}

fn tarjan(deps: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let count = deps.len();
    let mut index = vec![usize::MAX; count];
    let mut low = vec![0; count];
    let mut on_stack = vec![false; count];
    let mut stack = Vec::new();
    let mut next = 0;
    let mut found = Vec::new();
    for root in 0..count {
        if index[root] != usize::MAX {
            continue;
        }
        index[root] = next;
        low[root] = next;
        next += 1;
        stack.push(root);
        on_stack[root] = true;
        let mut work = vec![(root, 0usize)];
        while let Some(&(node, cursor)) = work.last() {
            if cursor < deps[node].len() {
                work.last_mut().expect("frame exists").1 += 1;
                let target = deps[node][cursor];
                if index[target] == usize::MAX {
                    index[target] = next;
                    low[target] = next;
                    next += 1;
                    stack.push(target);
                    on_stack[target] = true;
                    work.push((target, 0));
                } else if on_stack[target] {
                    low[node] = low[node].min(index[target]);
                }
                continue;
            }
            work.pop();
            if let Some(&(parent, _)) = work.last() {
                low[parent] = low[parent].min(low[node]);
            }
            if low[node] == index[node] {
                let mut component = Vec::new();
                while let Some(member) = stack.pop() {
                    on_stack[member] = false;
                    component.push(member);
                    if member == node {
                        break;
                    }
                }
                component.sort_unstable();
                found.push(component);
            }
        }
    }
    found
}

fn condense(deps: &[Vec<usize>]) -> Condensed {
    let mut members = tarjan(deps);
    members.sort();
    let mut component_of = vec![0; deps.len()];
    for (component, nodes) in members.iter().enumerate() {
        for &node in nodes {
            component_of[node] = component;
        }
    }
    let mut lower = vec![BTreeSet::new(); members.len()];
    let mut upper = vec![BTreeSet::new(); members.len()];
    for (node, targets) in deps.iter().enumerate() {
        for &target in targets {
            let (from, to) = (component_of[node], component_of[target]);
            if from != to {
                lower[from].insert(to);
                upper[to].insert(from);
            }
        }
    }
    Condensed {
        members,
        deps: lower,
        dependents: upper,
    }
}

fn dependents_first(graph: &Condensed) -> Vec<usize> {
    let mut remaining: Vec<usize> = graph.dependents.iter().map(BTreeSet::len).collect();
    let mut ready: BTreeSet<usize> = (0..remaining.len())
        .filter(|component| remaining[*component] == 0)
        .collect();
    let mut order = Vec::with_capacity(remaining.len());
    while let Some(next) = ready.pop_first() {
        order.push(next);
        for &dependency in &graph.deps[next] {
            remaining[dependency] -= 1;
            if remaining[dependency] == 0 {
                ready.insert(dependency);
            }
        }
    }
    order
}

fn meet(
    mut left: usize,
    mut right: usize,
    parent: &[Option<usize>],
    depth: &[usize],
) -> Option<usize> {
    while left != right {
        if depth[left] >= depth[right] {
            left = parent[left]?;
        } else {
            right = parent[right]?;
        }
    }
    Some(left)
}

fn dominators(graph: &Condensed, order: &[usize]) -> Vec<Option<usize>> {
    let mut parent: Vec<Option<usize>> = vec![None; graph.members.len()];
    let mut depth = vec![0; graph.members.len()];
    for &component in order {
        let mut users = graph.dependents[component].iter().copied();
        let owner = users
            .next()
            .and_then(|first| {
                users.try_fold(first, |acc, user| meet(acc, user, &parent, &depth))
            });
        parent[component] = owner;
        depth[component] = owner.map_or(1, |own| depth[own] + 1);
    }
    parent
}

fn layer_numbers(
    graph: &Condensed,
    parent: &[Option<usize>],
    order: &[usize],
) -> Vec<usize> {
    let mut lower: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); graph.members.len()];
    for (from, targets) in graph.deps.iter().enumerate() {
        for &target in targets {
            if parent[target] == Some(from) {
                continue;
            }
            let mut sibling = from;
            while parent[sibling] != parent[target] {
                sibling = parent[sibling].expect("a user lies below the owner of its dependency");
            }
            lower[sibling].insert(target);
        }
    }
    let mut layer = vec![0; graph.members.len()];
    for &component in order.iter().rev() {
        layer[component] = lower[component]
            .iter()
            .map(|target| layer[*target] + 1)
            .max()
            .unwrap_or(0);
    }
    layer
}

fn build(
    group: &[usize],
    children: &[Vec<usize>],
    layer: &[usize],
    graph: &Condensed,
    names: &[&String],
) -> Scope {
    let height = group.iter().map(|component| layer[*component] + 1).max().unwrap_or(0);
    let mut layers: Vec<Vec<Node>> = (0..height).map(|_| Vec::new()).collect();
    for &component in group {
        let members = graph.members[component]
            .iter()
            .map(|member| names[*member].clone())
            .collect();
        let inner = build(&children[component], children, layer, graph, names);
        layers[layer[component]].push(Node { members, inner });
    }
    Scope { layers }
}

#[cfg(test)]
#[path = "test/topology.rs"]
mod tests;
