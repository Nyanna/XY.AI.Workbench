use std::path::Path;
use crate::error::RustirResult;
use crate::ir::Manifest;
use std::fs::read_to_string;
pub fn read_manifest(root: &Path) -> RustirResult<Manifest> {
    let file = root.join("Cargo.toml");
    if !file.is_file() {
        return Ok(Manifest::default());
    }
    Ok(scan_manifest(&read_to_string(file)?))
}
pub fn scan_manifest(text: &str) -> Manifest {
    let mut manifest = Manifest::default();
    let mut section = String::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(header) = trimmed.strip_prefix('[') {
            let name = header.trim_start_matches('[').split(']').next();
            section = name.unwrap_or_default().trim().to_string();
        }
        manifest.dependency_crates.extend(dependency_key(&section, trimmed));
        if section == "dependencies" || section.starts_with("dependencies.") {
            manifest.dependencies.push_str(line);
            manifest.dependencies.push('\n');
        } else if section == "lib" {
            if let Some(name) = quoted_value(trimmed, "name") {
                manifest.lib_name = Some(name);
            }
            if let Some(path) = quoted_value(trimmed, "path") {
                manifest.lib_path = Some(path.into());
            }
        } else if section == "package" {
            if let Some(name) = quoted_value(trimmed, "name") {
                manifest.package = Some(name);
            }
            if let Some(edition) = quoted_value(trimmed, "edition") {
                manifest.edition = Some(edition);
            }
        }
    }
    manifest
}
fn dependency_key(section: &str, line: &str) -> Option<String> {
    let suffix = ["dependencies", "dev-dependencies", "build-dependencies"]
        .into_iter()
        .find_map(|table| {
            let suffix = if section.starts_with("target.") {
                let marker = format!(".{table}");
                section.rsplit_once(marker.as_str())?.1
            } else {
                section.strip_prefix(table)?
            };
            (suffix.is_empty() || suffix.starts_with('.')).then_some(suffix)
        })?;
    let key = if suffix.is_empty() {
        line.split_once('=')?.0
    } else {
        suffix.strip_prefix('.')?
    };
    let key = key.trim().trim_matches(['\'', '"']);
    (!key.is_empty()
        && key.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-')))
        .then(|| key.replace('-', "_"))
}
fn quoted_value(line: &str, key: &str) -> Option<String> {
    let rest = line.strip_prefix(key)?.trim_start().strip_prefix('=')?.trim();
    let rest = rest.strip_prefix('"')?;
    rest.split('"').next().map(str::to_string)
}
#[cfg(test)]
#[path = "test/manifest.rs"]
mod tests;
