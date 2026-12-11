use std::error::Error;
use std::path::{Path, PathBuf};
use tree_sitter::Node;
use crate::config::Config;
use crate::diagnostic::Diagnostic;
use crate::config::LayerLayout;
pub(crate) trait Rule {
    fn validate(&self, _config: &Config) -> Result<(), Box<dyn Error>> {
        Ok(())
    }
    fn check_source_root(&self, _root: &SourceRoot<'_>, _report: &mut Vec<Diagnostic>) {}
    fn check_file(&self, _file: &SourceFile<'_>, _report: &mut Vec<Diagnostic>) {}
    fn check_invalid_file(&self, _file: &SourceFile<'_>, _report: &mut Vec<Diagnostic>) {}
}
pub(crate) struct SourceRoot<'a> {
    pub layers: Option<&'a LayerLayout<'a>>,
    pub path: &'a Path,
    pub files: &'a [PathBuf],
}
pub(crate) struct SourceFile<'a> {
    pub config: &'a Config,
    pub layers: Option<&'a LayerLayout<'a>>,
    pub path: &'a Path,
    pub relative: &'a Path,
    pub project_relative: &'a Path,
    pub root: Node<'a>,
    pub source: &'a str,
}
