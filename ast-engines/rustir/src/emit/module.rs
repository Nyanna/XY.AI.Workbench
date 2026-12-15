use std::collections::{BTreeMap, BTreeSet};
use crate::emit::edits::{apply_edits, Source};
use crate::emit::imports::{gate_attribute, use_block};
use crate::emit::layout::Layout;
use crate::emit::paths::path_edits;
use crate::emit::visibility::{visibility_edits, Exposure};
use crate::ir::{Object, Project};
use crate::emit::visibility::Exposure::{Crate, Private, Public};
use syn::parse_file;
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
        Public
    } else if incoming.contains_key(&object.name) {
        Crate
    } else {
        Private
    }
}
fn rewrite(
    project: &Project,
    layout: &Layout,
    object: &Object,
    exposure: Exposure,
    external_bindings: &BTreeSet<&str>,
) -> Option<Rewritten> {
    let file = parse_file(&object.body).ok()?;
    let source = Source::new(&object.body);
    let mut edits = visibility_edits(&file, &source, exposure, &project.root_exports);
    let no_aliases = BTreeSet::new();
    let module_aliases = project.module_aliases.get(&object.name).unwrap_or(&no_aliases);
    edits
        .extend(
            path_edits(
                &file,
                &source,
                layout,
                &project.qualifiers,
                module_aliases,
                external_bindings,
            ),
        );
    Some(Rewritten {
        text: apply_edits(&object.body, edits),
        public: exposure == Public,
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
    let (header, external_bindings) = use_block(project, layout, object);
    let exposure = exposure_of(
        incoming,
        object,
        entry || project.is_exported(&object.name),
    );
    let (body, public) = match rewrite(
        project,
        layout,
        object,
        exposure,
        &external_bindings,
    ) {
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
pub fn test_declarations(
    project: &Project,
    layout: &Layout,
    module: &str,
) -> Option<String> {
    let names = layout.tests_in(module);
    if names.is_empty() {
        return None;
    }
    let host = leaf_name(module);
    let mut text = String::new();
    for name in names {
        let leaf = leaf_name(layout.module(name)?);
        let gate = project
            .gates
            .get(name)
            .map(String::as_str)
            .filter(|gate| *gate != "test");
        text.push_str(&gate_attribute(gate));
        text.push_str(
            &format!("#[path = \"{host}/{leaf}.rs\"]\npub(crate) mod {leaf};\n"),
        );
    }
    Some(text)
}
#[cfg(test)]
#[path = "test/module.rs"]
mod tests;
