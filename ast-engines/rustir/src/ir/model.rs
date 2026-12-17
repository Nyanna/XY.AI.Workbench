use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use crate::ir::ObjectTable;
use self::ObjectKind::{
    Const, Enum, Function, Impl, Macro, Static, Struct, Trait, TypeAlias, Union,
};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    pub name: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectKind {
    Struct,
    Enum,
    Union,
    Trait,
    TypeAlias,
    Function,
    Const,
    Static,
    Macro,
    Impl,
}
impl ObjectKind {
    pub fn label(self) -> &'static str {
        match self {
            Struct => "struct",
            Enum => "enum",
            Union => "union",
            Trait => "trait",
            TypeAlias => "type",
            Function => "fn",
            Const => "const",
            Static => "static",
            Macro => "macro",
            Impl => "impl",
        }
    }
    pub fn lives_in_type_namespace(self) -> bool {
        matches!(
            self, Self::Struct | Self::Enum | Self::Union | Self::Trait | Self::TypeAlias
        )
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Object {
    pub name: String,
    pub kind: ObjectKind,
    pub body: String,
    pub dependencies: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalObject {
    pub path: String,
    pub is_type: bool,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Manifest {
    pub package: Option<String>,
    pub edition: Option<String>,
    pub lib_name: Option<String>,
    pub lib_path: Option<PathBuf>,
    pub dependencies: String,
    pub dependency_crates: BTreeSet<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RootExport {
    pub name: String,
    pub target: String,
    pub gate: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub root: PathBuf,
    pub modules: Vec<Module>,
    pub objects: ObjectTable,
    pub external_objects: BTreeMap<String, ExternalObject>,
    pub qualifiers: BTreeSet<String>,
    pub gates: BTreeMap<String, String>,
    pub aliases: BTreeMap<String, BTreeMap<String, String>>,
    pub module_aliases: BTreeMap<String, BTreeSet<String>>,
    pub members: BTreeMap<String, String>,
    pub manifest: Manifest,
    pub root_exports: Vec<RootExport>,
    pub binary_entry: Option<String>,
    /// Location of separate Cargo binaries, which are not part of the object graph.
    pub cargo_bin_dir: Option<PathBuf>,
}
impl Project {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            modules: Vec::new(),
            objects: ObjectTable::new(),
            external_objects: BTreeMap::new(),
            qualifiers: BTreeSet::new(),
            gates: BTreeMap::new(),
            aliases: BTreeMap::new(),
            module_aliases: BTreeMap::new(),
            members: BTreeMap::new(),
            manifest: Manifest::default(),
            root_exports: Vec::new(),
            binary_entry: None,
            cargo_bin_dir: None,
        }
    }
    pub fn is_exported(&self, name: &str) -> bool {
        self.root_exports.iter().any(|export| export.target == name)
    }
}
#[cfg(test)]
#[path = "test/model.rs"]
mod tests;
