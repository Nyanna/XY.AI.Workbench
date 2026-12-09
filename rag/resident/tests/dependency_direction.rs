//! Layer architecture of the resident crate.
//!
//! Layers are the single-letter directories directly below `src`; `a` is the lowest layer.
//! A module may only depend on its own layer or on lower layers: `b` only on `a`, `c` only on `a` and `b`, and so on.
//! Test files and `#[cfg(test)]` items are not part of the check.
use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
struct SourceFile {
    rel: String,
    module: Vec<String>,
    text: String,
}
fn src_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}
fn layer_rank(segment: &str) -> Option<u32> {
    let mut chars = segment.chars();
    match (chars.next(), chars.next()) {
        (Some(c @ 'a'..='z'), None) => Some(c as u32 - 'a' as u32),
        _ => None,
    }
}
fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}
fn is_test_file(rel: &Path) -> bool {
    rel.components()
        .any(|c| {
            let name = c.as_os_str().to_string_lossy();
            name == "test" || name == "tests" || name == "tests.rs"
        })
}
fn module_of(rel: &Path) -> Vec<String> {
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let mut module = Vec::new();
    for (index, part) in parts.iter().enumerate() {
        if index + 1 == parts.len() {
            let stem = part.strip_suffix(".rs").unwrap_or(part);
            if stem != "mod" {
                module.push(stem.to_string());
            }
        } else {
            module.push(part.clone());
        }
    }
    module
}
fn layer_dirs() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(src_root())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .filter(|n| layer_rank(n).is_some())
        .collect();
    names.sort();
    names
}
fn load_sources() -> Vec<SourceFile> {
    let root = src_root();
    let mut paths = Vec::new();
    collect(&root, &mut paths);
    let mut files = Vec::new();
    for path in paths {
        let rel = path.strip_prefix(&root).unwrap().to_path_buf();
        if rel.components().count() < 2 || is_test_file(&rel) {
            continue;
        }
        files
            .push(SourceFile {
                rel: rel.to_string_lossy().replace('\\', "/"),
                module: module_of(&rel),
                text: fs::read_to_string(&path).unwrap(),
            });
    }
    files
}
fn blank(out: &mut String, c: char) {
    if c == '\n' {
        out.push('\n');
    } else {
        for _ in 0..c.len_utf8() {
            out.push(' ');
        }
    }
}
fn raw_string_end(chars: &[char], start: usize) -> Option<usize> {
    let mut j = start + 1;
    let mut hashes = 0;
    while chars.get(j) == Some(&'#') {
        hashes += 1;
        j += 1;
    }
    if chars.get(j) != Some(&'"') {
        return None;
    }
    j += 1;
    while j < chars.len() {
        if chars[j] == '"' && (0..hashes).all(|k| chars.get(j + 1 + k) == Some(&'#')) {
            return Some(j + 1 + hashes);
        }
        j += 1;
    }
    Some(chars.len())
}
fn strip_comments_and_literals(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        let prev_is_word = i > 0
            && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_');
        if c == '/' && next == Some('/') {
            while i < chars.len() && chars[i] != '\n' {
                blank(&mut out, chars[i]);
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            let mut depth = 0usize;
            while i < chars.len() {
                if chars[i] == '/' && chars.get(i + 1) == Some(&'*') {
                    depth += 1;
                    blank(&mut out, '/');
                    blank(&mut out, '*');
                    i += 2;
                } else if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    blank(&mut out, '*');
                    blank(&mut out, '/');
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    blank(&mut out, chars[i]);
                    i += 1;
                }
            }
        } else if c == 'r' && !prev_is_word && raw_string_end(&chars, i).is_some() {
            let end = raw_string_end(&chars, i).unwrap();
            while i < end {
                blank(&mut out, chars[i]);
                i += 1;
            }
        } else if c == '"' {
            blank(&mut out, c);
            i += 1;
            while i < chars.len() {
                let d = chars[i];
                blank(&mut out, d);
                i += 1;
                if d == '\\' && i < chars.len() {
                    blank(&mut out, chars[i]);
                    i += 1;
                } else if d == '"' {
                    break;
                }
            }
        } else if c == '\'' {
            let end = if next == Some('\\') {
                (i + 3..chars.len()).find(|&j| chars[j] == '\'').map(|j| j + 1)
            } else if chars.get(i + 2) == Some(&'\'') {
                Some(i + 3)
            } else {
                None
            };
            match end {
                Some(end) => {
                    while i < end {
                        blank(&mut out, chars[i]);
                        i += 1;
                    }
                }
                None => {
                    out.push(c);
                    i += 1;
                }
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}
fn matching(b: &[u8], start: usize, open: u8, close: u8) -> usize {
    let mut depth = 0i32;
    let mut i = start;
    while i < b.len() {
        if b[i] == open {
            depth += 1;
        } else if b[i] == close {
            depth -= 1;
            if depth == 0 {
                return i + 1;
            }
        }
        i += 1;
    }
    b.len()
}
fn item_end(text: &str, start: usize) -> usize {
    static USE_ITEM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(pub(\s*\([^)]*\))?\s+)?use\b").unwrap());
    let b = text.as_bytes();
    let mut i = start;
    loop {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if b[i..].starts_with(b"#[") {
            i = matching(b, i + 1, b'[', b']');
        } else {
            break;
        }
    }
    let is_use = USE_ITEM.is_match(&text[i..]);
    let mut depth = 0i32;
    while i < b.len() {
        match b[i] {
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth -= 1,
            b';' if depth <= 0 => return i + 1,
            b'{' if depth <= 0 && !is_use => return matching(b, i, b'{', b'}'),
            _ => {}
        }
        i += 1;
    }
    b.len()
}
fn blank_range(bytes: &mut [u8], range: std::ops::Range<usize>) {
    for byte in &mut bytes[range] {
        if *byte != b'\n' {
            *byte = b' ';
        }
    }
}
fn drop_cfg_test_items(text: &str) -> String {
    static TEST_ATTRIBUTE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"#\s*\[\s*cfg\s*\(\s*test\s*\)\s*\]").unwrap());
    let mut bytes = text.as_bytes().to_vec();
    let mut from = 0;
    while let Some(found) = TEST_ATTRIBUTE.find_at(text, from) {
        let end = item_end(text, found.end());
        blank_range(&mut bytes, found.start()..end);
        from = end.max(found.end());
    }
    String::from_utf8(bytes).unwrap()
}
fn split_uses(text: &str) -> (Vec<(usize, String)>, String) {
    static USE_KEYWORD: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\buse\b").unwrap());
    let mut rest = text.as_bytes().to_vec();
    let mut uses = Vec::new();
    let mut from = 0;
    while let Some(found) = USE_KEYWORD.find_at(text, from) {
        let Some(len) = text[found.end()..].find(';') else {
            break;
        };
        let end = found.end() + len;
        uses.push((found.start(), text[found.end()..end].to_string()));
        blank_range(&mut rest, found.start()..end + 1);
        from = end + 1;
    }
    (uses, String::from_utf8(rest).unwrap())
}
fn tokenize(body: &str) -> Vec<String> {
    let chars: Vec<char> = body.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_alphanumeric() || c == '_' {
            let begin = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            tokens.push(chars[begin..i].iter().collect());
            continue;
        }
        if c == ':' && chars.get(i + 1) == Some(&':') {
            tokens.push("::".to_string());
            i += 2;
            continue;
        }
        if matches!(c, '{' | '}' | ',' | '*') {
            tokens.push(c.to_string());
        }
        i += 1;
    }
    tokens
}
fn expand(
    tokens: &[String],
    pos: &mut usize,
    prefix: &[String],
    out: &mut Vec<Vec<String>>,
) {
    let mut path = prefix.to_vec();
    loop {
        match tokens.get(*pos).map(String::as_str) {
            Some("::") => *pos += 1,
            Some("as") => *pos += 2,
            Some("*") => {
                *pos += 1;
                break;
            }
            Some("{") => {
                *pos += 1;
                loop {
                    expand(tokens, pos, &path, out);
                    match tokens.get(*pos).map(String::as_str) {
                        Some(",") => *pos += 1,
                        Some("}") => {
                            *pos += 1;
                            break;
                        }
                        _ => break,
                    }
                }
                return;
            }
            Some(",") | Some("}") | None => break,
            Some(ident) => {
                path.push(ident.to_string());
                *pos += 1;
            }
        }
    }
    if path.len() > prefix.len() {
        if path.len() > 1 && path.last().map(String::as_str) == Some("self") {
            path.pop();
        }
        out.push(path);
    }
}
fn expand_use(body: &str) -> Vec<Vec<String>> {
    let tokens = tokenize(body);
    let mut out = Vec::new();
    let mut pos = 0;
    expand(&tokens, &mut pos, &[], &mut out);
    out
}
fn resolve(path: &[String], source: &[String]) -> Option<Vec<String>> {
    let (head, tail) = path.split_first()?;
    let (mut base, mut tail): (Vec<String>, &[String]) = match head.as_str() {
        "crate" => (Vec::new(), tail),
        "self" => (source.to_vec(), tail),
        "super" => {
            let mut base = source.to_vec();
            base.pop()?;
            (base, tail)
        }
        _ => return None,
    };
    while tail.first().map(String::as_str) == Some("super") {
        base.pop()?;
        tail = &tail[1..];
    }
    base.extend(tail.iter().cloned());
    Some(base)
}
fn line_at(text: &str, offset: usize) -> usize {
    text.as_bytes()[..offset].iter().filter(|b| **b == b'\n').count() + 1
}
fn analyze(text: &str, source: &[String]) -> Vec<(usize, Vec<String>)> {
    let Some(own) = source.first().and_then(|s| layer_rank(s)) else {
        return Vec::new();
    };
    let cleaned = drop_cfg_test_items(&strip_comments_and_literals(text));
    let (uses, rest) = split_uses(&cleaned);
    let mut paths: Vec<(usize, Vec<String>)> = Vec::new();
    for (offset, body) in uses {
        let line = line_at(&cleaned, offset);
        for path in expand_use(&body) {
            paths.push((line, path));
        }
    }
    static INLINE_PATH: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(?:crate|super|self)(?:\s*::\s*[A-Za-z_][A-Za-z0-9_]*)+").unwrap());
    for found in INLINE_PATH.find_iter(&rest) {
        let path = found.as_str().split("::").map(|s| s.trim().to_string()).collect();
        paths.push((line_at(&rest, found.start()), path));
    }
    let mut violations = Vec::new();
    for (line, path) in paths {
        let Some(full) = resolve(&path, source) else {
            continue;
        };
        let target = full.first().and_then(|s| layer_rank(s));
        if target.is_some_and(|rank| rank > own) {
            violations.push((line, full));
        }
    }
    violations
}
#[test]
fn higher_layers_import_only_from_lower_layers() {
    let files = load_sources();
    assert!(! files.is_empty());
    let mut violations = Vec::new();
    for file in &files {
        for (line, target) in analyze(&file.text, &file.module) {
            violations
                .push(
                    format!(
                        "{}:{line}: layer `{}` depends on higher layer via {}", file.rel,
                        file.module[0], target.join("::")
                    ),
                );
        }
    }
    violations.sort();
    violations.dedup();
    assert!(
        violations.is_empty(), "{} upward dependencies:\n{}", violations.len(),
        violations.join("\n")
    );
}
#[test]
fn layers_form_a_contiguous_sequence_starting_at_a() {
    let names = layer_dirs();
    assert!(! names.is_empty());
    let expected: Vec<String> = ('a'..)
        .take(names.len())
        .map(|c| c.to_string())
        .collect();
    assert_eq!(names, expected);
}
#[test]
fn every_layer_directory_is_declared_in_lib() {
    let lib = fs::read_to_string(src_root().join("lib.rs")).unwrap();
    let declared = strip_comments_and_literals(&lib);
    for name in layer_dirs() {
        let declaration = Regex::new(&format!(r"\bmod\s+{name}\s*;")).unwrap();
        assert!(
            declaration.is_match(& declared), "layer `{name}` is not declared in lib.rs"
        );
    }
}
fn path_of(text: &str) -> Vec<String> {
    text.split("::").map(str::to_string).collect()
}
fn targets(source: &str, text: &str) -> Vec<String> {
    analyze(text, &path_of(source))
        .into_iter()
        .map(|(_, target)| target.join("::"))
        .collect()
}
#[test]
fn layer_ranks_follow_the_alphabet() {
    assert_eq!(layer_rank("a"), Some(0));
    assert_eq!(layer_rank("b"), Some(1));
    assert_eq!(layer_rank("s"), Some(18));
    assert_eq!(layer_rank("ab"), None);
    assert_eq!(layer_rank("A"), None);
    assert_eq!(layer_rank(""), None);
    assert_eq!(layer_rank("std"), None);
}
#[test]
fn use_trees_are_expanded() {
    let paths = expand_use(" crate::a::{b, c::{d, self}, e as f, g::*,} ");
    let flat: Vec<String> = paths.iter().map(|p| p.join("::")).collect();
    assert_eq!(
        flat, vec!["crate::a::b", "crate::a::c::d", "crate::a::c", "crate::a::e",
        "crate::a::g"]
    );
}
#[test]
fn detector_accepts_own_and_lower_layers() {
    let text = "use crate::a::x::X;\nuse crate::b::y::Y;\nuse crate::c::z::Z;\n";
    assert!(targets("c::foo", text).is_empty());
    assert!(targets("c::foo::a::bar", text).is_empty());
    assert!(targets("a::foo", "use crate::a::bar::Bar;").is_empty());
}
#[test]
fn detector_flags_every_higher_layer() {
    assert_eq!(targets("a::foo", "use crate::b::x::X;"), vec!["b::x::X"]);
    assert_eq!(targets("b::foo", "use crate::r::x::X;"), vec!["r::x::X"]);
    assert_eq!(targets("r::foo", "use crate::s::x::X;"), vec!["s::x::X"]);
    assert!(targets("r::foo", "use crate::q::x::X;").is_empty());
}
#[test]
fn detector_flags_only_the_higher_branches_of_use_trees() {
    let text = "use crate::{a::X, e::Y, f::{g, h}};";
    assert_eq!(targets("c::foo", text), vec!["e::Y", "f::g", "f::h"]);
}
#[test]
fn detector_flags_reexports_and_inline_paths() {
    assert_eq!(targets("b::foo", "pub(crate) use crate::c::X;"), vec!["c::X"]);
    assert_eq!(targets("b::foo", "fn f() { crate::d::run(); }"), vec!["d::run"]);
    assert!(targets("b::foo", "fn f() { crate::a::run(); }").is_empty());
}
#[test]
fn detector_resolves_relative_paths() {
    assert!(targets("c::foo", "use super::d::X;").is_empty());
    assert!(targets("c::foo", "use self::d::X;").is_empty());
    assert_eq!(targets("c", "use super::d::X;"), vec!["d::X"]);
    assert_eq!(targets("c::foo", "use super::super::d::X;"), vec!["d::X"]);
    assert!(targets("c::foo", "use super::super::a::X;").is_empty());
}
#[test]
fn detector_ignores_foreign_paths_and_files_outside_layers() {
    assert!(
        targets("c::foo", "use std::collections::BTreeMap;\nuse tokio::sync::Mutex;")
        .is_empty()
    );
    assert!(targets("c::foo", "use d::X;").is_empty());
    assert!(targets("lib", "use crate::s::X;").is_empty());
}
#[test]
fn detector_ignores_comments_literals_and_test_items() {
    let text = concat!(
        "// use crate::d::X;\n", "/* use crate::d::X; */\n",
        "const S: &str = \"crate::d::X\";\n",
        "const R: &str = r#\"use crate::d::X;\"#;\n", "#[cfg(test)]\n",
        "use crate::d::X;\n", "#[cfg(test)]\n", "mod tests {\n    use crate::d::X;\n}\n",
    );
    assert!(targets("c::foo", text).is_empty());
}
#[test]
fn detector_reports_the_line_of_the_dependency() {
    let found = analyze("use crate::a::X;\n\nuse crate::d::Y;\n", &path_of("c::foo"));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0, 3);
}
