use std::collections::{BTreeMap, BTreeSet};
use crate::emit::imports::local_name;
use crate::emit::visibility::is_public;
use crate::ir::{dependents, host_tests, Object, ObjectTable, Project};
use crate::ir::ObjectKind::{Impl, Macro};
use std::iter::once;
use syn::parse_file;
pub const FOLD_BELOW_LINES: usize = 10;
pub struct Folded {
    pub project: Project,
    pub hosts: BTreeMap<String, String>,
}
pub fn fold_small(project: &Project, below: usize) -> Folded {
    let mut hosts = direct_hosts(project, below);
    break_cycles(&mut hosts);
    while let Some(victim) = clashing_member(project, &hosts) {
        hosts.remove(&victim);
    }
    let hosts: BTreeMap<String, String> = hosts
        .keys()
        .filter_map(|name| Some((name.clone(), root_of(&hosts, name)?.to_string())))
        .collect();
    let mut folded = project.clone();
    folded.objects = merge_objects(&project.objects, &hosts);
    Folded { project: folded, hosts }
}
fn is_private_item(body: &str) -> bool {
    parse_file(body).is_ok_and(|file| !is_public(&file))
}
fn direct_hosts(project: &Project, below: usize) -> BTreeMap<String, String> {
    let table = &project.objects;
    let users = dependents(table);
    let roots = project
        .root_exports
        .iter()
        .map(|export| export.target.as_str())
        .collect();
    let tests: BTreeSet<String> = host_tests(table, &project.gates, &roots)
        .groups
        .into_iter()
        .flat_map(|group| group.tests)
        .collect();
    let targets: BTreeSet<&str> = project
        .aliases
        .values()
        .flat_map(|aliases| aliases.values().map(String::as_str))
        .chain(
            table
                .iter()
                .flat_map(|object| {
                    object
                        .dependencies
                        .iter()
                        .filter_map(|dep| {
                            table.variant_import(dep).map(|(parent, _)| parent)
                        })
                }),
        )
        .collect();
    let foldable = |object: &Object| {
        object.kind != Macro && object.kind != Impl
            && !project.members.contains_key(&object.name)
            && project.binary_entry.as_deref() != Some(object.name.as_str())
            && object.body.lines().count() < below && !tests.contains(&object.name)
            && !targets.contains(object.name.as_str())
            && !project.is_exported(&object.name)
            && !project.gates.contains_key(&object.name)
            && !project.aliases.contains_key(&object.name)
            && !project.module_aliases.contains_key(&object.name)
            && !object.dependencies.iter().any(|dep| table.variant_import(dep).is_some())
            && is_private_item(&object.body)
    };
    table
        .iter()
        .filter(|object| foldable(object))
        .filter_map(|object| {
            let mut owners = users.get(&object.name)?.iter();
            let owner = owners.next()?;
            let hostable = table
                .get(owner)
                .is_some_and(|host| { host.kind != Macro && !tests.contains(owner) });
            (owners.next().is_none() && hostable)
                .then(|| (object.name.clone(), owner.clone()))
        })
        .collect()
}
fn root_of<'a>(hosts: &'a BTreeMap<String, String>, name: &'a str) -> Option<&'a str> {
    let mut current = name;
    for _ in 0..=hosts.len() {
        match hosts.get(current) {
            Some(next) => current = next,
            None => return Some(current),
        }
    }
    None
}
fn break_cycles(hosts: &mut BTreeMap<String, String>) {
    for name in hosts.keys().cloned().collect::<Vec<_>>() {
        if root_of(hosts, &name).is_some() {
            continue;
        }
        let mut on_cycle = name;
        for _ in 0..hosts.len() {
            on_cycle = hosts[&on_cycle].clone();
        }
        hosts.remove(&on_cycle);
    }
}
fn imported<'a>(table: &ObjectTable, object: &'a Object) -> BTreeSet<&'a str> {
    object
        .dependencies
        .iter()
        .filter(|path| {
            table.variant_import(path).is_some()
                || path.contains("::") && !path.starts_with("crate::")
        })
        .filter(|path| !table.contains(path))
        .filter_map(|path| local_name(path))
        .collect()
}
fn claimed<'a>(table: &ObjectTable, object: &'a Object) -> BTreeSet<&'a str> {
    let internal = object
        .dependencies
        .iter()
        .map(String::as_str)
        .filter(|name| table.contains(name));
    once(object.name.as_str()).chain(internal).collect()
}
fn clashing_member(
    project: &Project,
    hosts: &BTreeMap<String, String>,
) -> Option<String> {
    let table = &project.objects;
    let mut groups: BTreeMap<&str, Vec<&Object>> = BTreeMap::new();
    for name in hosts.keys() {
        let root = root_of(hosts, name)?;
        groups
            .entry(root)
            .or_insert_with(|| table.get(root).into_iter().collect())
            .extend(table.get(name));
    }
    for (root, group) in &groups {
        for first in group {
            let names = imported(table, first);
            for second in group.iter().filter(|other| other.name != first.name) {
                let taken = claimed(table, second);
                if names.iter().any(|name| taken.contains(name)) {
                    let victim = if second.name == *root { first } else { second };
                    return Some(victim.name.clone());
                }
            }
        }
    }
    None
}
fn merge_objects(table: &ObjectTable, hosts: &BTreeMap<String, String>) -> ObjectTable {
    let mut members: BTreeMap<&str, Vec<&Object>> = BTreeMap::new();
    for (name, root) in hosts {
        members.entry(root).or_default().extend(table.get(name));
    }
    let mut merged = ObjectTable::new();
    for object in table.iter().filter(|object| !hosts.contains_key(&object.name)) {
        let mut combined = object.clone();
        for member in members.get(object.name.as_str()).into_iter().flatten() {
            combined.body.push_str("\n\n");
            combined.body.push_str(&member.body);
            combined.dependencies.extend(member.dependencies.iter().cloned());
        }
        let own = combined.name.clone();
        combined.dependencies.retain(|name| *name != own && !hosts.contains_key(name));
        combined.dependencies.sort();
        combined.dependencies.dedup();
        merged.insert(combined);
    }
    merged
}
#[cfg(test)]
#[path = "test/fold.rs"]
mod tests;
