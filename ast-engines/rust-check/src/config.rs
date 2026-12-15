use std::collections::BTreeSet;
use std::fs::read_to_string;
use std::io::ErrorKind::NotFound;
use std::path::{Component, Path, PathBuf};
use regex::Regex;
use std::ffi::OsStr;
use serde::de::Error;
use serde::{Deserialize, Deserializer};
use toml::from_str;
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Config {
    pub source_roots: Vec<PathBuf>,
    pub excluded_paths: Vec<PathBuf>,
    pub test_directories: Vec<String>,
    pub cfg_test_directory: String,
    pub disabled_rules: Vec<String>,
    pub forbidden_file_stems: Vec<String>,
    pub no_alias_chains: bool,
    #[serde(deserialize_with = "optional_regex")]
    pub forbidden_import_root: Option<Regex>,
    #[serde(deserialize_with = "optional_regex")]
    pub forbidden_import_segment: Option<Regex>,
    pub forbidden_public_types: Vec<String>,
    pub forbid_public_raw_pointers: bool,
    pub public_api_exceptions: Vec<PathBuf>,
    pub layers: Option<Layers>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            source_roots: vec![PathBuf::from("src")],
            excluded_paths: Vec::new(),
            test_directories: vec!["test".into(), "tests".into()],
            cfg_test_directory: "test".into(),
            disabled_rules: Vec::new(),
            forbidden_file_stems: vec!["mod".into(), "helpers".into()],
            no_alias_chains: true,
            forbidden_import_root: None,
            forbidden_import_segment: None,
            forbidden_public_types: Vec::new(),
            forbid_public_raw_pointers: true,
            public_api_exceptions: Vec::new(),
            layers: None,
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Layers {
    pub ordered: Option<Vec<String>>,
    pub entry_file: Option<PathBuf>,
}
pub(crate) struct LayerLayout<'a> {
    pub ordered: Vec<&'a str>,
    pub present: Vec<&'a str>,
    pub entry_file: &'a Path,
}
fn optional_regex<'de, D>(deserializer: D) -> Result<Option<Regex>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer)?
        .map(|pattern| Regex::new(&pattern).map_err(D::Error::custom))
        .transpose()
}
impl Config {
    pub fn load(project: &Path) -> Result<Self, String> {
        let path = project.join("rust-check.toml");
        match read_to_string(&path) {
            Ok(text) => Self::parse(&path, &text),
            Err(error) if error.kind() == NotFound => Ok(Self::default()),
            Err(error) => Err(format!("{}: {error}", path.display())),
        }
    }
    pub(crate) fn parse(path: &Path, source: &str) -> Result<Self, String> {
        from_str(source).map_err(|error| format!("{}: {error}", path.display()))
    }
    pub(crate) fn validate(&self) -> Result<(), String> {
        for path in &self.excluded_paths {
            if path.as_os_str().is_empty()
                || !path.components().all(|part| matches!(part, Component::Normal(_)))
            {
                return Err(
                    "excluded_paths must contain project-relative paths".to_owned(),
                );
            }
        }
        let directory = &self.cfg_test_directory;
        let mut components = Path::new(directory).components();
        if !matches!(
            components.next(), Some(Component::Normal(name)) if name == directory
            .as_str()
        ) || components.next().is_some()
        {
            return Err("cfg_test_directory must be a single directory name".to_owned());
        }
        if let Some(ordered) = self
            .layers
            .as_ref()
            .and_then(|layers| layers.ordered.as_ref())
        {
            if ordered.is_empty()
                || ordered.iter().collect::<BTreeSet<_>>().len() != ordered.len()
            {
                return Err(
                    "layers.ordered must contain distinct layer names".to_owned(),
                );
            }
        }
        Ok(())
    }
    pub fn is_test_path(&self, path: &Path) -> bool {
        path.parent()
            .is_some_and(|parent| parent.iter().any(|name| self.is_test_directory(name)))
    }
    pub fn is_test_directory(&self, name: &OsStr) -> bool {
        name == self.cfg_test_directory.as_str()
            || self.test_directories.iter().any(|directory| name == directory.as_str())
    }
    pub(crate) fn layer_layout(
        &self,
        root: &Path,
        candidate: Option<&Path>,
    ) -> Option<LayerLayout<'_>> {
        let configured = self.layers.as_ref().and_then(|layers| layers.ordered.as_ref());
        let ordered: Vec<_> = match configured {
            Some(names) => names.iter().map(String::as_str).collect(),
            None => {
                "a b c d e f g h i j k l m n o p q r s t u v w x y z"
                    .split_ascii_whitespace()
                    .collect()
            }
        };
        let present: Vec<_> = ordered
            .iter()
            .copied()
            .filter(|name| root.join(name).is_dir())
            .collect();
        if configured.is_none() && present.is_empty() {
            return None;
        }
        let entry_file = self
            .layers
            .as_ref()
            .and_then(|layers| layers.entry_file.as_deref())
            .unwrap_or_else(|| {
                let is_file = |name| {
                    let path = root.join(name);
                    candidate == Some(path.as_path()) || path.is_file()
                };
                if !is_file("lib.rs") && is_file("main.rs") {
                    Path::new("main.rs")
                } else {
                    Path::new("lib.rs")
                }
            });
        Some(LayerLayout {
            ordered,
            present,
            entry_file,
        })
    }
}
pub(crate) fn below_directory(path: &Path, name: &str) -> bool {
    path.parent().is_some_and(|parent| parent.iter().any(|part| part == name))
}
