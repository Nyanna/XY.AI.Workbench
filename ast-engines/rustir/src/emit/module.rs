use std::collections::{BTreeMap, BTreeSet};
use crate::emit::edits::{apply_edits, Source};
use crate::emit::imports::{gate_attribute, local_name, use_block, use_lines};
use crate::emit::layout::Layout;
use crate::emit::paths::path_edits;
use crate::emit::visibility::{is_public, visibility_edits, Exposure};
use crate::ir::{Object, Project};
pub struct ModuleSource {
    pub text: String,
    pub public: bool,
}
struct Rewritten {
    text: String,
    public: bool,
}
fn exposure_of(
    incoming: &BTreeMap<String, BTreeSet<String>>,
    object: &Object,
    entry: bool,
) -> Exposure {
    if entry {
        Exposure::Public
    } else if incoming.contains_key(&object.name) {
        Exposure::Crate
    } else {
        Exposure::Keep
    }
}
fn rewrite(
    project: &Project,
    layout: &Layout,
    object: &Object,
    exposure: Exposure,
) -> Option<Rewritten> {
    let file = syn::parse_file(&object.body).ok()?;
    let source = Source::new(&object.body);
    let mut edits = visibility_edits(&file, &source, exposure);
    let no_aliases = BTreeSet::new();
    let module_aliases = project.module_aliases.get(&object.name).unwrap_or(&no_aliases);
    edits
        .extend(path_edits(&file, &source, layout, &project.qualifiers, module_aliases));
    Some(Rewritten {
        text: apply_edits(&object.body, edits),
        public: is_public(&file) || exposure == Exposure::Public,
    })
}
fn leaf_name(module: &str) -> &str {
    module.rsplit("::").next().unwrap_or(module)
}
fn test_block(module: &str) -> String {
    format!("\n#[cfg(test)]\n#[path = \"test/{}.rs\"]\nmod tests;\n", leaf_name(module))
}
pub fn module_source(
    project: &Project,
    layout: &Layout,
    incoming: &BTreeMap<String, BTreeSet<String>>,
    object: &Object,
    entry: bool,
) -> ModuleSource {
    let header = use_block(project, layout, object);
    let exposure = exposure_of(incoming, object, entry);
    let (body, public) = match rewrite(project, layout, object, exposure) {
        Some(rewritten) => (rewritten.text, rewritten.public),
        None => (object.body.clone(), false),
    };
    let mut text = format!("{header}{body}\n");
    if let Some(module) = layout.module(&object.name) {
        if !layout.tests_in(module).is_empty() {
            text.push_str(&test_block(module));
        }
    }
    ModuleSource { text, public }
}
pub fn test_source(
    project: &Project,
    layout: &Layout,
    incoming: &BTreeMap<String, BTreeSet<String>>,
    module: &str,
) -> Option<String> {
    let objects: Vec<&Object> = layout
        .tests_in(module)
        .iter()
        .filter_map(|name| project.objects.get(name))
        .collect();
    if objects.is_empty() {
        return None;
    }
    let (shared, local) = split_imports(project, layout, &objects);
    let mut text = String::from("use super::*;\n");
    for line in &shared {
        text.push_str(line);
        text.push('\n');
    }
    for (object, extra) in objects.into_iter().zip(local) {
        let exposure = exposure_of(incoming, object, false);
        let body = rewrite(project, layout, object, exposure)
            .map_or_else(|| object.body.clone(), |rewritten| rewritten.text);
        let body = inject_imports(&body, &extra);
        let gate = project
            .gates
            .get(&object.name)
            .map(String::as_str)
            .filter(|g| *g != "test");
        text.push('\n');
        text.push_str(&gate_attribute(gate));
        text.push_str(&body);
        text.push('\n');
    }
    Some(text)
}
fn bound_name(line: &str) -> Option<&str> {
    let statement = line.lines().last()?.strip_prefix("use ")?;
    local_name(statement.trim_end_matches(';'))
}
fn split_imports(
    project: &Project,
    layout: &Layout,
    objects: &[&Object],
) -> (BTreeSet<String>, Vec<Vec<String>>) {
    let mut shared = BTreeSet::new();
    let mut bound: BTreeMap<String, String> = BTreeMap::new();
    let mut local = vec![Vec::new(); objects.len()];
    let lines: Vec<Vec<String>> = objects
        .iter()
        .map(|object| use_lines(project, layout, object))
        .collect();
    let is_internal = |line: &str| {
        line.lines().last().is_some_and(|l| l.starts_with("use crate::"))
    };
    for internal in [true, false] {
        for (position, group) in lines.iter().enumerate() {
            for line in group.iter().filter(|line| is_internal(line) == internal) {
                let Some(name) = bound_name(line).map(String::from) else {
                    shared.insert(line.clone());
                    continue;
                };
                if name == "test" || layout.is_hosted(&name) {
                    continue;
                }
                match bound.get(&name) {
                    None => {
                        bound.insert(name, line.clone());
                        shared.insert(line.clone());
                    }
                    Some(existing) if existing == line => {}
                    Some(_) => local[position].push(line.clone()),
                }
            }
        }
    }
    (shared, local)
}
fn inject_imports(body: &str, lines: &[String]) -> String {
    if lines.is_empty() {
        return body.to_string();
    }
    let Ok(file) = syn::parse_file(body) else {
        return body.to_string();
    };
    let Some(syn::Item::Fn(function)) = file.items.first() else {
        return body.to_string();
    };
    let source = Source::new(body);
    let at = source.end_of(function.block.brace_token.span.open());
    let tail = if body[at..].starts_with('\n') { "" } else { "\n" };
    let insert = format!("\n    {}{tail}", lines.join("\n    "));
    format!("{}{insert}{}", & body[..at], & body[at..])
}
#[cfg(test)]
#[path = "test/module.rs"]
mod tests;
