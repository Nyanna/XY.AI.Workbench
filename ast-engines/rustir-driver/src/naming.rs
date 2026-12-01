pub fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn impl_name(head: &str, target: &str) -> String {
    let target = squash(target);
    match trait_text(head) {
        Some(path) => format!("impl {path} for {target}"),
        None => format!("impl {target}"),
    }
}

fn trait_text(head: &str) -> Option<String> {
    let start = head.find("impl")? + "impl".len();
    let mut rest = head[start..].trim_start();
    if rest.starts_with('<') {
        rest = rest[generics_end(rest)?..].trim_start();
    }
    let rest = rest.trim_end().strip_suffix("for")?.trim_end();
    Some(squash(rest.strip_prefix('!').unwrap_or(rest)))
}

fn generics_end(text: &str) -> Option<usize> {
    let mut depth = 0usize;
    let mut previous = ' ';
    for (index, current) in text.char_indices() {
        match current {
            '<' => depth += 1,
            '>' if previous != '-' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(index + 1);
                }
            }
            _ => {}
        }
        previous = current;
    }
    None
}

#[cfg(test)]
#[path = "test/naming.rs"]
mod tests;
