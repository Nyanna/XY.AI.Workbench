use crate::a::resident_error::ResidentError;
use crate::a::tree_filter::TreeFilter;
use crate::b::visit_source_paths::a::tree_walker::TreeWalker;
use crate::a::resident_error::ResidentError::Io;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::fs::ReadDir;
use std::fs::canonicalize;
use std::fs::metadata as fs_metadata;
use std::fs::read_dir;
use std::iter::Iterator;
use std::ops::FnMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::path::Path;
use std::path::PathBuf;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl<F: FnMut(PathBuf, &Path) -> Result<(), ResidentError>> TreeWalker<'_, F> {
    pub(crate) fn directory(
        &mut self,
        entries: ReadDir,
        rel: &Path,
        root: Option<&Path>,
    ) -> Result<(), ResidentError> {
        let mut children = Vec::new();
        for entry in entries {
            match entry {
                Ok(entry) => children.push(entry),
                Err(source) => {
                    match root {
                        Some(path) => {
                            return Err(Io {
                                path: path.to_path_buf(),
                                source,
                            });
                        }
                        None => self.skipped += 1,
                    }
                }
            }
        }
        children.sort_unstable_by_key(|entry| entry.file_name());
        for entry in children {
            let name = entry.file_name();
            let abs = entry.path();
            let rel = rel.join(&name);
            let Ok(kind) = entry.file_type() else {
                self.skipped += 1;
                continue;
            };
            let (is_dir, is_file) = if kind.is_symlink() {
                if !self.filter.follow_symlinks {
                    continue;
                }
                let Ok(meta) = fs_metadata(&abs) else {
                    self.skipped += 1;
                    continue;
                };
                (meta.is_dir(), meta.is_file())
            } else {
                (kind.is_dir(), kind.is_file())
            };
            if is_dir {
                if name.as_encoded_bytes().starts_with(b".")
                    || self.filter.skip_dirs.iter().any(|skip| name == skip.as_str())
                {
                    continue;
                }
                if self.filter.follow_symlinks {
                    match canonicalize(&abs) {
                        Ok(canonical) if !self.visited.insert(canonical.clone()) => {
                            continue;
                        }
                        Ok(_) => {}
                        Err(_) => {
                            self.skipped += 1;
                            continue;
                        }
                    }
                }
                match read_dir(&abs) {
                    Ok(entries) => self.directory(entries, &rel, None)?,
                    Err(_) => self.skipped += 1,
                }
            } else if is_file {
                if self.filter.extensions.is_empty()
                    || rel
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .is_some_and(|ext| {
                            self.filter
                                .extensions
                                .iter()
                                .any(|allowed| ext.eq_ignore_ascii_case(allowed))
                        })
                {
                    (self.visit)(abs, &rel)?;
                } else {
                    self.skipped += 1;
                }
            } else {
                self.skipped += 1;
            }
        }
        Ok(())
    }
}
