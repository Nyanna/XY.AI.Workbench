use std::collections::{BTreeMap, BTreeSet};
use syn::spanned::Spanned;
use syn::Item;
use crate::emit::edits::Source;
use crate::ir::{Object, ObjectKind, ObjectTable, Project};
use syn::parse_file;
struct Plan {
    dropped: BTreeSet<String>,
    absorbed: BTreeMap<String, String>,
    merged: BTreeMap<String, Object>,
}
pub fn assemble(project: &Project) -> (Project, BTreeMap<String, String>) {
    let plan = plan(project);
    let table = &project.objects;
    let mut objects = ObjectTable::new();
    for object in table.iter() {
        if plan.dropped.contains(&object.name)
            || plan.absorbed.contains_key(&object.name)
        {
            continue;
        }
        let mut object = plan
            .merged
            .get(&object.name)
            .cloned()
            .unwrap_or_else(|| object.clone());
        let inherited = project
            .members
            .get(&object.name)
            .filter(|owner| plan.dropped.contains(*owner))
            .and_then(|owner| table.get(owner));
        if let Some(owner) = inherited {
            object.dependencies.extend(owner.dependencies.iter().cloned());
        }
        let own = object.name.clone();
        let resolved: BTreeSet<String> = object
            .dependencies
            .iter()
            .map(|name| plan.absorbed.get(name).unwrap_or(name).clone())
            .filter(|name| *name != own && !plan.dropped.contains(name))
            .collect();
        object.dependencies = resolved.into_iter().collect();
        objects.insert(object);
    }
    let mut assembled = project.clone();
    assembled.objects = objects;
    carry_over(project, &plan, &mut assembled);
    (assembled, plan.absorbed)
}
fn plan(project: &Project) -> Plan {
    let table = &project.objects;
    let mut owned: BTreeMap<&str, Vec<&Object>> = BTreeMap::new();
    for (member, owner) in &project.members {
        if let Some(object) = table.get(member) {
            owned.entry(owner.as_str()).or_default().push(object);
        }
    }
    let mut plan = Plan {
        dropped: BTreeSet::new(),
        absorbed: BTreeMap::new(),
        merged: BTreeMap::new(),
    };
    for node in table.iter().filter(|object| object.kind == ObjectKind::Impl) {
        let members = owned.get(node.name.as_str()).map_or(&[][..], Vec::as_slice);
        match impl_head(&node.body) {
            Some((_, false)) => {
                plan.dropped.insert(node.name.clone());
            }
            Some((head, true)) => {
                if let Some(merged) = merge_trait_impl(node, &head, members) {
                    for member in members {
                        plan.absorbed.insert(member.name.clone(), node.name.clone());
                    }
                    plan.merged.insert(node.name.clone(), merged);
                }
            }
            None => {}
        }
    }
    plan
}
fn carry_over(project: &Project, plan: &Plan, assembled: &mut Project) {
    let removed = |name: &String| {
        plan.dropped.contains(name) || plan.absorbed.contains_key(name)
    };
    assembled.gates.retain(|name, _| !removed(name));
    assembled.members = project
        .members
        .iter()
        .filter(|(_, owner)| plan.dropped.contains(*owner))
        .map(|(member, owner)| (member.clone(), owner.clone()))
        .collect();
    let mut transfers: Vec<(&String, &String)> = plan
        .absorbed
        .iter()
        .map(|(member, node)| (node, member))
        .collect();
    transfers
        .extend(
            project.members.iter().filter(|(_, owner)| plan.dropped.contains(*owner)),
        );
    for (into, from) in transfers {
        if let Some(found) = project.aliases.get(from) {
            assembled.aliases.entry(into.clone()).or_default().extend(found.clone());
        }
        if let Some(found) = project.module_aliases.get(from) {
            assembled
                .module_aliases
                .entry(into.clone())
                .or_default()
                .extend(found.iter().cloned());
        }
    }
    assembled.aliases.retain(|name, _| !removed(name));
    assembled.module_aliases.retain(|name, _| !removed(name));
}
fn impl_head(body: &str) -> Option<(String, bool)> {
    let file = parse_file(body).ok()?;
    let [Item::Impl(block)] = file.items.as_slice() else {
        return None;
    };
    let source = Source::new(body);
    let end = source.start_of(block.brace_token.span.open());
    Some((body[..end].trim_end().to_string(), block.trait_.is_some()))
}
fn member_item(body: &str) -> Option<String> {
    let file = parse_file(body).ok()?;
    let [Item::Impl(block)] = file.items.as_slice() else {
        return None;
    };
    let source = Source::new(body);
    let first = block.items.first()?.span();
    let last = block.items.last()?.span();
    Some(body[source.start_of(first)..source.end_of(last)].to_string())
}
fn merge_trait_impl(node: &Object, head: &str, members: &[&Object]) -> Option<Object> {
    let mut items = Vec::new();
    for member in members {
        items.push(format!("    {}", member_item(& member.body) ?));
    }
    let body = if items.is_empty() {
        format!("{head} {{}}")
    } else {
        format!("{head} {{\n{}\n}}", items.join("\n\n"))
    };
    let own: BTreeSet<&str> = members
        .iter()
        .map(|member| member.name.as_str())
        .collect();
    let mut dependencies = node.dependencies.clone();
    for member in members {
        dependencies
            .extend(
                member
                    .dependencies
                    .iter()
                    .filter(|name| !own.contains(name.as_str()) && **name != node.name)
                    .cloned(),
            );
    }
    Some(Object {
        name: node.name.clone(),
        kind: ObjectKind::Impl,
        body,
        dependencies,
    })
}
#[cfg(test)]
#[path = "test/assemble.rs"]
mod tests;
