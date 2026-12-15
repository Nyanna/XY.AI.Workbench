use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use crate::error::NameConflict;
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Conflicts {
    origins: BTreeMap<String, Vec<PathBuf>>,
    external: BTreeMap<String, String>,
}
impl Conflicts {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn record(&mut self, name: &str, file: &Path) {
        self.origins.entry(name.to_string()).or_default().push(file.to_path_buf());
    }
    pub fn record_external(&mut self, name: &str, path: &str) {
        self.external.entry(name.into()).or_insert_with(|| path.into());
    }
    pub fn duplicates(&self) -> Vec<NameConflict> {
        self.origins
            .iter()
            .filter_map(|(name, files)| {
                let external = self.external.get(name);
                (files.len() > 1 || external.is_some())
                    .then(|| NameConflict {
                        name: name.clone(),
                        files: files.clone(),
                        external_paths: external.into_iter().cloned().collect(),
                    })
            })
            .collect()
    }
}
#[cfg(test)]
#[path = "test/conflicts.rs"]
mod tests;
